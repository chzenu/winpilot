import { useCallback, useEffect, useRef, useState, type ReactNode } from "react";
import {
  Activity,
  ArrowUpRight,
  Cpu,
  Gauge,
  HardDrive,
  Laptop,
  LoaderCircle,
  MemoryStick,
  Monitor,
  RefreshCw,
  RotateCcw,
  ShieldAlert,
  ShieldCheck,
  SlidersHorizontal,
  Sparkles,
  Timer,
  TriangleAlert,
  User,
  Zap,
} from "lucide-react";
import { Area, AreaChart, CartesianGrid, ResponsiveContainer, Tooltip, XAxis, YAxis } from "recharts";

import { BrandMark } from "@/components/BrandMark";
import { Badge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { Card } from "@/components/ui/Card";
import { SectionHeading } from "@/components/ui/SectionHeading";
import { StatCard } from "@/components/ui/StatCard";
import { getLiveMetrics } from "@/lib/api";
import { cn } from "@/lib/cn";
import {
  clampPercent,
  errorToMessage,
  formatBytes,
  formatClock,
  formatMemory,
  formatNumber,
  formatPercent,
  formatRate,
  formatUptime,
} from "@/lib/format";
import type { LiveMetrics, SystemInfo } from "@/lib/types";
import type { PageId } from "@/navigation";

interface DashboardProps {
  systemInfo: SystemInfo | null;
  loading: boolean;
  error: string | null;
  onRefresh: () => void;
  onNavigate: (page: PageId) => void;
}

const SAMPLE_INTERVAL_MS = 1500;
const HISTORY_LIMIT = 60;

export function Dashboard({ systemInfo, loading, error, onRefresh, onNavigate }: DashboardProps) {
  const isInitialLoading = loading && systemInfo === null;

  return (
    <div className="space-y-8">
      <Hero systemInfo={systemInfo} loading={loading} onNavigate={onNavigate} />

      <LiveMonitoring />

      <section>
        <SectionHeading
          title="Sistem Bilgileri"
          description="Bu değerler Windows'tan okunan gerçek, anlık bilgilerdir."
          action={
            <>
              <Badge tone="mint" icon={<Sparkles className="size-3.5" aria-hidden="true" />} className="hidden sm:inline-flex">
                Canlı kaynak
              </Badge>
              <Button
                size="sm"
                variant="secondary"
                onClick={onRefresh}
                loading={loading}
                icon={<RefreshCw className="size-3.5" aria-hidden="true" />}
              >
                Yenile
              </Button>
            </>
          }
        />

        {error && systemInfo ? (
          <div className="mb-4 flex items-start gap-2.5 rounded-xl border border-amber-400/20 bg-amber-400/[0.07] px-4 py-3 text-[13px] text-mist-200">
            <TriangleAlert className="mt-0.5 size-4 shrink-0 text-amber-400" aria-hidden="true" />
            <p>
              Bilgiler yenilenemedi, son başarılı okuma gösteriliyor. <span className="text-mist-400">({error})</span>
            </p>
          </div>
        ) : null}

        {isInitialLoading ? <SystemInfoSkeleton /> : null}

        {!isInitialLoading && systemInfo === null ? (
          <Card className="flex flex-col items-start gap-4 rounded-2xl border-rose-400/15 p-6 sm:flex-row sm:items-center">
            <span className="grid size-11 shrink-0 place-items-center rounded-xl border border-rose-400/25 bg-rose-400/10 text-rose-400" aria-hidden="true">
              <TriangleAlert className="size-5" strokeWidth={1.9} />
            </span>
            <div className="min-w-0 flex-1">
              <p className="font-display text-[15px] font-semibold text-mist-50">Sistem bilgileri okunamadı</p>
              <p className="mt-1 break-words text-[13px] leading-relaxed text-mist-400">
                {error ?? "Bilinmeyen bir hata oluştu."}
              </p>
            </div>
            <Button
              variant="secondary"
              onClick={onRefresh}
              loading={loading}
              icon={<RefreshCw className="size-4" aria-hidden="true" />}
            >
              Tekrar dene
            </Button>
          </Card>
        ) : null}

        {systemInfo ? <SystemInfoGrid info={systemInfo} /> : null}
      </section>
    </div>
  );
}

/* ------------------------------------------------------------------ */
/*  Canlı izleme                                                       */
/* ------------------------------------------------------------------ */

interface ChartPoint {
  time: string;
  cpu: number;
  memory: number;
}

function LiveMonitoring() {
  const [latest, setLatest] = useState<LiveMetrics | null>(null);
  const [history, setHistory] = useState<ChartPoint[]>([]);
  const [error, setError] = useState<string | null>(null);
  const aliveRef = useRef(true);
  const inFlightRef = useRef(false);

  const sample = useCallback(async () => {
    if (inFlightRef.current) return;
    inFlightRef.current = true;
    try {
      const metrics = await getLiveMetrics();
      if (!aliveRef.current) return;
      setLatest(metrics);
      setError(null);
      setHistory((previous) => {
        const next = [
          ...previous,
          {
            time: formatClock(metrics.sampledAt),
            cpu: Math.round(metrics.cpuUsage * 10) / 10,
            memory: Math.round(metrics.memoryUsagePercent * 10) / 10,
          },
        ];
        return next.length > HISTORY_LIMIT ? next.slice(next.length - HISTORY_LIMIT) : next;
      });
    } catch (cause) {
      if (aliveRef.current) {
        setError(errorToMessage(cause));
      }
    } finally {
      inFlightRef.current = false;
    }
  }, []);

  useEffect(() => {
    aliveRef.current = true;
    void sample();
    const timer = window.setInterval(() => {
      void sample();
    }, SAMPLE_INTERVAL_MS);
    return () => {
      aliveRef.current = false;
      window.clearInterval(timer);
    };
  }, [sample]);

  return (
    <section>
      <SectionHeading
        title="Canlı Performans"
        description={`CPU, bellek, GPU ve disk kullanımı ${SAMPLE_INTERVAL_MS / 1000} saniyede bir Windows'tan örneklenir.`}
        action={
          <>
            {latest ? (
              <Badge tone="mint" icon={<span className="size-1.5 animate-pulse-soft rounded-full bg-mint-400" aria-hidden="true" />}>
                Canlı
              </Badge>
            ) : null}
            {latest ? (
              <Badge tone="neutral" className="hidden sm:inline-flex">
                Çalışma süresi {formatUptime(latest.uptimeSeconds)}
              </Badge>
            ) : null}
            <Button
              size="sm"
              variant="secondary"
              onClick={() => void sample()}
              icon={<RefreshCw className="size-3.5" aria-hidden="true" />}
            >
              Örnekle
            </Button>
          </>
        }
      />

      {error ? (
        <div className="mb-4 flex items-start gap-2.5 rounded-xl border border-rose-400/25 bg-rose-400/[0.08] px-4 py-3 text-[13px] text-mist-200">
          <TriangleAlert className="mt-0.5 size-4 shrink-0 text-rose-400" aria-hidden="true" />
          <p>
            Canlı ölçüm alınamadı: <span className="text-mist-400">{error}</span>
          </p>
        </div>
      ) : null}

      {latest === null ? (
        <div className="space-y-4" aria-hidden="true">
          <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
            {Array.from({ length: 4 }, (_, index) => (
              <div key={index} className="glass-card h-[124px] animate-pulse rounded-2xl" />
            ))}
          </div>
          <div className="grid gap-4 lg:grid-cols-3">
            <div className="glass-card h-[330px] animate-pulse rounded-2xl lg:col-span-2" />
            <div className="glass-card h-[330px] animate-pulse rounded-2xl" />
          </div>
        </div>
      ) : (
        <div className="space-y-4">
          <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
            <LiveKpi
              icon={Cpu}
              tone="violet"
              label="İşlemci"
              value={formatPercent(latest.cpuUsage, 1)}
              percent={latest.cpuUsage}
              hint={`${latest.perCore.length} mantıksal işlemci`}
            />
            <LiveKpi
              icon={MemoryStick}
              tone="azure"
              label="Bellek"
              value={formatPercent(latest.memoryUsagePercent, 1)}
              percent={latest.memoryUsagePercent}
              hint={`${formatMemory(latest.memoryUsedBytes)} / ${formatMemory(latest.memoryTotalBytes)}`}
            />
            <LiveKpi
              icon={HardDrive}
              tone="mint"
              label="Disk G/Ç"
              value={`${formatRate(latest.diskReadBytesPerSec)} ↓`}
              hint={`${formatRate(latest.diskWriteBytesPerSec)} ↑ · ${latest.disks.length} bölüm`}
            />
            <LiveKpi
              icon={Timer}
              tone="amber"
              label="Çalışma Süresi"
              value={formatUptime(latest.uptimeSeconds)}
              hint={`${formatNumber(latest.processCount)} etkin süreç`}
            />
          </div>

          <div className="grid gap-4 lg:grid-cols-3">
            <Card className="min-w-0 p-5 lg:col-span-2">
              <div className="mb-3 flex flex-wrap items-center justify-between gap-3">
                <div className="flex items-center gap-2.5">
                  <span className="grid size-9 place-items-center rounded-xl border border-violet-500/25 bg-violet-500/12 text-violet-300" aria-hidden="true">
                    <Activity className="size-[18px]" strokeWidth={1.9} />
                  </span>
                  <div>
                    <p className="font-display text-[14.5px] font-semibold tracking-tight text-mist-50">CPU ve Bellek Geçmişi</p>
                    <p className="text-[12px] text-mist-400">Son {history.length} örnek · en fazla {HISTORY_LIMIT} nokta</p>
                  </div>
                </div>
                <div className="flex items-center gap-4 text-[12.5px]">
                  <span className="inline-flex items-center gap-1.5 text-mist-200">
                    <span className="size-2 rounded-full bg-violet-400" aria-hidden="true" />
                    CPU <strong className="font-semibold text-mist-50">{formatPercent(latest.cpuUsage, 1)}</strong>
                  </span>
                  <span className="inline-flex items-center gap-1.5 text-mist-200">
                    <span className="size-2 rounded-full bg-azure-400" aria-hidden="true" />
                    Bellek <strong className="font-semibold text-mist-50">{formatPercent(latest.memoryUsagePercent, 1)}</strong>
                  </span>
                </div>
              </div>

              <div className="h-[210px] w-full min-w-0">
                <ResponsiveContainer width="100%" height="100%">
                  <AreaChart data={history} margin={{ top: 6, right: 6, left: -22, bottom: 0 }}>
                    <defs>
                      <linearGradient id="wpCpuFill" x1="0" y1="0" x2="0" y2="1">
                        <stop offset="0%" stopColor="#a78bfa" stopOpacity={0.45} />
                        <stop offset="100%" stopColor="#a78bfa" stopOpacity={0.02} />
                      </linearGradient>
                      <linearGradient id="wpMemFill" x1="0" y1="0" x2="0" y2="1">
                        <stop offset="0%" stopColor="#60a5fa" stopOpacity={0.35} />
                        <stop offset="100%" stopColor="#60a5fa" stopOpacity={0.02} />
                      </linearGradient>
                    </defs>
                    <CartesianGrid stroke="rgba(255,255,255,0.06)" strokeDasharray="3 4" vertical={false} />
                    <XAxis dataKey="time" tick={{ fill: "#7e87a8", fontSize: 11 }} tickLine={false} axisLine={false} minTickGap={44} />
                    <YAxis domain={[0, 100]} ticks={[0, 25, 50, 75, 100]} tick={{ fill: "#7e87a8", fontSize: 11 }} tickLine={false} axisLine={false} tickFormatter={(value: number) => `${value}%`} width={46} />
                    <Tooltip
                      contentStyle={{
                        background: "#0a0e1c",
                        border: "1px solid rgba(255,255,255,0.1)",
                        borderRadius: 12,
                        fontSize: 12,
                        color: "#e7eaf6",
                      }}
                      labelStyle={{ color: "#a4accb", marginBottom: 2 }}
                      formatter={(value, name) => [`${Number(value).toLocaleString("tr-TR", { maximumFractionDigits: 1 })}%`, name === "cpu" ? "CPU" : "Bellek"]}
                    />
                    <Area type="monotone" dataKey="memory" stroke="#60a5fa" strokeWidth={1.8} fill="url(#wpMemFill)" isAnimationActive={false} />
                    <Area type="monotone" dataKey="cpu" stroke="#a78bfa" strokeWidth={1.8} fill="url(#wpCpuFill)" isAnimationActive={false} />
                  </AreaChart>
                </ResponsiveContainer>
              </div>

              <div className="mt-3 grid grid-cols-2 gap-3 border-t border-white/[0.06] pt-3 text-[12.5px] sm:grid-cols-2">
                <div>
                  <p className="text-mist-500">Bellek</p>
                  <p className="mt-0.5 font-medium text-mist-100">
                    {formatMemory(latest.memoryUsedBytes)} <span className="text-mist-400">/ {formatMemory(latest.memoryTotalBytes)}</span>
                  </p>
                </div>
                <div>
                  <p className="text-mist-500">Çalışan süreç</p>
                  <p className="mt-0.5 font-medium text-mist-100">{formatNumber(latest.processCount)}</p>
                </div>
              </div>
            </Card>

            <Card className="min-w-0 p-5">
              <div className="mb-3 flex items-center gap-2.5">
                <span className="grid size-9 place-items-center rounded-xl border border-azure-500/25 bg-azure-500/12 text-azure-400" aria-hidden="true">
                  <Cpu className="size-[18px]" strokeWidth={1.9} />
                </span>
                <div>
                  <p className="font-display text-[14.5px] font-semibold tracking-tight text-mist-50">Mantıksal Çekirdekler</p>
                  <p className="text-[12px] text-mist-400">{latest.perCore.length} iş parçacığı · anlık kullanım</p>
                </div>
              </div>
              <div className="app-scroll grid max-h-[248px] grid-cols-2 gap-x-4 gap-y-2.5 overflow-y-auto pr-1">
                {latest.perCore.map((usage, index) => (
                  <div key={index} title={`Çekirdek ${index}: ${formatPercent(usage, 1)}`}>
                    <div className="mb-1 flex items-center justify-between text-[11.5px]">
                      <span className="text-mist-400">Çekirdek {index}</span>
                      <span className="font-medium tabular-nums text-mist-200">{formatPercent(usage)}</span>
                    </div>
                    <div className="h-1.5 overflow-hidden rounded-full bg-white/[0.06]">
                      <div
                        className={cn("h-full rounded-full transition-all duration-500", usage >= 85 ? "bg-rose-400" : usage >= 60 ? "bg-amber-400" : "bg-gradient-to-r from-violet-400 to-azure-400")}
                        style={{ width: `${Math.min(100, Math.max(2, usage))}%` }}
                      />
                    </div>
                  </div>
                ))}
              </div>
            </Card>
          </div>

          <div className="grid gap-4 lg:grid-cols-3">
            <GpuCard gpus={latest.gpus} />
            <DiskCard disks={latest.disks} totalRead={latest.diskReadBytesPerSec} totalWrite={latest.diskWriteBytesPerSec} />
            <TopProcessesCard metrics={latest} />
          </div>
        </div>
      )}
    </section>
  );
}

function LiveKpi({
  icon: Icon,
  tone,
  label,
  value,
  percent,
  hint,
}: {
  icon: typeof Cpu;
  tone: "violet" | "azure" | "mint" | "amber";
  label: string;
  value: string;
  percent?: number;
  hint: string;
}) {
  const styles = {
    violet: {
      icon: "border-violet-500/25 bg-violet-500/12 text-violet-300",
      bar: "from-violet-400 to-azure-400",
      glow: "bg-violet-500/12",
    },
    azure: {
      icon: "border-azure-500/25 bg-azure-500/12 text-azure-400",
      bar: "from-azure-400 to-violet-400",
      glow: "bg-azure-500/12",
    },
    mint: {
      icon: "border-mint-400/25 bg-mint-400/10 text-mint-400",
      bar: "from-mint-400 to-azure-400",
      glow: "bg-mint-400/10",
    },
    amber: {
      icon: "border-amber-400/25 bg-amber-400/10 text-amber-400",
      bar: "from-amber-400 to-rose-400",
      glow: "bg-amber-400/10",
    },
  }[tone];

  return (
    <div className="glass-card glass-card-hover group relative animate-rise overflow-hidden rounded-2xl p-4">
      <div className={cn("pointer-events-none absolute -right-8 -top-10 size-28 rounded-full blur-2xl", styles.glow)} aria-hidden="true" />
      <div className="relative flex items-center justify-between gap-2">
        <span className="eyebrow">{label}</span>
        <span className={cn("grid size-8 place-items-center rounded-lg border", styles.icon)} aria-hidden="true">
          <Icon className="size-4" strokeWidth={1.9} />
        </span>
      </div>
      <p className="relative mt-2.5 truncate font-display text-[22px] font-semibold leading-tight tracking-tight tabular-nums text-mist-50">
        {value}
      </p>
      {typeof percent === "number" ? (
        <div className="relative mt-2.5 h-1.5 overflow-hidden rounded-full bg-white/[0.06]" aria-hidden="true">
          <div
            className={cn(
              "h-full rounded-full bg-gradient-to-r transition-all duration-700",
              percent >= 90 ? "from-rose-400 to-rose-300" : percent >= 70 ? "from-amber-400 to-amber-300" : styles.bar,
            )}
            style={{ width: `${Math.max(2, clampPercent(percent))}%` }}
          />
        </div>
      ) : null}
      <p className="relative mt-2 truncate text-[11.5px] text-mist-400">{hint}</p>
    </div>
  );
}

function GpuCard({ gpus }: { gpus: LiveMetrics["gpus"] }) {
  return (
    <Card className="min-w-0 p-5">
      <div className="mb-3 flex items-center gap-2.5">
        <span className="grid size-9 place-items-center rounded-xl border border-mint-400/25 bg-mint-400/10 text-mint-400" aria-hidden="true">
          <Monitor className="size-[18px]" strokeWidth={1.9} />
        </span>
        <div>
          <p className="font-display text-[14.5px] font-semibold tracking-tight text-mist-50">Ekran Kartı</p>
          <p className="text-[12px] text-mist-400">GPU motoru ve ayrılmış bellek</p>
        </div>
      </div>
      {gpus.length === 0 ? (
        <p className="rounded-xl border border-dashed border-white/[0.08] px-3 py-5 text-center text-[12.5px] text-mist-400">
          Bu sistemde GPU sayaçları okunamadı.
        </p>
      ) : (
        <div className="space-y-3">
          {gpus.map((gpu, index) => (
            <div key={`${gpu.name}-${index}`} className="rounded-xl border border-white/[0.06] bg-white/[0.02] p-3">
              <p className="truncate text-[13px] font-medium text-mist-100" title={gpu.name}>
                {gpu.name}
              </p>
              <div className="mt-2 flex items-end justify-between gap-3">
                <div>
                  <p className="text-[11px] uppercase tracking-wide text-mist-500">Kullanım</p>
                  <p className="font-display text-[20px] font-semibold leading-tight text-mist-50">
                    {gpu.usagePercent === null ? "—" : formatPercent(gpu.usagePercent)}
                  </p>
                </div>
                <div className="text-right">
                  <p className="text-[11px] uppercase tracking-wide text-mist-500">Bellek</p>
                  <p className="text-[13px] font-medium text-mist-100">
                    {gpu.memoryUsedBytes !== null && gpu.memoryTotalBytes !== null
                      ? `${formatBytes(gpu.memoryUsedBytes)} / ${formatBytes(gpu.memoryTotalBytes)}`
                      : gpu.memoryTotalBytes !== null
                        ? formatBytes(gpu.memoryTotalBytes)
                        : "—"}
                  </p>
                </div>
              </div>
              {gpu.usagePercent !== null ? (
                <div className="mt-2 h-1.5 overflow-hidden rounded-full bg-white/[0.06]">
                  <div
                    className={cn("h-full rounded-full transition-all duration-500", gpu.usagePercent >= 85 ? "bg-rose-400" : gpu.usagePercent >= 60 ? "bg-amber-400" : "bg-gradient-to-r from-mint-400 to-azure-400")}
                    style={{ width: `${Math.min(100, Math.max(2, gpu.usagePercent))}%` }}
                  />
                </div>
              ) : null}
            </div>
          ))}
          <p className="text-[11.5px] text-mist-500">İlk örnekte GPU kullanımı henüz hesaplanmamış olabilir.</p>
        </div>
      )}
    </Card>
  );
}

function DiskCard({
  disks,
  totalRead,
  totalWrite,
}: {
  disks: LiveMetrics["disks"];
  totalRead: number;
  totalWrite: number;
}) {
  return (
    <Card className="min-w-0 p-5">
      <div className="mb-3 flex items-center gap-2.5">
        <span className="grid size-9 place-items-center rounded-xl border border-violet-500/25 bg-violet-500/12 text-violet-300" aria-hidden="true">
          <HardDrive className="size-[18px]" strokeWidth={1.9} />
        </span>
        <div className="min-w-0 flex-1">
          <p className="font-display text-[14.5px] font-semibold tracking-tight text-mist-50">Diskler</p>
          <p className="text-[12px] text-mist-400">
            Okuma {formatRate(totalRead)} · Yazma {formatRate(totalWrite)}
          </p>
        </div>
      </div>
      {disks.length === 0 ? (
        <p className="rounded-xl border border-dashed border-white/[0.08] px-3 py-5 text-center text-[12.5px] text-mist-400">
          Disk bilgisi okunamadı.
        </p>
      ) : (
        <div className="space-y-3">
          {disks.map((disk) => (
            <div key={disk.mountPoint} className="rounded-xl border border-white/[0.06] bg-white/[0.02] p-3">
              <div className="flex items-center justify-between gap-2">
                <p className="truncate text-[13px] font-medium text-mist-100">
                  <span className="text-violet-300">{disk.mountPoint}</span>{" "}
                  <span className="text-mist-400">
                    {disk.name}
                    {disk.fileSystem ? ` · ${disk.fileSystem}` : ""}
                  </span>
                </p>
                <span className="shrink-0 text-[12.5px] font-medium tabular-nums text-mist-200">{formatPercent(disk.usagePercent)}</span>
              </div>
              <div className="mt-2 h-1.5 overflow-hidden rounded-full bg-white/[0.06]">
                <div
                  className={cn("h-full rounded-full transition-all duration-500", disk.usagePercent >= 90 ? "bg-rose-400" : disk.usagePercent >= 75 ? "bg-amber-400" : "bg-gradient-to-r from-violet-400 to-azure-400")}
                  style={{ width: `${Math.min(100, Math.max(2, disk.usagePercent))}%` }}
                />
              </div>
              <div className="mt-2 flex items-center justify-between text-[11.5px] text-mist-400">
                <span>
                  {formatBytes(disk.usedBytes)} dolu · {formatBytes(disk.availableBytes)} boş
                </span>
                <span className="tabular-nums">
                  ↓ {formatRate(disk.readBytesPerSec)} · ↑ {formatRate(disk.writeBytesPerSec)}
                </span>
              </div>
            </div>
          ))}
        </div>
      )}
    </Card>
  );
}

function TopProcessesCard({ metrics }: { metrics: LiveMetrics }) {
  return (
    <Card className="min-w-0 p-5">
      <div className="mb-3 flex items-center gap-2.5">
        <span className="grid size-9 place-items-center rounded-xl border border-amber-400/25 bg-amber-400/10 text-amber-400" aria-hidden="true">
          <MemoryStick className="size-[18px]" strokeWidth={1.9} />
        </span>
        <div>
          <p className="font-display text-[14.5px] font-semibold tracking-tight text-mist-50">En Çok Bellek Kullananlar</p>
          <p className="text-[12px] text-mist-400">İlk 5 süreç · anlık örnek</p>
        </div>
      </div>
      <ul className="space-y-2">
        {metrics.topProcesses.map((process) => (
          <li key={process.pid} className="flex items-center justify-between gap-3 rounded-xl border border-white/[0.05] bg-white/[0.02] px-3 py-2">
            <div className="min-w-0">
              <p className="truncate text-[13px] font-medium text-mist-100" title={process.name}>
                {process.name || "Bilinmeyen süreç"}
              </p>
              <p className="text-[11px] text-mist-500">PID {process.pid}</p>
            </div>
            <div className="shrink-0 text-right">
              <p className="text-[12.5px] font-medium tabular-nums text-mist-100">{formatBytes(process.memoryBytes)}</p>
              <p className="text-[11px] tabular-nums text-mist-400">CPU {formatPercent(process.cpuUsage)}</p>
            </div>
          </li>
        ))}
      </ul>
      <p className="mt-3 text-[11.5px] leading-relaxed text-mist-500">
        Arka planda çalışan tüm süreçleri görmek ve sonlandırmak için <span className="text-mist-300">Arka Plan</span> modülünü kullanın.
      </p>
    </Card>
  );
}

/* ------------------------------------------------------------------ */
/*  Hero                                                               */
/* ------------------------------------------------------------------ */

function Hero({
  systemInfo,
  loading,
  onNavigate,
}: {
  systemInfo: SystemInfo | null;
  loading: boolean;
  onNavigate: (page: PageId) => void;
}) {
  const elevated = systemInfo?.isElevated ?? false;

  return (
    <section className="hero-sheen hero-mesh relative animate-rise overflow-hidden rounded-3xl border border-white/[0.08] p-6 shadow-float sm:p-8 lg:p-10">
      {/* Dekoratif halkalar ve amblem */}
      <div className="pointer-events-none absolute -right-24 -top-28 hidden md:block" aria-hidden="true">
        <div className="absolute right-6 top-6 size-[420px] rounded-full border border-violet-400/12" />
        <div className="absolute right-20 top-20 size-[300px] rounded-full border border-azure-400/12" />
        <div className="absolute right-32 top-32 size-[180px] rounded-full bg-violet-500/15 blur-2xl" />
        <BrandMark className="absolute right-[142px] top-[142px] size-[112px] rotate-6 opacity-70 drop-shadow-[0_18px_40px_rgba(124,58,237,0.55)]" />
      </div>

      <div className="relative grid gap-8 lg:grid-cols-[minmax(0,1fr)_310px] lg:items-center">
        <div className="min-w-0">
          <div className="flex flex-wrap items-center gap-2">
            <Badge tone="violet" icon={<Sparkles className="size-3.5" aria-hidden="true" />}>
              Tüm modüller etkin
            </Badge>
            <Badge tone="neutral" icon={<span className="size-1.5 rounded-full bg-mint-400" aria-hidden="true" />}>
              Yerel · Çevrimdışı
            </Badge>
          </div>

          <h1 className="mt-5 text-balance font-display text-[30px] font-semibold leading-[1.1] tracking-tight text-mist-50 sm:text-[38px]">
            Bilgisayarının kontrolü, <span className="text-gradient">tek merkezde.</span>
          </h1>

          <p className="mt-3.5 max-w-2xl text-pretty text-[13.5px] leading-relaxed text-mist-300 sm:text-[14px]">
            WinPilot; canlı performansı izler, arka plan süreçlerini, başlangıç programlarını, servisleri ve Windows
            ayarlarını gerçek sistem verileriyle yönetir. Her değişiklik öncesi önceki değer saklanır; geri alınabilir
            ve yedeklenebilir.
          </p>

          <div className="mt-5 flex flex-wrap items-center gap-2">
            {systemInfo ? (
              <>
                <HeroPill icon={<Laptop className="size-3.5" aria-hidden="true" />} text={systemInfo.hostname} />
                <HeroPill icon={<Monitor className="size-3.5" aria-hidden="true" />} text={systemInfo.osName} />
                <HeroPill icon={<User className="size-3.5" aria-hidden="true" />} text={systemInfo.currentUser} />
              </>
            ) : loading ? (
              <span className="inline-flex items-center gap-2 text-[12.5px] text-mist-400">
                <LoaderCircle className="size-3.5 animate-spin" aria-hidden="true" />
                Sistem bilgileri okunuyor…
              </span>
            ) : (
              <span className="text-[12.5px] text-mist-400">Sistem bilgilerine şu anda ulaşılamıyor.</span>
            )}
          </div>

          <div className="mt-6 flex flex-wrap items-center gap-2.5">
            <Button
              variant="primary"
              onClick={() => onNavigate("optimize")}
              icon={<Zap className="size-4" aria-hidden="true" />}
            >
              Tek Tık Optimizasyon
              <ArrowUpRight className="size-4 opacity-80" aria-hidden="true" />
            </Button>
            <Button
              variant="secondary"
              onClick={() => onNavigate("tweaks")}
              icon={<SlidersHorizontal className="size-4" aria-hidden="true" />}
            >
              İnce Ayarlar
            </Button>
            <Button
              variant="ghost"
              onClick={() => onNavigate("restore")}
              icon={<RotateCcw className="size-4" aria-hidden="true" />}
            >
              Geri Yükleme
            </Button>
          </div>
        </div>

        <div className="relative">
          <div className="glass-soft relative overflow-hidden rounded-2xl p-4 shadow-[0_24px_60px_-30px_rgba(0,0,0,0.9)]">
            <div className="flex items-center justify-between gap-3 border-b border-white/[0.06] pb-3">
              <div className="flex items-center gap-2.5">
                <span className="grid size-8 place-items-center rounded-lg border border-violet-400/20 bg-violet-500/12 text-violet-200" aria-hidden="true">
                  <Gauge className="size-4" strokeWidth={1.9} />
                </span>
                <div>
                  <p className="text-[12.5px] font-semibold text-mist-50">Sistem özeti</p>
                  <p className="text-[10.5px] text-mist-500">Anlık yetki ve güvenlik durumu</p>
                </div>
              </div>
              <span className="inline-flex items-center gap-1.5 text-[10.5px] font-medium text-mint-400">
                <span className="size-1.5 animate-pulse-soft rounded-full bg-mint-400" aria-hidden="true" />
                Hazır
              </span>
            </div>

            <dl className="mt-3 space-y-2">
              <HeroStatusRow
                label="Yönetici yetkisi"
                value={systemInfo == null ? "Denetleniyor" : elevated ? "Etkin" : "Standart"}
                tone={systemInfo == null ? "neutral" : elevated ? "mint" : "amber"}
              />
              <HeroStatusRow label="Değişiklik motoru" value="Geri alınabilir" tone="violet" />
              <HeroStatusRow label="Güvenlik kalkanı" value="Defender & Update korumalı" tone="mint" />
              <HeroStatusRow label="Veri saklama" value="Yerel SQLite" tone="neutral" />
            </dl>
          </div>
        </div>
      </div>
    </section>
  );
}

function HeroStatusRow({
  label,
  value,
  tone,
}: {
  label: string;
  value: string;
  tone: "mint" | "amber" | "violet" | "neutral";
}) {
  const dotClass = {
    mint: "bg-mint-400",
    amber: "bg-amber-400",
    violet: "bg-violet-400",
    neutral: "bg-mist-500",
  }[tone];

  return (
    <div className="flex items-center justify-between gap-3 rounded-lg bg-ink-950/35 px-2.5 py-2">
      <dt className="text-[11.5px] text-mist-400">{label}</dt>
      <dd className="inline-flex items-center gap-1.5 text-right text-[11.5px] font-medium text-mist-100">
        <span className={cn("size-1.5 rounded-full", dotClass)} aria-hidden="true" />
        {value}
      </dd>
    </div>
  );
}

function HeroPill({ icon, text }: { icon: ReactNode; text: string }) {
  return (
    <span className="inline-flex max-w-full items-center gap-1.5 rounded-lg border border-white/[0.08] bg-ink-950/45 px-2.5 py-1.5 text-[12px] text-mist-200 backdrop-blur-sm">
      <span className="text-violet-300">{icon}</span>
      <span className="truncate">{text}</span>
    </span>
  );
}

/* ------------------------------------------------------------------ */
/*  Sistem bilgisi kartları                                            */
/* ------------------------------------------------------------------ */

function SystemInfoGrid({ info }: { info: SystemInfo }) {
  return (
    <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
      <StatCard
        icon={Cpu}
        tone="violet"
        label="İşlemci"
        value={info.cpuModel}
        hint={`${formatNumber(info.cpuPhysicalCores)} fiziksel çekirdek · ${formatNumber(info.cpuLogicalCores)} mantıksal işlemci`}
        delayMs={0}
      />
      <StatCard
        icon={MemoryStick}
        tone="azure"
        label="Bellek"
        value={formatMemory(info.totalMemoryBytes)}
        hint={`${formatNumber(info.totalMemoryBytes)} bayt toplam fiziksel bellek`}
        delayMs={50}
      />
      <StatCard
        icon={Monitor}
        tone="neutral"
        label="İşletim Sistemi"
        value={info.osName}
        hint={`Sürüm ${info.osVersion} · Derleme ${info.osBuild} · ${info.arch}`}
        delayMs={100}
      />
      <StatCard
        icon={Laptop}
        tone="violet"
        label="Bilgisayar"
        value={info.hostname}
        hint={`Oturum açan kullanıcı: ${info.currentUser}`}
        delayMs={150}
      />
      <StatCard
        icon={Activity}
        tone="mint"
        label="Çalışan Süreçler"
        value={formatNumber(info.processCount)}
        hint="Komut çalıştığı anda sayılan süreçler"
        delayMs={200}
      />
      <StatCard
        icon={info.isElevated ? ShieldCheck : ShieldAlert}
        tone={info.isElevated ? "mint" : "amber"}
        label="Yetki Durumu"
        value={info.isElevated ? "Yönetici" : "Standart yetki"}
        hint={
          info.isElevated
            ? "Uygulama yükseltilmiş yetkiyle çalışıyor; sistem ayarlarına erişebilir."
            : "Bazı sistem ayarları için uygulamayı yönetici olarak çalıştırmanız gerekir."
        }
        delayMs={250}
      />
    </div>
  );
}

function SystemInfoSkeleton() {
  return (
    <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-3" aria-hidden="true">
      {Array.from({ length: 6 }, (_, index) => (
        <div key={index} className="glass-card rounded-2xl p-5">
          <div className="flex items-start justify-between">
            <div className="h-3 w-20 animate-pulse rounded-full bg-white/[0.07]" />
            <div className="size-9 animate-pulse rounded-xl bg-white/[0.06]" />
          </div>
          <div className="mt-5 h-5 w-3/4 animate-pulse rounded-lg bg-white/[0.08]" />
          <div className="mt-3 h-3 w-1/2 animate-pulse rounded-full bg-white/[0.05]" />
        </div>
      ))}
    </div>
  );
}
