import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { Activity, LoaderCircle, Pause, Play, RefreshCw, Search, ShieldCheck, TriangleAlert, XCircle } from "lucide-react";

import { Badge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { Card } from "@/components/ui/Card";
import { ConfirmDialog } from "@/components/ui/ConfirmDialog";
import { EmptyState } from "@/components/ui/EmptyState";
import { Notice } from "@/components/ui/Notice";
import { SectionHeading } from "@/components/ui/SectionHeading";
import { killProcess, listProcesses } from "@/lib/api";
import { errorToMessage, formatBytes, formatDateTime, formatNumber, formatPercent } from "@/lib/format";
import type { ProcessInfo } from "@/lib/types";

type Filter = "all" | "user" | "protected";
type SortKey = "memory" | "cpu" | "name";

const FILTERS: { id: Filter; label: string }[] = [
  { id: "all", label: "Tümü" },
  { id: "user", label: "Sonlandırılabilir" },
  { id: "protected", label: "Korumalı" },
];

export function BackgroundPage() {
  const [processes, setProcesses] = useState<ProcessInfo[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<{ tone: "success" | "error"; text: string } | null>(null);
  const [search, setSearch] = useState("");
  const [filter, setFilter] = useState<Filter>("all");
  const [sortKey, setSortKey] = useState<SortKey>("memory");
  const [live, setLive] = useState(true);
  const [target, setTarget] = useState<ProcessInfo | null>(null);
  const [killing, setKilling] = useState(false);
  const [updatedAt, setUpdatedAt] = useState<Date | null>(null);
  const busyRef = useRef(false);
  const aliveRef = useRef(true);

  const load = useCallback(async (quiet = false) => {
    if (busyRef.current) return;
    busyRef.current = true;
    if (!quiet) setLoading(true);
    try {
      const list = await listProcesses();
      if (!aliveRef.current) return;
      setProcesses(list);
      setUpdatedAt(new Date());
      setError(null);
    } catch (cause) {
      if (aliveRef.current) setError(errorToMessage(cause));
    } finally {
      busyRef.current = false;
      if (aliveRef.current && !quiet) setLoading(false);
    }
  }, []);

  useEffect(() => {
    aliveRef.current = true;
    void load();
    return () => {
      aliveRef.current = false;
    };
  }, [load]);

  useEffect(() => {
    if (!live) return;
    const timer = window.setInterval(() => {
      if (!busyRef.current && target === null) {
        void load(true);
      }
    }, 4000);
    return () => window.clearInterval(timer);
  }, [live, load, target]);

  const stats = useMemo(() => {
    const protectedCount = processes.filter((item) => item.isProtected).length;
    return {
      total: processes.length,
      protectedCount,
      killableCount: processes.length - protectedCount,
    };
  }, [processes]);

  const visible = useMemo(() => {
    const query = search.trim().toLocaleLowerCase("tr-TR");
    const filtered = processes.filter((item) => {
      if (filter === "user" && item.isProtected) return false;
      if (filter === "protected" && !item.isProtected) return false;
      if (!query) return true;
      return (
        item.name.toLocaleLowerCase("tr-TR").includes(query) ||
        String(item.pid).includes(query) ||
        (item.user ?? "").toLocaleLowerCase("tr-TR").includes(query) ||
        (item.exePath ?? "").toLocaleLowerCase("tr-TR").includes(query)
      );
    });
    return filtered.sort((a, b) => {
      if (sortKey === "cpu") return b.cpuUsage - a.cpuUsage || b.memoryBytes - a.memoryBytes;
      if (sortKey === "name") return a.name.localeCompare(b.name, "tr");
      return b.memoryBytes - a.memoryBytes;
    });
  }, [processes, search, filter, sortKey]);

  const confirmKill = async () => {
    if (!target) return;
    setKilling(true);
    try {
      const name = await killProcess(target.pid);
      setNotice({ tone: "success", text: `"${name}" (PID ${target.pid}) sonlandırıldı. Bu işlem geri alınamaz.` });
      setTarget(null);
      await load(true);
    } catch (cause) {
      setNotice({ tone: "error", text: errorToMessage(cause) });
      setTarget(null);
      await load(true);
    } finally {
      setKilling(false);
    }
  };

  return (
    <div className="space-y-6">
      <SectionHeading
        eyebrow="Yönetim"
        title="Arka Plan Süreçleri"
        description="Windows'ta çalışan tüm süreçler gerçek CPU ve bellek ölçümleriyle listelenir. Kritik sistem ve güvenlik süreçleri koruma altındadır."
        action={
          <>
            <Badge tone="neutral" className="hidden sm:inline-flex">
              {formatNumber(stats.total)} süreç · {formatNumber(stats.protectedCount)} korumalı
            </Badge>
            <Button
              size="sm"
              variant={live ? "secondary" : "primary"}
              onClick={() => setLive((value) => !value)}
              icon={live ? <Pause className="size-3.5" aria-hidden="true" /> : <Play className="size-3.5" aria-hidden="true" />}
            >
              {live ? "Canlı izlemeyi duraklat" : "Canlı izlemeyi başlat"}
            </Button>
            <Button
              size="sm"
              variant="secondary"
              onClick={() => void load()}
              loading={loading}
              icon={<RefreshCw className="size-3.5" aria-hidden="true" />}
            >
              Yenile
            </Button>
          </>
        }
      />

      {notice ? (
        <Notice tone={notice.tone} onClose={() => setNotice(null)}>
          {notice.text}
        </Notice>
      ) : null}

      {error ? (
        <Notice tone="error" onClose={() => setError(null)}>
          Süreçler okunamadı: {error}
        </Notice>
      ) : null}

      <Card className="overflow-hidden">
        <div className="flex flex-wrap items-center gap-3 border-b border-white/[0.06] p-4">
          <label className="relative min-w-[200px] flex-1">
            <span className="sr-only">Süreç ara</span>
            <Search className="pointer-events-none absolute left-3 top-1/2 size-4 -translate-y-1/2 text-mist-500" aria-hidden="true" />
            <input
              type="search"
              value={search}
              onChange={(event) => setSearch(event.target.value)}
              placeholder="Ad, PID, kullanıcı veya dosya yolu ara…"
              className="field pl-9 pr-3 text-[13px]"
            />
          </label>

          <div className="segmented" role="tablist" aria-label="Süreç filtresi">
            {FILTERS.map((item) => (
              <button
                key={item.id}
                type="button"
                role="tab"
                aria-selected={filter === item.id}
                onClick={() => setFilter(item.id)}
                className="segmented-item"
              >
                {item.label}
              </button>
            ))}
          </div>

          <select
            value={sortKey}
            onChange={(event) => setSortKey(event.target.value as SortKey)}
            aria-label="Sıralama"
            className="field h-10 w-auto min-w-[170px] px-3 text-[12.5px]"
          >
            <option value="memory">Belleğe göre sırala</option>
            <option value="cpu">CPU'ya göre sırala</option>
            <option value="name">Ada göre sırala</option>
          </select>
        </div>

        {loading && processes.length === 0 ? (
          <div className="flex items-center justify-center gap-2 py-16 text-[13px] text-mist-400">
            <LoaderCircle className="size-4 animate-spin" aria-hidden="true" />
            Süreçler okunuyor…
          </div>
        ) : visible.length === 0 ? (
          <div className="p-6">
            <EmptyState
              icon={Activity}
              title={processes.length === 0 ? "Süreç bulunamadı" : "Aramanızla eşleşen süreç yok"}
              description={
                processes.length === 0
                  ? "Süreç listesi boş döndü. Yenilemeyi deneyin."
                  : "Arama ifadenizi değiştirin veya filtreyi 'Tümü' yapın."
              }
            />
          </div>
        ) : (
          <div className="app-scroll overflow-x-auto">
            <table className="w-full min-w-[880px] border-collapse text-left text-[13px]">
              <thead>
                <tr className="border-b border-white/[0.06] text-[11px] uppercase tracking-[0.12em] text-mist-500">
                  <th className="px-4 py-3 font-medium">Süreç</th>
                  <th className="px-3 py-3 font-medium">PID</th>
                  <th className="px-3 py-3 font-medium">Kullanıcı</th>
                  <th className="px-3 py-3 text-right font-medium">CPU</th>
                  <th className="px-3 py-3 text-right font-medium">Bellek</th>
                  <th className="px-3 py-3 font-medium">Başlangıç</th>
                  <th className="px-3 py-3 font-medium">Durum</th>
                  <th className="px-4 py-3 text-right font-medium">İşlem</th>
                </tr>
              </thead>
              <tbody>
                {visible.map((item) => (
                  <tr key={item.pid} className="border-b border-white/[0.04] transition-colors last:border-0 hover:bg-white/[0.025]">
                    <td className="max-w-[260px] px-4 py-2.5">
                      <p className="truncate font-medium text-mist-100" title={item.name}>
                        {item.name || "Bilinmeyen süreç"}
                      </p>
                      {item.exePath ? (
                        <p className="truncate text-[11.5px] text-mist-500" title={item.exePath}>
                          {item.exePath}
                        </p>
                      ) : null}
                    </td>
                    <td className="px-3 py-2.5 tabular-nums text-mist-300">{item.pid}</td>
                    <td className="max-w-[140px] truncate px-3 py-2.5 text-mist-300" title={item.user ?? undefined}>
                      {item.user ?? "—"}
                    </td>
                    <td className="px-3 py-2.5 text-right tabular-nums text-mist-200">{formatPercent(item.cpuUsage, 1)}</td>
                    <td className="px-3 py-2.5 text-right tabular-nums font-medium text-mist-100">{formatBytes(item.memoryBytes)}</td>
                    <td className="whitespace-nowrap px-3 py-2.5 text-[12px] tabular-nums text-mist-400">{formatDateTime(item.startedAt)}</td>
                    <td className="px-3 py-2.5">
                      <span className="whitespace-nowrap rounded-md border border-white/[0.07] bg-white/[0.03] px-2 py-0.5 text-[11.5px] text-mist-300">
                        {item.status}
                      </span>
                    </td>
                    <td className="px-4 py-2.5 text-right">
                      {item.isProtected ? (
                        <span
                          className="inline-flex items-center gap-1.5 rounded-lg border border-violet-400/20 bg-violet-500/10 px-2 py-1 text-[11.5px] font-medium text-violet-200"
                          title={item.protectionReason ?? "Korumalı süreç"}
                        >
                          <ShieldCheck className="size-3.5" aria-hidden="true" />
                          Korumalı
                        </span>
                      ) : (
                        <Button
                          size="sm"
                          variant="ghost"
                          onClick={() => setTarget(item)}
                          className="h-8 border border-rose-400/20 bg-rose-400/[0.06] px-2.5 text-rose-300 hover:border-rose-400/40 hover:bg-rose-400/[0.12] hover:text-rose-200"
                          icon={<XCircle className="size-3.5" aria-hidden="true" />}
                        >
                          Sonlandır
                        </Button>
                      )}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </Card>

      <p className="flex items-start gap-2 text-[12px] leading-relaxed text-mist-500">
        <TriangleAlert className="mt-0.5 size-3.5 shrink-0" aria-hidden="true" />
        {updatedAt ? `Son güncelleme ${updatedAt.toLocaleTimeString("tr-TR")}. ` : ""}
        Listede {formatNumber(stats.killableCount)} süreç sonlandırılabilir. Korumalı süreçler (çekirdek, güvenlik ve WinPilot) güvenlik
        gereği sonlandırılamaz; biri hata verirse bu işlem geri alınamaz ve geçmişe kaydedilir.
      </p>

      <ConfirmDialog
        open={target !== null}
        title="Süreç sonlandırılsın mı?"
        tone="danger"
        confirmLabel="Süreci Sonlandır"
        loading={killing}
        onCancel={() => setTarget(null)}
        onConfirm={() => void confirmKill()}
        description={
          target ? (
            <>
              <p>
                <span className="font-medium text-mist-100">{target.name}</span> (PID {target.pid}) süreci zorla kapatılacak.
              </p>
              <p className="text-mist-400">
                Bu süreçteki kaydedilmemiş veriler kaybolabilir ve uygulama beklenmedik şekilde kapanabilir. Bu işlem geri
                alınamaz; yalnızca geçmişe kaydedilir.
              </p>
            </>
          ) : null
        }
      />
    </div>
  );
}
