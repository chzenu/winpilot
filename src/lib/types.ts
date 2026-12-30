/**
 * Backend (Rust) modellerinin TypeScript karşılıkları.
 *
 * Bu tipler `src-tauri/src/models/*.rs` içindeki `#[serde(rename_all = "camelCase")]`
 * yapılarıyla birebir eşleşir. Backend'de bir alan değişirse burası da güncellenmelidir.
 */

/** `get_system_info` komutunun dönüş tipi. */
export interface SystemInfo {
  appVersion: string;
  hostname: string;
  osName: string;
  osVersion: string;
  osBuild: string;
  arch: string;
  cpuModel: string;
  cpuPhysicalCores: number;
  cpuLogicalCores: number;
  totalMemoryBytes: number;
  currentUser: string;
  isElevated: boolean;
  processCount: number;
}

/* ------------------------------------------------------------------ */
/*  Canlı izleme                                                       */
/* ------------------------------------------------------------------ */

export interface GpuInfo {
  name: string;
  usagePercent: number | null;
  memoryUsedBytes: number | null;
  memoryTotalBytes: number | null;
}

export interface DiskInfo {
  name: string;
  mountPoint: string;
  fileSystem: string;
  totalBytes: number;
  availableBytes: number;
  usedBytes: number;
  usagePercent: number;
  readBytesPerSec: number;
  writeBytesPerSec: number;
  isRemovable: boolean;
}

export interface ProcessSummary {
  pid: number;
  name: string;
  memoryBytes: number;
  cpuUsage: number;
}

export interface LiveMetrics {
  sampledAt: number;
  cpuUsage: number;
  perCore: number[];
  memoryUsedBytes: number;
  memoryTotalBytes: number;
  memoryUsagePercent: number;
  gpus: GpuInfo[];
  disks: DiskInfo[];
  diskReadBytesPerSec: number;
  diskWriteBytesPerSec: number;
  processCount: number;
  uptimeSeconds: number;
  topProcesses: ProcessSummary[];
}

/* ------------------------------------------------------------------ */
/*  Arka plan (süreçler)                                               */
/* ------------------------------------------------------------------ */

export interface ProcessInfo {
  pid: number;
  parentPid: number | null;
  name: string;
  exePath: string | null;
  user: string | null;
  cpuUsage: number;
  memoryBytes: number;
  startedAt: number;
  status: string;
  isProtected: boolean;
  protectionReason: string | null;
}

/* ------------------------------------------------------------------ */
/*  Başlangıç                                                          */
/* ------------------------------------------------------------------ */

export interface StartupEntry {
  id: string;
  name: string;
  command: string;
  location: string;
  source: string;
  enabled: boolean;
  requiresAdmin: boolean;
  isProtected: boolean;
  protectionReason: string | null;
}

export interface StartupToggleResult {
  id: string;
  enabled: boolean;
  changed: boolean;
}

/* ------------------------------------------------------------------ */
/*  Servisler                                                          */
/* ------------------------------------------------------------------ */

export interface ServiceInfo {
  name: string;
  displayName: string;
  description: string;
  state: string;
  startType: string;
  pid: number | null;
  binaryPath: string;
  account: string;
  isCritical: boolean;
  protectionReason: string | null;
}

export interface ServiceStartTypeResult {
  service: string;
  startType: string;
  changed: boolean;
}

export interface ServiceRunResult {
  service: string;
  running: boolean;
}

export interface UndoSummary {
  undone: number;
  failed: string[];
}

export interface OptimizeSummary {
  appliedCount: number;
  appliedTitles: string[];
  failures: string[];
}

/* ------------------------------------------------------------------ */
/*  İnce ayarlar / oyun modu / güç planları                            */
/* ------------------------------------------------------------------ */

export interface TweakInfo {
  id: string;
  group: string;
  groupLabel: string;
  title: string;
  description: string;
  benefit: string;
  sideEffect: string;
  requiresAdmin: boolean;
  available: boolean;
  unavailableReason: string | null;
  optimizeDefault: boolean;
  applied: boolean;
}

export interface GamingStatus {
  active: boolean;
  gameDvrOff: boolean;
  notificationsOff: boolean;
  highPerformanceActive: boolean;
  highPerformanceAvailable: boolean;
  powerPlanGuid: string;
  powerPlanName: string;
}

export interface PowerPlan {
  guid: string;
  name: string;
  active: boolean;
}

/* ------------------------------------------------------------------ */
/*  Geçmiş ve geri alma                                                */
/* ------------------------------------------------------------------ */

export interface HistoryEntry {
  id: number;
  createdAt: number;
  category: string;
  title: string;
  detail: string;
  success: boolean;
  undoable: boolean;
}

export interface ChangeRecord {
  id: number;
  createdAt: number;
  revertedAt: number | null;
  kind: string;
  title: string;
  description: string;
  undoable: boolean;
  previousValue: string;
  undone: boolean;
  historyId: number | null;
}

/* ------------------------------------------------------------------ */
/*  Yedekleme                                                          */
/* ------------------------------------------------------------------ */

export interface BackupInfo {
  name: string;
  createdAt: number;
  changeCount: number;
  sizeBytes: number;
}

export interface RestoreSummary {
  applied: number;
  unchanged: number;
  failed: string[];
}
