import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { LoaderCircle, Play, RefreshCw, Search, Server, ShieldCheck, Square } from "lucide-react";

import { Badge, type BadgeTone } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { Card } from "@/components/ui/Card";
import { ConfirmDialog } from "@/components/ui/ConfirmDialog";
import { EmptyState } from "@/components/ui/EmptyState";
import { Notice } from "@/components/ui/Notice";
import { SectionHeading } from "@/components/ui/SectionHeading";
import { listServices, setServiceRunning, setServiceStartType } from "@/lib/api";
import { errorToMessage, formatNumber } from "@/lib/format";
import type { ServiceInfo } from "@/lib/types";

type Filter = "all" | "running" | "stopped" | "critical";

type PendingAction =
  | { kind: "startType"; service: ServiceInfo; startType: string }
  | { kind: "run"; service: ServiceInfo; running: boolean };

const FILTERS: { id: Filter; label: string }[] = [
  { id: "all", label: "Tümü" },
  { id: "running", label: "Çalışıyor" },
  { id: "stopped", label: "Durdu" },
  { id: "critical", label: "Korumalı" },
];

const START_TYPE_OPTIONS: { value: string; label: string }[] = [
  { value: "auto", label: "Otomatik" },
  { value: "manual", label: "Elle" },
  { value: "disabled", label: "Devre dışı" },
];

const START_TYPE_LABELS: Record<string, string> = {
  auto: "Otomatik",
  manual: "Elle",
  disabled: "Devre dışı",
  system: "Sistem (önyükleme)",
  unknown: "Bilinmiyor",
};

const STATE_LABELS: Record<string, string> = {
  running: "Çalışıyor",
  stopped: "Durdu",
  starting: "Başlıyor",
  stopping: "Duruyor",
  paused: "Duraklatıldı",
  pausing: "Duraklatılıyor",
  resuming: "Sürdürülüyor",
  unknown: "Bilinmiyor",
};

const STATE_TONES: Record<string, BadgeTone> = {
  running: "mint",
  stopped: "neutral",
  starting: "amber",
  stopping: "amber",
  paused: "azure",
  pausing: "azure",
  resuming: "azure",
  unknown: "neutral",
};

const PAGE_SIZE = 100;

