// WinPilot – Windows servis denetimi (Hizmet Denetim Yöneticisi API'si).

use crate::error::AppError;

/// Win32'den okunan ham servis kaydı.
#[derive(Debug, Clone)]
pub struct ServiceRecord {
    pub name: String,
    pub display_name: String,
    pub description: String,
    /// SERVICE_STATUS_PROCESS.dwCurrentState (1 durdu, 2 başlıyor, 3 duruyor, 4 çalışıyor, 7 duraklatıldı…)
    pub state_code: u32,
    /// 0 önyükleme, 1 sistem, 2 otomatik, 3 elle, 4 devre dışı; okunamadıysa `None`.
    pub start_type: Option<u32>,
    pub pid: Option<u32>,
    pub binary_path: String,
    pub account: String,
}

pub const START_AUTO: u32 = 2;
pub const START_MANUAL: u32 = 3;
pub const START_DISABLED: u32 = 4;

#[cfg(windows)]
mod imp {
    use std::mem::size_of;
    use std::ptr;

    use windows_sys::Win32::Foundation::{
        GetLastError, ERROR_INSUFFICIENT_BUFFER, ERROR_MORE_DATA, ERROR_NO_MORE_ITEMS,
        ERROR_SERVICE_ALREADY_RUNNING, ERROR_SERVICE_NOT_ACTIVE,
    };
    use windows_sys::Win32::System::Services::{
        ChangeServiceConfigW, CloseServiceHandle, ControlService, EnumServicesStatusExW,
        OpenSCManagerW, OpenServiceW, QueryServiceConfig2W, QueryServiceConfigW,
        QueryServiceStatusEx, StartServiceW, ENUM_SERVICE_STATUS_PROCESSW, QUERY_SERVICE_CONFIGW,
        SC_ENUM_PROCESS_INFO, SC_HANDLE, SC_MANAGER_CONNECT, SC_MANAGER_ENUMERATE_SERVICE,
        SC_STATUS_PROCESS_INFO, SERVICE_CHANGE_CONFIG, SERVICE_CONFIG_DESCRIPTION,
        SERVICE_CONTROL_STOP, SERVICE_DESCRIPTIONW, SERVICE_NO_CHANGE, SERVICE_QUERY_CONFIG,
        SERVICE_QUERY_STATUS, SERVICE_RUNNING, SERVICE_START, SERVICE_STATE_ALL, SERVICE_STATUS,
        SERVICE_STATUS_PROCESS, SERVICE_STOP, SERVICE_STOPPED, SERVICE_WIN32,
    };

    use super::*;

    fn to_wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// Win32'den dönen, null ile sonlanan UTF-16 metni kopyalar.
    ///
    /// # Safety
    /// `text` ya null olmalı ya da geçerli, null ile sonlanan bir UTF-16 tamponuna işaret etmelidir.
    unsafe fn pwstr_to_string(text: *const u16) -> String {
        if text.is_null() {
            return String::new();
        }
        let mut len = 0usize;
        while *text.add(len) != 0 {
            len += 1;
        }
        String::from_utf16_lossy(std::slice::from_raw_parts(text, len))
            .trim()
            .to_string()
    }

    fn last_error() -> u32 {
        // SAFETY: parametresiz, yan etkisiz Win32 çağrısı.
        unsafe { GetLastError() }
    }

