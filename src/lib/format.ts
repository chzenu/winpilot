const numberFormatter = new Intl.NumberFormat("tr-TR");

/** 12345 -> "12.345" */
export function formatNumber(value: number): string {
  return numberFormatter.format(value);
}

/** Bayt cinsinden bellek miktarını "15,8 GB" biçiminde gösterir. */
export function formatMemory(bytes: number): string {
  const gib = bytes / 1024 ** 3;
  return `${gib.toLocaleString("tr-TR", { minimumFractionDigits: 1, maximumFractionDigits: 1 })} GB`;
}

/** Bayt miktarını okunur birime çevirir: "512 B", "24,3 MB", "1,5 GB". */
export function formatBytes(bytes: number, fractionDigits = 1): string {
  if (!Number.isFinite(bytes) || bytes <= 0) {
    return "0 B";
  }
  const units = ["B", "KB", "MB", "GB", "TB"];
  const exponent = Math.min(Math.floor(Math.log(bytes) / Math.log(1024)), units.length - 1);
  const value = bytes / 1024 ** exponent;
  const digits = exponent === 0 ? 0 : fractionDigits;
  return `${value.toLocaleString("tr-TR", { minimumFractionDigits: digits, maximumFractionDigits: digits })} ${units[exponent]}`;
}

/** Saniyedeki bayt hızını "12,4 MB/sn" biçiminde gösterir. */
export function formatRate(bytesPerSec: number): string {
  return `${formatBytes(bytesPerSec)}/sn`;
}

/** Yüzde değerini "42%" veya "42,5%" biçiminde gösterir. */
export function formatPercent(value: number, fractionDigits = 0): string {
  const clamped = Math.min(100, Math.max(0, Number.isFinite(value) ? value : 0));
  return `${clamped.toLocaleString("tr-TR", { minimumFractionDigits: fractionDigits, maximumFractionDigits: fractionDigits })}%`;
}

/** Saniye cinsinden süreyi "3 gün 04:12:09" biçiminde gösterir. */
export function formatUptime(totalSeconds: number): string {
  const seconds = Math.max(0, Math.floor(totalSeconds));
  const days = Math.floor(seconds / 86400);
  const hours = Math.floor((seconds % 86400) / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  const secs = seconds % 60;
  const clock = [hours, minutes, secs].map((part) => String(part).padStart(2, "0")).join(":");
  return days > 0 ? `${days} gün ${clock}` : clock;
}

/** Unix milisaniyesini "14:05:22" biçiminde gösterir. */
export function formatClock(epochMs: number): string {
  return new Date(epochMs).toLocaleTimeString("tr-TR", { hour: "2-digit", minute: "2-digit", second: "2-digit" });
}

/** Unix saniyesini "24.12.2026 14:05" biçiminde gösterir. */
export function formatDateTime(epochSeconds: number): string {
  if (!Number.isFinite(epochSeconds) || epochSeconds <= 0) {
    return "—";
  }
  return new Date(epochSeconds * 1000).toLocaleString("tr-TR", {
    day: "2-digit",
    month: "2-digit",
    year: "numeric",
    hour: "2-digit",
    minute: "2-digit",
  });
}

/** Hata nesnesini kullanıcıya gösterilebilecek metne çevirir. */
export function errorToMessage(error: unknown): string {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  return "Beklenmeyen bir hata oluştu.";
}

/** Hatanın yönetici izni eksikliğinden kaynaklanıp kaynaklanmadığını sezir. */
export function isPermissionError(message: string): boolean {
  const lower = message.toLocaleLowerCase("tr-TR");
  return (
    lower.includes("yönetici izni") ||
    lower.includes("yönetici olarak") ||
    lower.includes("erişim reddedildi") ||
    lower.includes("access is denied")
  );
}

/** Sayıyı güvenli aralığa sıkıştırır; NaN/Infinity durumlarında geri dönüş değeri verir. */
export function clampPercent(value: number, fallback = 0): number {
  if (!Number.isFinite(value)) return fallback;
  return Math.min(100, Math.max(0, value));
}

/** Kısa yol: "C:\\Program Files\\Uygulama\\app.exe --arg" -> "app.exe" (görsel amaçlı). */
export function executableName(command: string): string {
  const trimmed = command.trim().replace(/^"|"$/g, "");
  if (!trimmed) return "—";
  const first = trimmed.split(/\s+/)[0] ?? trimmed;
  const parts = first.split(/[\\/]/);
  return parts[parts.length - 1] || first;
}
