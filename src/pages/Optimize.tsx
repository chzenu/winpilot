import { useCallback, useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { Check, Info, LoaderCircle, RefreshCw, ShieldAlert, Sparkles, TriangleAlert, Zap } from "lucide-react";

import { Badge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { Card } from "@/components/ui/Card";
import { ConfirmDialog } from "@/components/ui/ConfirmDialog";
import { Notice } from "@/components/ui/Notice";
import { SectionHeading } from "@/components/ui/SectionHeading";
import { applyOptimization, listTweaks } from "@/lib/api";
import { cn } from "@/lib/cn";
import { errorToMessage } from "@/lib/format";
import type { OptimizeSummary, TweakInfo } from "@/lib/types";

function defaultSelection(tweaks: TweakInfo[]): Set<string> {
  return new Set(tweaks.filter((tweak) => tweak.optimizeDefault && tweak.available && !tweak.applied).map((tweak) => tweak.id));
}

export function OptimizePage() {
  const [tweaks, setTweaks] = useState<TweakInfo[]>([]);
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [confirming, setConfirming] = useState(false);
  const [applying, setApplying] = useState(false);
  const [summary, setSummary] = useState<OptimizeSummary | null>(null);
  const [notice, setNotice] = useState<{ tone: "success" | "error"; text: string } | null>(null);
  const aliveRef = useRef(true);

  const load = useCallback(async (resetSelection: boolean) => {
    setLoading(true);
    try {
      const list = await listTweaks();
      if (!aliveRef.current) return;
      setTweaks(list);
      setError(null);
      if (resetSelection) {
        setSelected(defaultSelection(list));
      } else {
        // Seçimi yalnızca hâlâ geçerli (kullanılabilir ve uygulanmamış) ayarlarla sınırla.
        const valid = new Set(list.filter((tweak) => tweak.available && !tweak.applied).map((tweak) => tweak.id));
        setSelected((previous) => new Set([...previous].filter((id) => valid.has(id))));
      }
    } catch (cause) {
      if (aliveRef.current) setError(errorToMessage(cause));
    } finally {
      if (aliveRef.current) setLoading(false);
    }
  }, []);

  useEffect(() => {
    aliveRef.current = true;
    void load(true);
    return () => {
      aliveRef.current = false;
    };
  }, [load]);

  const selectable = useMemo(() => tweaks.filter((tweak) => tweak.available && !tweak.applied), [tweaks]);
  const appliedTweaks = useMemo(() => tweaks.filter((tweak) => tweak.applied), [tweaks]);
  const unavailableTweaks = useMemo(() => tweaks.filter((tweak) => !tweak.available), [tweaks]);

  const selectedTweaks = useMemo(() => tweaks.filter((tweak) => selected.has(tweak.id)), [tweaks, selected]);
  const selectedRequiresAdmin = selectedTweaks.some((tweak) => tweak.requiresAdmin);

  const toggle = (id: string) => {
    setSelected((previous) => {
      const next = new Set(previous);
      if (next.has(id)) {
        next.delete(id);
      } else {
        next.add(id);
      }
      return next;
    });
  };

  const selectAll = () => setSelected(new Set(selectable.map((tweak) => tweak.id)));
  const clearAll = () => setSelected(new Set());

  const apply = async () => {
    setApplying(true);
    setSummary(null);
    setNotice(null);
    try {
      const result = await applyOptimization([...selected]);
      setSummary(result);
      setConfirming(false);
      if (result.failures.length > 0) {
        setNotice({
          tone: "error",
          text: `${result.appliedCount} ayar uygulandı, ${result.failures.length} ayar uygulanamadı. Ayrıntılar aşağıda.`,
        });
      } else {
        setNotice({
          tone: "success",
          text: `${result.appliedCount} ayar uygulandı. Tüm değişiklikler Geri Yükleme sayfasından geri alınabilir.`,
        });
      }
      await load(true);
    } catch (cause) {
      setConfirming(false);
      setNotice({ tone: "error", text: errorToMessage(cause) });
      await load(false);
    } finally {
      setApplying(false);
    }
  };

  const nothingToDo = !loading && selectable.length === 0 && appliedTweaks.length > 0;

  return (
    <div className="space-y-6">
      <SectionHeading
        eyebrow="Optimizasyon"
        title="Tek Tık Optimizasyon"
        description="Güvenli ve geri alınabilir öneriler hazır. Uygulanacakları seçin, onaylayın ve tek tıkla uygulayın; hiçbir şey sizin onayınız olmadan değişmez."
        action={
          <>
            <Badge tone="mint" className="hidden sm:inline-flex">
              {appliedTweaks.length} / {tweaks.length} zaten uygulanmış
            </Badge>
            <Button
              size="sm"
              variant="secondary"
              onClick={() => void load(false)}
              loading={loading}
              icon={<RefreshCw className="size-3.5" aria-hidden="true" />}
            >
              Yenile
            </Button>
          </>
        }
      />

      <div className="grid gap-3 sm:grid-cols-3">
        <OptimizeStat
          icon={<Zap className="size-4" aria-hidden="true" />}
          label="Uygulanabilir öneri"
          value={String(selectable.length)}
          tone="violet"
        />
        <OptimizeStat
          icon={<Check className="size-4" aria-hidden="true" />}
          label="Zaten uygulanmış"
          value={String(appliedTweaks.length)}
          tone="mint"
        />
        <OptimizeStat
          icon={<Sparkles className="size-4" aria-hidden="true" />}
          label="Şu an seçili"
          value={String(selected.size)}
          tone="azure"
        />
      </div>

      {notice ? (
        <Notice tone={notice.tone} onClose={() => setNotice(null)}>
          {notice.text}
        </Notice>
      ) : null}

      {summary ? (
        <Card className="border-violet-400/20 p-4 sm:p-5">
          <p className="flex items-center gap-2 font-display text-[14px] font-semibold text-mist-50">
            <Sparkles className="size-4 text-violet-300" aria-hidden="true" />
            Uygulama özeti
          </p>
          {summary.appliedTitles.length > 0 ? (
            <ul className="mt-2.5 grid gap-1.5 sm:grid-cols-2">
              {summary.appliedTitles.map((title) => (
                <li key={title} className="flex items-start gap-2 text-[12.5px] text-mist-200">
                  <Check className="mt-0.5 size-3.5 shrink-0 text-mint-400" aria-hidden="true" />
                  {title}
                </li>
              ))}
            </ul>
          ) : (
            <p className="mt-1.5 text-[12.5px] text-mist-400">Bu çalıştırmada yeni bir ayar uygulanmadı; seçilenler zaten etkin olabilir.</p>
          )}
          {summary.failures.length > 0 ? (
            <ul className="mt-3 space-y-1.5 border-t border-white/[0.06] pt-3">
              {summary.failures.map((failure) => (
                <li key={failure} className="flex items-start gap-2 text-[12.5px] text-rose-300">
                  <TriangleAlert className="mt-0.5 size-3.5 shrink-0" aria-hidden="true" />
                  {failure}
                </li>
              ))}
            </ul>
          ) : null}
        </Card>
      ) : null}

      {error ? (
        <Notice tone="error" onClose={() => setError(null)}>
          Öneriler okunamadı: {error}
        </Notice>
      ) : null}

      <Card className="p-4 sm:p-5">
        <div className="flex flex-wrap items-start gap-3">
          <span className="grid size-10 shrink-0 place-items-center rounded-xl border border-violet-400/25 bg-violet-500/12 text-violet-300" aria-hidden="true">
            <Info className="size-5" strokeWidth={1.9} />
          </span>
          <div className="min-w-0 flex-1">
            <p className="font-display text-[14px] font-semibold text-mist-50">Nasıl çalışır?</p>
            <p className="mt-1 text-[13px] leading-relaxed text-mist-400">
              1) Aşağıdan uygulamak istediklerinizi seçin. 2) Her ayarın faydasını ve yan etkisini okuyup onaylayın. 3) WinPilot yalnızca
              seçtiklerinizi uygular, önceki değerleri saklar ve raporlar. Geri almak için <span className="text-mist-200">Geri Yükleme</span>{" "}
              sayfasını kullanın. Önerilen varsayılanlar dışında hiçbir ayar kendiliğinden değişmez.
            </p>
          </div>
        </div>
      </Card>

      {loading && tweaks.length === 0 ? (
        <div className="flex items-center justify-center gap-2 py-16 text-[13px] text-mist-400">
          <LoaderCircle className="size-4 animate-spin" aria-hidden="true" />
          Öneriler hazırlanıyor…
        </div>
      ) : nothingToDo ? (
        <Notice tone="success">
          Önerilen tüm ayarlar zaten uygulanmış görünüyor. İstediğiniz zaman Geri Yükleme sayfasından geri alabilir veya İnce Ayarlar
          sayfasından tek tek değiştirebilirsiniz.
        </Notice>
      ) : (
        <>
          <div className="flex flex-wrap items-center justify-between gap-2">
            <p className="text-[12.5px] text-mist-400">
              {selected.size} ayar seçili · {selectable.length} uygulanabilir öneri
            </p>
            <div className="flex items-center gap-2">
              <Button size="sm" variant="ghost" onClick={selectAll} disabled={selected.size === selectable.length || selectable.length === 0}>
                Tümünü seç
              </Button>
              <Button size="sm" variant="ghost" onClick={clearAll} disabled={selected.size === 0}>
                Seçimi temizle
              </Button>
            </div>
          </div>

          <div className="grid gap-3 lg:grid-cols-2">
            {selectable.map((tweak, index) => {
              const isSelected = selected.has(tweak.id);
              return (
                <button
                  key={tweak.id}
                  type="button"
                  role="checkbox"
                  aria-checked={isSelected}
                  onClick={() => toggle(tweak.id)}
                  style={{ animationDelay: `${index * 40}ms` }}
                  className={cn(
                    "glass-card group animate-rise rounded-2xl p-4 text-left transition-all duration-200",
                    isSelected
                      ? "border-violet-400/40 bg-gradient-to-br from-violet-500/[0.12] to-azure-500/[0.05] shadow-[0_0_34px_-18px_rgba(139,92,246,0.9)]"
                      : "hover:border-white/[0.14]",
                  )}
                >
                  <div className="flex items-start gap-3.5">
                    <span
                      className={cn(
                        "mt-0.5 grid size-5 shrink-0 place-items-center rounded-md border transition-all duration-200",
                        isSelected
                          ? "border-violet-400 bg-gradient-to-br from-violet-500 to-azure-500 text-white"
                          : "border-white/15 bg-white/[0.03] text-transparent group-hover:border-white/30",
                      )}
                      aria-hidden="true"
                    >
                      <Check className="size-3.5" strokeWidth={3} />
                    </span>

                    <div className="min-w-0 flex-1">
                      <div className="flex flex-wrap items-center gap-2">
                        <Badge tone="violet">{tweak.groupLabel}</Badge>
                        <h3 className="font-display text-[14px] font-semibold tracking-tight text-mist-50">{tweak.title}</h3>
                        {tweak.requiresAdmin ? (
                          <Badge tone="amber" icon={<ShieldAlert className="size-3" aria-hidden="true" />}>
                            Yönetici gerekir
                          </Badge>
                        ) : null}
                      </div>
                      <p className="mt-1 text-[12.5px] leading-relaxed text-mist-300">{tweak.description}</p>
                      <p className="mt-2 flex items-start gap-1.5 text-[12px] leading-relaxed text-mist-400">
                        <Zap className="mt-0.5 size-3.5 shrink-0 text-mint-400" aria-hidden="true" />
                        <span>
                          <span className="font-medium text-mist-200">Fayda:</span> {tweak.benefit}
                        </span>
                      </p>
                      <p className="mt-1 flex items-start gap-1.5 text-[12px] leading-relaxed text-mist-400">
                        <TriangleAlert className="mt-0.5 size-3.5 shrink-0 text-amber-400" aria-hidden="true" />
                        <span>
                          <span className="font-medium text-mist-200">Yan etki:</span> {tweak.sideEffect}
                        </span>
                      </p>
                    </div>
                  </div>
                </button>
              );
            })}
          </div>
        </>
      )}

      {appliedTweaks.length > 0 ? (
        <section>
          <h2 className="mb-2.5 font-display text-[15px] font-semibold tracking-tight text-mist-100">Zaten uygulanmış ayarlar</h2>
          <div className="flex flex-wrap gap-2">
            {appliedTweaks.map((tweak) => (
              <span
                key={tweak.id}
                className="inline-flex items-center gap-1.5 rounded-lg border border-mint-400/20 bg-mint-400/[0.07] px-2.5 py-1.5 text-[12px] text-mist-200"
              >
                <Check className="size-3.5 text-mint-400" aria-hidden="true" />
                {tweak.title}
              </span>
            ))}
          </div>
        </section>
      ) : null}

      {unavailableTweaks.length > 0 ? (
        <section>
          <h2 className="mb-2.5 font-display text-[15px] font-semibold tracking-tight text-mist-100">Bu sürümde kullanılamayanlar</h2>
          <ul className="space-y-1.5">
            {unavailableTweaks.map((tweak) => (
              <li key={tweak.id} className="text-[12.5px] leading-relaxed text-mist-400">
                <span className="font-medium text-mist-200">{tweak.title}:</span> {tweak.unavailableReason ?? "Bu Windows sürümünde desteklenmiyor."}
              </li>
            ))}
          </ul>
        </section>
      ) : null}

      {/* Alt eylem çubuğu */}
      <div className="sticky bottom-0 z-20 -mx-1 rounded-2xl border border-white/[0.08] bg-ink-900/85 px-4 py-3 shadow-[0_-12px_40px_-18px_rgba(0,0,0,0.9)] backdrop-blur-xl">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="min-w-0">
            <p className="text-[13px] font-medium text-mist-100">{selected.size} ayar uygulanacak</p>
            <p className="truncate text-[12px] text-mist-400">
              {selected.size === 0 ? "Uygulamak için en az bir ayar seçin." : "Onayladıktan sonra uygulanır; tümü geri alınabilir."}
            </p>
          </div>
          <Button
            variant="primary"
            onClick={() => setConfirming(true)}
            disabled={selected.size === 0}
            icon={<Zap className="size-4" aria-hidden="true" />}
          >
            Seçilenleri Uygula ({selected.size})
          </Button>
        </div>
      </div>

      <ConfirmDialog
        open={confirming}
        title="Optimizasyon uygulansın mı?"
        confirmLabel={`${selectedTweaks.length} Ayarı Uygula`}
        loading={applying}
        onCancel={() => setConfirming(false)}
        onConfirm={() => void apply()}
        description={
          <>
            <p>Aşağıdaki {selectedTweaks.length} ayar kayıt defterine uygulanacak:</p>
            <ul className="app-scroll max-h-44 space-y-1 overflow-y-auto rounded-xl border border-white/[0.07] bg-ink-950/50 p-2.5 text-[12.5px] text-mist-200">
              {selectedTweaks.slice(0, 12).map((tweak) => (
                <li key={tweak.id} className="flex items-start gap-2">
                  <Check className="mt-0.5 size-3.5 shrink-0 text-violet-300" aria-hidden="true" />
                  {tweak.title}
                </li>
              ))}
              {selectedTweaks.length > 12 ? <li className="text-mist-400">… ve {selectedTweaks.length - 12} ayar daha</li> : null}
            </ul>
            <p className="text-mist-400">
              Her değişikliğin önceki değeri saklanır; Geri Yükleme sayfasından tek tek veya toplu geri alabilirsiniz. Bazı ayarların
              etkili olması için oturumu kapatıp açmanız veya ilgili uygulamayı yeniden başlatmanız gerekebilir.
            </p>
            {selectedRequiresAdmin ? (
              <p className="flex items-start gap-1.5 text-amber-300/90">
                <ShieldAlert className="mt-0.5 size-3.5 shrink-0" aria-hidden="true" />
                Seçtiğiniz ayarlardan bazıları yönetici izni ister; WinPilot yönetici olarak çalışmıyorsa yalnızca izin gerektirmeyenler
                uygulanır.
              </p>
            ) : null}
          </>
        }
      />
    </div>
  );
}

function OptimizeStat({
  icon,
  label,
  value,
  tone,
}: {
  icon: ReactNode;
  label: string;
  value: string;
  tone: "violet" | "mint" | "azure";
}) {
  const toneClass = {
    violet: "border-violet-500/25 bg-violet-500/12 text-violet-300",
    mint: "border-mint-400/25 bg-mint-400/10 text-mint-400",
    azure: "border-azure-500/25 bg-azure-500/12 text-azure-400",
  }[tone];

  return (
    <div className="glass-card glass-card-hover flex items-center gap-3 rounded-2xl p-4">
      <span className={cn("grid size-10 shrink-0 place-items-center rounded-xl border", toneClass)} aria-hidden="true">
        {icon}
      </span>
      <div className="min-w-0">
        <p className="eyebrow">{label}</p>
        <p className="mt-0.5 font-display text-[21px] font-semibold leading-none tracking-tight tabular-nums text-mist-50">{value}</p>
      </div>
    </div>
  );
}