    /// Win32 hata kodunu kullanıcıya anlamlı bir hataya çevirir.
    fn win_error(context: &str, code: u32) -> AppError {
        match code {
            5 | 740 => AppError::PermissionDenied,
            1060 => AppError::NotFound(format!("{context}: servis bulunamadı (kaldırılmış olabilir).")),
            1058 => AppError::InvalidOperation(
                "Servis devre dışı bırakılmış. Önce başlangıç türünü 'Elle' veya 'Otomatik' yapın.".into(),
            ),
            1051 => AppError::InvalidOperation(
                "Bu servise bağlı çalışan başka servisler var; önce onları durdurun.".into(),
            ),
            1061 => AppError::InvalidOperation(
                "Servis şu anda durdurma isteğini kabul edemiyor (başlatma/durdurma sürüyor olabilir).".into(),
            ),
            1053 => AppError::InvalidOperation(
                "Servis zaman aşımına uğradı; yanıt vermiyor olabilir.".into(),
            ),
            1056 => AppError::InvalidOperation("Servis zaten çalışıyor.".into()),
            1072 => AppError::InvalidOperation("Servis kaldırılmak üzere işaretlenmiş.".into()),
            1079 => AppError::InvalidOperation(
                "Servis hesabı oturum açamadı; hizmet hesabı yapılandırmasını kontrol edin.".into(),
            ),
            _ => AppError::Windows(format!("{context} (kod {code})")),
        }
    }

    /// Kapatıldığında tanıtıcıyı serbest bırakan SCM sarmalayıcısı.
    struct Scm(SC_HANDLE);
    impl Drop for Scm {
        fn drop(&mut self) {
            // SAFETY: tanıtıcı `OpenSCManagerW` ile açıldı ve burada bir kez kapatılıyor.
            unsafe {
                CloseServiceHandle(self.0);
            }
        }
    }

    /// Kapatıldığında tanıtıcıyı serbest bırakan servis sarmalayıcısı.
    struct Svc(SC_HANDLE);
    impl Drop for Svc {
        fn drop(&mut self) {
            // SAFETY: tanıtıcı `OpenServiceW` ile açıldı ve burada bir kez kapatılıyor.
            unsafe {
                CloseServiceHandle(self.0);
            }
        }
    }

    fn open_scm(access: u32) -> Result<Scm, AppError> {
        // SAFETY: yerel makineye bağlanmak için null parametreler geçerli.
        let handle = unsafe { OpenSCManagerW(ptr::null(), ptr::null(), access) };
        if handle.is_null() {
            return Err(win_error(
                "Hizmet denetim yöneticisi açılamadı",
                last_error(),
            ));
        }
        Ok(Scm(handle))
    }

    fn open_service(scm: SC_HANDLE, name: &str, access: u32) -> Result<Svc, AppError> {
        let wide = to_wide(name);
        // SAFETY: `wide` çağrı süresince geçerli, null ile sonlanan UTF-16 tamponudur.
        let handle = unsafe { OpenServiceW(scm, wide.as_ptr(), access) };
        if handle.is_null() {
            return Err(win_error("Servis açılamadı", last_error()));
        }
        Ok(Svc(handle))
    }