export function ServicesPage() {
  const [services, setServices] = useState<ServiceInfo[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<{ tone: "success" | "error"; text: string } | null>(null);
  const [search, setSearch] = useState("");
  const [filter, setFilter] = useState<Filter>("all");
  const [limit, setLimit] = useState(PAGE_SIZE);
  const [pending, setPending] = useState<PendingAction | null>(null);
  const [saving, setSaving] = useState(false);
  const aliveRef = useRef(true);

  const load = useCallback(async (quiet = false) => {
    if (!quiet) setLoading(true);
    try {
      const list = await listServices();
      if (!aliveRef.current) return;
      setServices(list);
      setError(null);
    } catch (cause) {
      if (aliveRef.current) setError(errorToMessage(cause));
    } finally {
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
    setLimit(PAGE_SIZE);
  }, [search, filter]);

  const stats = useMemo(
    () => ({
      total: services.length,
      running: services.filter((service) => service.state === "running").length,
      critical: services.filter((service) => service.isCritical).length,
    }),
    [services],
  );

  const visible = useMemo(() => {
    const query = search.trim().toLocaleLowerCase("tr-TR");
    return services.filter((service) => {
      if (filter === "running" && service.state !== "running") return false;
      if (filter === "stopped" && service.state !== "stopped") return false;
      if (filter === "critical" && !service.isCritical) return false;
      if (!query) return true;
      return (
        service.name.toLocaleLowerCase("tr-TR").includes(query) ||
        service.displayName.toLocaleLowerCase("tr-TR").includes(query) ||
        service.description.toLocaleLowerCase("tr-TR").includes(query)
      );
    });
  }, [services, search, filter]);

  const confirmAction = async () => {
    if (!pending) return;
    setSaving(true);
    try {
      if (pending.kind === "startType") {
        const result = await setServiceStartType(pending.service.name, pending.startType);
        setNotice({
          tone: "success",
          text: result.changed
            ? `"${pending.service.displayName}" başlangıç türü "${START_TYPE_LABELS[result.startType] ?? result.startType}" olarak değiştirildi. Bu değişiklik geri alınabilir.`
            : `"${pending.service.displayName}" zaten bu başlangıç türünde.`,
        });
      } else {
        await setServiceRunning(pending.service.name, pending.running);
        setNotice({
          tone: "success",
          text: pending.running
            ? `"${pending.service.displayName}" için başlatma isteği gönderildi.`
            : `"${pending.service.displayName}" için durdurma isteği gönderildi.`,
        });
      }
      setPending(null);
      await load(true);
    } catch (cause) {
      setNotice({ tone: "error", text: errorToMessage(cause) });
      setPending(null);
      await load(true);
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="space-y-6">
      <SectionHeading
        eyebrow="Yönetim"
        title="Windows Servisleri"
        description="Servisler Hizmet Denetim Yöneticisi'nden okunur. Başlangıç türü değişiklikleri geri alınabilir; başlatma/durdurma işlemleri geri alınamaz. Zorunlu, güvenlik ve güncelleme servisleri koruma altındadır."
        action={
          <>
            <Badge tone="mint" className="hidden md:inline-flex">
              {formatNumber(stats.running)} çalışıyor
            </Badge>
            <Badge tone="neutral" className="hidden md:inline-flex">
              {formatNumber(stats.total)} servis · {formatNumber(stats.critical)} korumalı
            </Badge>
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
          Servisler okunamadı: {error}
        </Notice>
      ) : null}

      <Card className="overflow-hidden">
        <div className="flex flex-wrap items-center gap-3 border-b border-white/[0.06] p-4">
          <label className="relative min-w-[220px] flex-1">
            <span className="sr-only">Servis ara</span>
            <Search className="pointer-events-none absolute left-3 top-1/2 size-4 -translate-y-1/2 text-mist-500" aria-hidden="true" />
            <input
              type="search"
              value={search}
              onChange={(event) => setSearch(event.target.value)}
              placeholder="Servis adı, görünen ad veya açıklama ara…"
              className="field pl-9 pr-3 text-[13px]"
            />
          </label>

          <div className="segmented" role="tablist" aria-label="Servis filtresi">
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
        </div>

        {loading && services.length === 0 ? (
          <div className="flex items-center justify-center gap-2 py-16 text-[13px] text-mist-400">
            <LoaderCircle className="size-4 animate-spin" aria-hidden="true" />
            Servisler okunuyor…
          </div>
        ) : visible.length === 0 ? (
          <div className="p-6">
            <EmptyState
              icon={Server}
              title={services.length === 0 ? "Servis bulunamadı" : "Filtreyle eşleşen servis yok"}
              description={
                services.length === 0
                  ? "Hizmet Denetim Yöneticisi'nden servis listesi boş döndü."
                  : "Arama ifadenizi değiştirin veya 'Tümü' filtresine dönün."
              }
            />
          </div>
        ) : (
          <>
            <div className="app-scroll overflow-x-auto">
              <table className="w-full min-w-[900px] border-collapse text-left text-[13px]">
                <thead>
                  <tr className="border-b border-white/[0.06] text-[11px] uppercase tracking-[0.12em] text-mist-500">
                    <th className="px-4 py-3 font-medium">Servis</th>
                    <th className="px-3 py-3 font-medium">Durum</th>
                    <th className="px-3 py-3 font-medium">Başlangıç türü</th>
                    <th className="px-3 py-3 font-medium">Hesap</th>
                    <th className="px-4 py-3 text-right font-medium">İşlem</th>
                  </tr>
                </thead>
                <tbody>
                  {visible.slice(0, limit).map((service) => (
                    <tr key={service.name} className="border-b border-white/[0.04] align-top transition-colors last:border-0 hover:bg-white/[0.025]">
                      <td className="max-w-[380px] px-4 py-3">
                        <div className="flex flex-wrap items-center gap-2">
                          <p className="font-medium text-mist-100">{service.displayName}</p>
                          {service.isCritical ? (
                            <span
                              className="inline-flex items-center gap-1 rounded-md border border-violet-400/20 bg-violet-500/10 px-1.5 py-0.5 text-[10.5px] font-medium text-violet-200"
                              title={service.protectionReason ?? "Korumalı servis"}
                            >
                              <ShieldCheck className="size-3" aria-hidden="true" />
                              Korumalı
                            </span>
                          ) : null}
                        </div>
                        <p className="mt-0.5 font-mono text-[11.5px] text-mist-500">{service.name}</p>
                        {service.description ? (
                          <p className="mt-1 line-clamp-2 text-[12px] leading-relaxed text-mist-400" title={service.description}>
                            {service.description}
                          </p>
                        ) : null}
                      </td>
                      <td className="whitespace-nowrap px-3 py-3">
                        <Badge tone={STATE_TONES[service.state] ?? "neutral"}>{STATE_LABELS[service.state] ?? service.state}</Badge>
                        {service.pid !== null ? <p className="mt-1 text-[11px] text-mist-500">PID {service.pid}</p> : null}
                      </td>
                      <td className="whitespace-nowrap px-3 py-3">
                        {service.isCritical ? (
                          <span className="text-[12.5px] text-mist-300" title={service.protectionReason ?? undefined}>
                            {START_TYPE_LABELS[service.startType] ?? service.startType}
                          </span>
                        ) : (
                          <select
                            value={START_TYPE_OPTIONS.some((option) => option.value === service.startType) ? service.startType : ""}
                            disabled={saving}
                            aria-label={`${service.displayName} başlangıç türü`}
                            onChange={(event) => {
                              if (event.target.value && event.target.value !== service.startType) {
                                setPending({ kind: "startType", service, startType: event.target.value });
                              }
                            }}
                            className="h-8 rounded-lg border border-white/[0.09] bg-ink-950/60 px-2 text-[12.5px] text-mist-100 outline-none transition-colors focus:border-violet-400/50 disabled:opacity-50"
                          >
                            {!START_TYPE_OPTIONS.some((option) => option.value === service.startType) ? (
                              <option value="">{START_TYPE_LABELS[service.startType] ?? service.startType}</option>
                            ) : null}
                            {START_TYPE_OPTIONS.map((option) => (
                              <option key={option.value} value={option.value}>
                                {option.label}
                              </option>
                            ))}
                          </select>
                        )}
                      </td>
                      <td className="max-w-[150px] truncate px-3 py-3 text-[12px] text-mist-400" title={service.account || undefined}>
                        {service.account || "—"}
                      </td>
                      <td className="whitespace-nowrap px-4 py-3 text-right">
                        {service.isCritical ? (
                          <span className="text-[11.5px] text-mist-500" title={service.protectionReason ?? undefined}>
                            Salt okunur
                          </span>
                        ) : service.state === "running" ? (
                          <Button
                            size="sm"
                            variant="secondary"
                            disabled={saving}
                            icon={<Square className="size-3" aria-hidden="true" />}
                            onClick={() => setPending({ kind: "run", service, running: false })}
                            className="border-rose-400/20 bg-rose-400/[0.06] text-rose-300 hover:border-rose-400/40 hover:bg-rose-400/[0.12] hover:text-rose-200"
                          >
                            Durdur
                          </Button>
                        ) : service.state === "stopped" ? (
                          <Button
                            size="sm"
                            variant="secondary"
                            disabled={saving}
                            icon={<Play className="size-3" aria-hidden="true" />}
                            onClick={() => setPending({ kind: "run", service, running: true })}
                          >
                            Başlat
                          </Button>
                        ) : (
                          <span className="text-[11.5px] text-mist-500">İşlem sürüyor</span>
                        )}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
            {visible.length > limit ? (
              <div className="flex items-center justify-between gap-3 border-t border-white/[0.06] px-4 py-3 text-[12.5px] text-mist-400">
                <span>
                  {formatNumber(limit)} / {formatNumber(visible.length)} servis gösteriliyor
                </span>
                <Button size="sm" variant="secondary" onClick={() => setLimit((value) => value + PAGE_SIZE)}>
                  Daha fazla göster
                </Button>
              </div>
            ) : null}
          </>
        )}
      </Card>

      <ConfirmDialog
        open={pending !== null}
        tone={pending?.kind === "run" && !pending.running ? "danger" : "primary"}
        title={
          pending === null
            ? ""
            : pending.kind === "startType"
              ? "Başlangıç türü değiştirilsin mi?"
              : pending.running
                ? "Servis başlatılsın mı?"
                : "Servis durdurulsun mu?"
        }
        confirmLabel={
          pending === null
            ? "Onayla"
            : pending.kind === "startType"
              ? "Değiştir"
              : pending.running
                ? "Başlat"
                : "Durdur"
        }
        loading={saving}
        onCancel={() => setPending(null)}
        onConfirm={() => void confirmAction()}
        description={
          pending === null ? null : pending.kind === "startType" ? (
            <>
              <p>
                <span className="font-medium text-mist-100">{pending.service.displayName}</span> ({pending.service.name}) için başlangıç türü{" "}
                <span className="font-medium text-mist-100">
                  {START_TYPE_LABEL_SAFE(pending.service.startType)} → {START_TYPE_LABELS[pending.startType] ?? pending.startType}
                </span>{" "}
                olarak değiştirilecek.
              </p>
              <p className="text-mist-400">
                {pending.startType === "disabled"
                  ? "Devre dışı bırakılan servis, elle veya bir uygulama tarafından başlatılamaz. Bağımlı olduğu uygulamalar çalışmayabilir; önce 'Elle' yapmayı deneyin."
                  : pending.startType === "manual"
                    ? "Elle başlangıçta servis yalnızca bir uygulama veya Windows gerektirdiğinde başlar; açılış süresi kısalabilir."
                    : "Otomatik başlangıçta servis her açılışta çalışır; özellikle gecikmeli başlatma gerektiren servislerde açılış süresi uzayabilir."}
              </p>
              <p className="text-mist-400">Bu değişiklik geri alınabilir ve Geri Yükleme sayfasında görünür.</p>
            </>
          ) : (
            <>
              <p>
                <span className="font-medium text-mist-100">{pending.service.displayName}</span> ({pending.service.name}){" "}
                {pending.running ? "başlatılacak." : "durdurulacak."}
              </p>
              <p className="text-mist-400">
                {pending.running
                  ? "Servis çalışmaya başlar ve kaynak kullanımı artabilir."
                  : "Bu servise bağlı özellikler veya uygulamalar çalışmayı durdurabilir. Bağımlı servisler varsa işlem reddedilebilir."}
              </p>
              <p className="text-mist-400">Bu işlem geri alınamaz; yalnızca geçmişe kaydedilir ve gerekirse servisi elle yeniden başlatabilirsiniz.</p>
            </>
          )
        }
      />
    </div>
  );
}

function START_TYPE_LABEL_SAFE(key: string): string {
  return START_TYPE_LABELS[key] ?? key;
}
