import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { FolderOpen, LoaderCircle, RefreshCw, Rocket, Search, ShieldAlert, ShieldCheck } from "lucide-react";

import { Badge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { Card } from "@/components/ui/Card";
import { ConfirmDialog } from "@/components/ui/ConfirmDialog";
import { EmptyState } from "@/components/ui/EmptyState";
import { Notice } from "@/components/ui/Notice";
import { SectionHeading } from "@/components/ui/SectionHeading";
import { Toggle } from "@/components/ui/Toggle";
import { listStartup, setStartupEnabled } from "@/lib/api";
import { errorToMessage, formatNumber } from "@/lib/format";
import type { StartupEntry } from "@/lib/types";

function sourceLabel(source: string): string {
  if (source === "registry32") return "Kayıt Defteri (32-bit)";
  if (source === "folder") return "Başlangıç Klasörü";
  return "Kayıt Defteri";
}

export function StartupPage() {
  const [entries, setEntries] = useState<StartupEntry[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<{ tone: "success" | "error"; text: string } | null>(null);
  const [search, setSearch] = useState("");
  const [pending, setPending] = useState<StartupEntry | null>(null);
  const [saving, setSaving] = useState(false);
  const aliveRef = useRef(true);

  const load = useCallback(async () => {
    setLoading(true);
    try {
      const list = await listStartup();
      if (!aliveRef.current) return;
      setEntries(list);
      setError(null);
    } catch (cause) {
      if (aliveRef.current) setError(errorToMessage(cause));
    } finally {
      if (aliveRef.current) setLoading(false);
    }
  }, []);

  useEffect(() => {
    aliveRef.current = true;
    void load();
    return () => {
      aliveRef.current = false;
    };
  }, [load]);

  const stats = useMemo(() => {
    const enabled = entries.filter((entry) => entry.enabled).length;
    return { total: entries.length, enabled, disabled: entries.length - enabled };
  }, [entries]);

  const visible = useMemo(() => {
    const query = search.trim().toLocaleLowerCase("tr-TR");
    if (!query) return entries;
    return entries.filter(
      (entry) =>
        entry.name.toLocaleLowerCase("tr-TR").includes(query) ||
        entry.command.toLocaleLowerCase("tr-TR").includes(query) ||
        entry.location.toLocaleLowerCase("tr-TR").includes(query),
    );
  }, [entries, search]);

  const confirmToggle = async () => {
    if (!pending) return;
    const nextEnabled = !pending.enabled;
    setSaving(true);
    try {
      const result = await setStartupEnabled(pending.id, nextEnabled);
      if (result.changed) {
        setNotice({
          tone: "success",
          text: `"${pending.name}" ${nextEnabled ? "Windows açılışında çalışacak şekilde açıldı" : "devre dışı bırakıldı"}. Bu değişiklik Geri Yükleme sayfasından geri alınabilir.`,
        });
      } else {
        setNotice({ tone: "success", text: `"${pending.name}" zaten istenen durumdaydı.` });
      }
      setPending(null);
      await load();
    } catch (cause) {
      setNotice({ tone: "error", text: errorToMessage(cause) });
      setPending(null);
      await load();
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="space-y-6">
      <SectionHeading
        eyebrow="Yönetim"
        title="Başlangıç Programları"
        description="Windows açılışında otomatik başlayan kayıt defteri girdileri ve Başlangıç klasörü öğeleri. Devre dışı bırakma, hiçbir dosyayı silmeden Windows'un Başlangıç Onayı durumunu değiştirir."
        action={
          <>
            <Badge tone="mint" className="hidden sm:inline-flex">
              {formatNumber(stats.enabled)} etkin
            </Badge>
            <Badge tone="neutral" className="hidden sm:inline-flex">
              {formatNumber(stats.disabled)} devre dışı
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
          Başlangıç öğeleri okunamadı: {error}
        </Notice>
      ) : null}

      <Card className="overflow-hidden">
        <div className="flex flex-wrap items-center gap-3 border-b border-white/[0.06] p-4">
          <label className="relative min-w-[220px] flex-1">
            <span className="sr-only">Başlangıç öğesi ara</span>
            <Search className="pointer-events-none absolute left-3 top-1/2 size-4 -translate-y-1/2 text-mist-500" aria-hidden="true" />
            <input
              type="search"
              value={search}
              onChange={(event) => setSearch(event.target.value)}
              placeholder="Ad, komut veya konum ara…"
              className="field pl-9 pr-3 text-[13px]"
            />
          </label>
          <p className="text-[12px] text-mist-500">Değişiklikler anında etkilidir ve geri alınabilir.</p>
        </div>

        {loading && entries.length === 0 ? (
          <div className="flex items-center justify-center gap-2 py-16 text-[13px] text-mist-400">
            <LoaderCircle className="size-4 animate-spin" aria-hidden="true" />
            Başlangıç öğeleri okunuyor…
          </div>
        ) : visible.length === 0 ? (
          <div className="p-6">
            <EmptyState
              icon={Rocket}
              title={entries.length === 0 ? "Başlangıç öğesi bulunamadı" : "Aramanızla eşleşen öğe yok"}
              description={
                entries.length === 0
                  ? "Kayıt defteri Run anahtarlarında ve Başlangıç klasörlerinde öğe yok."
                  : "Farklı bir arama ifadesi deneyin."
              }
            />
          </div>
        ) : (
          <ul className="divide-y divide-white/[0.05]">
            {visible.map((entry) => (
              <li key={entry.id} className="flex items-start gap-4 px-4 py-3.5 transition-colors hover:bg-white/[0.02]">
                <span
                  className="mt-0.5 grid size-9 shrink-0 place-items-center rounded-xl border border-white/[0.07] bg-white/[0.03] text-mist-300"
                  aria-hidden="true"
                >
                  {entry.source === "folder" ? <FolderOpen className="size-4" strokeWidth={1.9} /> : <Rocket className="size-4" strokeWidth={1.9} />}
                </span>

                <div className="min-w-0 flex-1">
                  <div className="flex flex-wrap items-center gap-2">
                    <p className="font-medium text-mist-50">{entry.name}</p>
                    <Badge tone={entry.source === "folder" ? "azure" : "neutral"}>{sourceLabel(entry.source)}</Badge>
                    {entry.requiresAdmin ? (
                      <Badge tone="amber" icon={<ShieldAlert className="size-3 w-3" aria-hidden="true" />}>
                        Yönetici gerekir
                      </Badge>
                    ) : null}
                    {entry.isProtected ? (
                      <Badge tone="violet" icon={<ShieldCheck className="size-3 w-3" aria-hidden="true" />}>
                        Korumalı
                      </Badge>
                    ) : null}
                  </div>
                  <p className="mt-1 truncate text-[12px] text-mist-400" title={entry.command}>
                    {entry.command || "—"}
                  </p>
                  <p className="mt-0.5 text-[11.5px] text-mist-500">{entry.location}</p>
                </div>

                <div className="flex shrink-0 flex-col items-end gap-1.5 pt-0.5">
                  <Toggle
                    checked={entry.enabled}
                    disabled={entry.isProtected}
                    label={
                      entry.isProtected
                        ? `${entry.name} güvenlik gereği korunuyor`
                        : entry.enabled
                          ? `${entry.name} öğesini devre dışı bırak`
                          : `${entry.name} öğesini aç`
                    }
                    onChange={() => {
                      if (!entry.isProtected) setPending(entry);
                    }}
                  />
                  <span
                    className={`text-[11px] font-medium ${
                      entry.isProtected ? "text-violet-300" : entry.enabled ? "text-mint-400" : "text-mist-500"
                    }`}
                    title={entry.protectionReason ?? undefined}
                  >
                    {entry.isProtected ? "Korunuyor" : entry.enabled ? "Etkin" : "Devre dışı"}
                  </span>
                </div>
              </li>
            ))}
          </ul>
        )}
      </Card>

      <ConfirmDialog
        open={pending !== null}
        title={pending && !pending.enabled ? "Başlangıç öğesi açılsın mı?" : "Başlangıç öğesi devre dışı bırakılsın mı?"}
        confirmLabel={pending && !pending.enabled ? "Aç" : "Devre Dışı Bırak"}
        loading={saving}
        onCancel={() => setPending(null)}
        onConfirm={() => void confirmToggle()}
        description={
          pending ? (
            <>
              <p>
                <span className="font-medium text-mist-100">{pending.name}</span>{" "}
                {pending.enabled
                  ? "Windows açılışında otomatik çalışmayacak."
                  : "Windows açılışında otomatik olarak çalışacak."}
              </p>
              <p className="text-mist-400">
                {pending.enabled
                  ? "Beklenen fayda: açılış süresi kısalır ve arka plan yükü azalır. Girdi veya dosya silinmez; yalnızca Windows Başlangıç Onayı durumu değişir. İstediğinizde geri açabilir veya Geri Yükleme sayfasından geri alabilirsiniz."
                  : "Bu öğe bir sonraki açılışta çalışmaya başlar. İstenmeyen bir öğeyi açtıysanız tekrar devre dışı bırakabilirsiniz."}
              </p>
            </>
          ) : null
        }
      />
    </div>
  );
}