    /// Bir servisin yapılandırmasını (başlangıç türü, ikili yol, hesap) ve açıklamasını okur.
    fn query_config(scm: SC_HANDLE, name: &str) -> (Option<u32>, String, String, String) {
        let Ok(svc) = open_service(scm, name, SERVICE_QUERY_CONFIG) else {
            return (None, String::new(), String::new(), String::new());
        };

        // --- QUERY_SERVICE_CONFIGW ---
        let mut buf: Vec<u64> = vec![0; 512];
        let mut needed: u32 = 0;
        // SAFETY: `buf` yeterince hizalı ve istenen bayt boyutunda bir tampon sağlar.
        let mut ok = unsafe {
            QueryServiceConfigW(
                svc.0,
                buf.as_mut_ptr() as *mut QUERY_SERVICE_CONFIGW,
                (buf.len() * 8) as u32,
                &mut needed,
            )
        };
        if ok == 0 && last_error() == ERROR_INSUFFICIENT_BUFFER && needed > 0 {
            buf = vec![0; (needed as usize).div_ceil(8) + 64];
            // SAFETY: tampon `needed` baytı aşacak şekilde yeniden ayrıldı.
            ok = unsafe {
                QueryServiceConfigW(
                    svc.0,
                    buf.as_mut_ptr() as *mut QUERY_SERVICE_CONFIGW,
                    (buf.len() * 8) as u32,
                    &mut needed,
                )
            };
        }
        let (start_type, binary_path, account) = if ok != 0 {
            // SAFETY: API başarılı olduğunda `buf` geçerli bir QUERY_SERVICE_CONFIGW içerir;
            // içindeki metin işaretçileri aynı tampona işaret eder.
            let cfg = unsafe { &*(buf.as_ptr() as *const QUERY_SERVICE_CONFIGW) };
            (
                Some(cfg.dwStartType),
                unsafe { pwstr_to_string(cfg.lpBinaryPathName) },
                unsafe { pwstr_to_string(cfg.lpServiceStartName) },
            )
        } else {
            (None, String::new(), String::new())
        };

        // --- SERVICE_DESCRIPTIONW ---
        let mut desc_buf: Vec<u64> = vec![0; 512];
        let mut desc_needed: u32 = 0;
        // SAFETY: `desc_buf` istenen bayt boyutunda geçerli bir tampondur.
        let mut desc_ok = unsafe {
            QueryServiceConfig2W(
                svc.0,
                SERVICE_CONFIG_DESCRIPTION,
                desc_buf.as_mut_ptr() as *mut u8,
                (desc_buf.len() * 8) as u32,
                &mut desc_needed,
            )
        };
        if desc_ok == 0 && last_error() == ERROR_INSUFFICIENT_BUFFER && desc_needed > 0 {
            desc_buf = vec![0; (desc_needed as usize).div_ceil(8) + 64];
            // SAFETY: tampon `desc_needed` baytı aşacak şekilde yeniden ayrıldı.
            desc_ok = unsafe {
                QueryServiceConfig2W(
                    svc.0,
                    SERVICE_CONFIG_DESCRIPTION,
                    desc_buf.as_mut_ptr() as *mut u8,
                    (desc_buf.len() * 8) as u32,
                    &mut desc_needed,
                )
            };
        }
        let description = if desc_ok != 0 {
            // SAFETY: başarılı çağrıda `desc_buf` bir SERVICE_DESCRIPTIONW içerir.
            let desc = unsafe { &*(desc_buf.as_ptr() as *const SERVICE_DESCRIPTIONW) };
            unsafe { pwstr_to_string(desc.lpDescription) }
        } else {
            String::new()
        };

        (start_type, binary_path, account, description)
    }

    /// Tüm Win32 servislerini (çalışan ve duran) listeler.
    pub fn enumerate() -> Result<Vec<ServiceRecord>, AppError> {
        let scm = open_scm(SC_MANAGER_CONNECT | SC_MANAGER_ENUMERATE_SERVICE)?;

        let mut records = Vec::new();
        let mut resume: u32 = 0;
        let mut buf: Vec<u64> = vec![0; 32 * 1024]; // 256 KB başlangıç tamponu

        loop {
            let mut needed: u32 = 0;
            let mut returned: u32 = 0;
            // SAFETY: `buf`, boyutu ve çıktı parametreleri geçerlidir; `resume` API tarafından güncellenir.
            let ok = unsafe {
                EnumServicesStatusExW(
                    scm.0,
                    SC_ENUM_PROCESS_INFO,
                    SERVICE_WIN32,
                    SERVICE_STATE_ALL,
                    buf.as_mut_ptr() as *mut u8,
                    (buf.len() * 8) as u32,
                    &mut needed,
                    &mut returned,
                    &mut resume,
                    ptr::null(),
                )
            };
            if ok == 0 {
                let code = last_error();
                if code == ERROR_MORE_DATA {
                    // `returned` kadar kayıt geçerli; tampon yetmezse büyütüp devam ederiz.
                    if needed as usize > buf.len() * 8 {
                        buf = vec![0; (needed as usize).div_ceil(8) + 1024];
                    }
                } else if code == ERROR_NO_MORE_ITEMS {
                    break;
                } else {
                    return Err(win_error("Servisler listelenemedi", code));
                }
            }

            let entry_size = size_of::<ENUM_SERVICE_STATUS_PROCESSW>();
            for index in 0..returned as usize {
                // SAFETY: API `returned` adet ENUM_SERVICE_STATUS_PROCESSW yazdı; dizin sınırlar içinde.
                let entry = unsafe {
                    &*((buf.as_ptr() as *const u8).add(index * entry_size)
                        as *const ENUM_SERVICE_STATUS_PROCESSW)
                };
                let name = unsafe { pwstr_to_string(entry.lpServiceName) };
                if name.is_empty() {
                    continue;
                }
                let display_name = unsafe { pwstr_to_string(entry.lpDisplayName) };
                let status = entry.ServiceStatusProcess;
                let (start_type, binary_path, account, description) = query_config(scm.0, &name);
                records.push(ServiceRecord {
                    display_name: if display_name.is_empty() {
                        name.clone()
                    } else {
                        display_name
                    },
                    name,
                    description,
                    state_code: status.dwCurrentState,
                    start_type,
                    pid: if status.dwProcessId == 0 {
                        None
                    } else {
                        Some(status.dwProcessId)
                    },
                    binary_path,
                    account,
                });
            }

            if ok != 0 {
                break;
            }
        }

        Ok(records)
    }

