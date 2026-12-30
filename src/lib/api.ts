import { invoke } from "@tauri-apps/api/core";

import type {
  BackupInfo,
  ChangeRecord,
  GamingStatus,
  HistoryEntry,
  LiveMetrics,
  OptimizeSummary,
  PowerPlan,
  ProcessInfo,
  RestoreSummary,
  ServiceInfo,
  ServiceRunResult,
  ServiceStartTypeResult,
  StartupEntry,
  StartupToggleResult,
  SystemInfo,
  TweakInfo,
  UndoSummary,
} from "@/lib/types";

/**
 * Uygulamanın Tauri çalışma zamanı içinde mi çalıştığını söyler.
 * Normal bir tarayıcıda (`npm run dev`) backend komutları çağrılamaz.
 */
export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

/* ------------------------------------------------------------------ */
/*  Sistem                                                             */
/* ------------------------------------------------------------------ */

/** Windows'tan anlık sistem bilgilerini ister. */
export function getSystemInfo(): Promise<SystemInfo> {
  return invoke<SystemInfo>("get_system_info");
}

/** Anlık CPU / RAM / GPU / disk ölçümlerini ister. */
export function getLiveMetrics(): Promise<LiveMetrics> {
  return invoke<LiveMetrics>("get_live_metrics");
}

/* ------------------------------------------------------------------ */
/*  Arka plan (süreçler)                                               */
/* ------------------------------------------------------------------ */

export function listProcesses(): Promise<ProcessInfo[]> {
  return invoke<ProcessInfo[]>("list_processes");
}

export function killProcess(pid: number): Promise<string> {
  return invoke<string>("kill_process", { pid });
}

/* ------------------------------------------------------------------ */
/*  Başlangıç                                                          */
/* ------------------------------------------------------------------ */

export function listStartup(): Promise<StartupEntry[]> {
  return invoke<StartupEntry[]>("list_startup");
}

export function setStartupEnabled(id: string, enabled: boolean): Promise<StartupToggleResult> {
  return invoke<StartupToggleResult>("set_startup_enabled", { id, enabled });
}

/* ------------------------------------------------------------------ */
/*  Servisler                                                          */
/* ------------------------------------------------------------------ */

export function listServices(): Promise<ServiceInfo[]> {
  return invoke<ServiceInfo[]>("list_services");
}

export function setServiceStartType(service: string, startType: string): Promise<ServiceStartTypeResult> {
  return invoke<ServiceStartTypeResult>("set_service_start_type", { service, startType });
}

export function setServiceRunning(service: string, running: boolean): Promise<ServiceRunResult> {
  return invoke<ServiceRunResult>("set_service_running", { service, running });
}

/* ------------------------------------------------------------------ */
/*  İnce ayarlar / oyun modu / güç planları                            */
/* ------------------------------------------------------------------ */

export function listTweaks(): Promise<TweakInfo[]> {
  return invoke<TweakInfo[]>("list_tweaks");
}

export function setTweak(id: string, enabled: boolean): Promise<boolean> {
  return invoke<boolean>("set_tweak", { id, enabled });
}

export function applyOptimization(ids: string[]): Promise<OptimizeSummary> {
  return invoke<OptimizeSummary>("apply_optimization", { ids });
}

export function getGamingStatus(): Promise<GamingStatus> {
  return invoke<GamingStatus>("get_gaming_status");
}

export function setGamingMode(enabled: boolean): Promise<GamingStatus> {
  return invoke<GamingStatus>("set_gaming_mode", { enabled });
}

export function listPowerPlans(): Promise<PowerPlan[]> {
  return invoke<PowerPlan[]>("list_power_plans");
}

export function setPowerPlan(guid: string): Promise<PowerPlan[]> {
  return invoke<PowerPlan[]>("set_power_plan", { guid });
}

/* ------------------------------------------------------------------ */
/*  Geçmiş, geri alma ve yedekleme                                     */
/* ------------------------------------------------------------------ */

export function getHistory(limit = 100): Promise<HistoryEntry[]> {
  return invoke<HistoryEntry[]>("get_history", { limit });
}

export function listChanges(onlyPending = true): Promise<ChangeRecord[]> {
  return invoke<ChangeRecord[]>("list_changes", { onlyPending });
}

export function undoChange(id: number): Promise<void> {
  return invoke<void>("undo_change", { id });
}

export function undoAllChanges(): Promise<UndoSummary> {
  return invoke<UndoSummary>("undo_all_changes");
}

export function listBackups(): Promise<BackupInfo[]> {
  return invoke<BackupInfo[]>("list_backups");
}

export function createBackup(): Promise<BackupInfo> {
  return invoke<BackupInfo>("create_backup");
}

export function restoreBackup(name: string): Promise<RestoreSummary> {
  return invoke<RestoreSummary>("restore_backup", { name });
}

export function deleteBackup(name: string): Promise<void> {
  return invoke<void>("delete_backup", { name });
}