    /// Servisin kayıtlı başlangıç türünü okur.
    pub fn query_start_type(service: &str) -> Result<u32, AppError> {
        let scm = open_scm(SC_MANAGER_CONNECT)?;
        let svc = open_service(scm.0, service, SERVICE_QUERY_CONFIG)?;
        let mut buf: Vec<u64> = vec![0; 512];
        let mut needed: u32 = 0;
        // SAFETY: `buf` hizalı ve yeterli; gerekirse aşağıda büyütülür.
        let mut ok = unsafe {
            QueryServiceConfigW(
                svc.0,
                buf.as_mut_ptr() as *mut QUERY_SERVICE_CONFIGW,
                (buf.len() * 8) as u32,
                &mut needed,
            )
        };
        if ok == 0 && last_error() == ERROR_INSUFFICIENT_BUFFER && needed > 0 {
            buf = vec![0; (needed as usize).div_ceil(8) + 64];
            ok = unsafe {
                QueryServiceConfigW(
                    svc.0,
                    buf.as_mut_ptr() as *mut QUERY_SERVICE_CONFIGW,
                    (buf.len() * 8) as u32,
                    &mut needed,
                )
            };
        }
        if ok == 0 {
            return Err(win_error("Servis yapılandırması okunamadı", last_error()));
        }
        // SAFETY: başarılı çağrıda `buf` geçerli bir QUERY_SERVICE_CONFIGW içerir.
        let cfg = unsafe { &*(buf.as_ptr() as *const QUERY_SERVICE_CONFIGW) };
        Ok(cfg.dwStartType)
    }

    /// Servisin başlangıç türünü değiştirir; diğer alanlara dokunulmaz.
    pub fn change_start_type(service: &str, new_start_type: u32) -> Result<(), AppError> {
        let scm = open_scm(SC_MANAGER_CONNECT)?;
        let svc = open_service(scm.0, service, SERVICE_CHANGE_CONFIG | SERVICE_QUERY_CONFIG)?;
        // SAFETY: `SERVICE_NO_CHANGE` diğer tüm alanların korunmasını sağlar; null işaretçiler kabul edilir.
        let ok = unsafe {
            ChangeServiceConfigW(
                svc.0,
                SERVICE_NO_CHANGE,
                new_start_type,
                SERVICE_NO_CHANGE,
                ptr::null(),
                ptr::null(),
                ptr::null_mut(),
                ptr::null(),
                ptr::null(),
                ptr::null(),
                ptr::null(),
            )
        };
        if ok == 0 {
            return Err(win_error(
                &format!("'{service}' servisinin başlangıç türü değiştirilemedi"),
                last_error(),
            ));
        }
        Ok(())
    }

    /// Servis hedef duruma (`SERVICE_RUNNING` / `SERVICE_STOPPED`) ulaşana kadar en fazla ~3 sn bekler.
    fn wait_for_state(svc: SC_HANDLE, desired_state: u32) {
        for _ in 0..25 {
            // SAFETY: `status` yerel ve sıfırlanmış bir `SERVICE_STATUS_PROCESS` yapısıdır.
            let mut status: SERVICE_STATUS_PROCESS = unsafe { std::mem::zeroed() };
            let mut needed: u32 = 0;
            let ok = unsafe {
                QueryServiceStatusEx(
                    svc,
                    SC_STATUS_PROCESS_INFO,
                    &mut status as *mut SERVICE_STATUS_PROCESS as *mut u8,
                    size_of::<SERVICE_STATUS_PROCESS>() as u32,
                    &mut needed,
                )
            };
            if ok == 0 || status.dwCurrentState == desired_state {
                break;
            }
            if status.dwCurrentState == SERVICE_RUNNING || status.dwCurrentState == SERVICE_STOPPED
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(120));
        }
    }

    /// Durdurulmuş bir servisi başlatır.
    pub fn start(service: &str) -> Result<(), AppError> {
        let scm = open_scm(SC_MANAGER_CONNECT)?;
        let svc = open_service(scm.0, service, SERVICE_START | SERVICE_QUERY_STATUS)?;
        // SAFETY: argüman vektörü olmadan başlatma; null kabul edilir.
        let ok = unsafe { StartServiceW(svc.0, 0, ptr::null()) };
        if ok == 0 {
            let code = last_error();
            if code == ERROR_SERVICE_ALREADY_RUNNING {
                return Ok(());
            }
            return Err(win_error(
                &format!("'{service}' servisi başlatılamadı"),
                code,
            ));
        }
        wait_for_state(svc.0, SERVICE_RUNNING);
        Ok(())
    }

    /// Çalışan bir servisi durdurur (temiz kapanma isteği gönderir).
    pub fn stop(service: &str) -> Result<(), AppError> {
        let scm = open_scm(SC_MANAGER_CONNECT)?;
        let svc = open_service(scm.0, service, SERVICE_STOP | SERVICE_QUERY_STATUS)?;
        // SAFETY: `status` yerel ve sıfırlanmış; `ControlService` buraya durum yazar.
        let mut status: SERVICE_STATUS = unsafe { std::mem::zeroed() };
        // SAFETY: tanıtıcı ve durum tamponu geçerlidir.
        let ok = unsafe { ControlService(svc.0, SERVICE_CONTROL_STOP, &mut status) };
        if ok == 0 {
            let code = last_error();
            if code == ERROR_SERVICE_NOT_ACTIVE {
                return Ok(());
            }
            return Err(win_error(
                &format!("'{service}' servisi durdurulamadı"),
                code,
            ));
        }
        wait_for_state(svc.0, SERVICE_STOPPED);
        Ok(())
    }
}

#[cfg(not(windows))]
mod imp {
    use super::*;

    fn unsupported<T>() -> Result<T, AppError> {
        Err(AppError::Windows(
            "Bu özellik yalnızca Windows'ta desteklenir.".into(),
        ))
    }

    pub fn enumerate() -> Result<Vec<ServiceRecord>, AppError> {
        unsupported()
    }
    pub fn query_start_type(_: &str) -> Result<u32, AppError> {
        unsupported()
    }
    pub fn change_start_type(_: &str, _: u32) -> Result<(), AppError> {
        unsupported()
    }
    pub fn start(_: &str) -> Result<(), AppError> {
        unsupported()
    }
    pub fn stop(_: &str) -> Result<(), AppError> {
        unsupported()
    }
}

pub use imp::{change_start_type, enumerate, query_start_type, start, stop};
