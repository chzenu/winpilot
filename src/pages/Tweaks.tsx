import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  BatteryCharging,
  Gamepad2,
  Gauge,
  Info,
  LoaderCircle,
  Palette,
  RefreshCw,
  ShieldAlert,
  ShieldCheck,
  SlidersHorizontal,
  Sparkles,
  TriangleAlert,
  Zap,
} from "lucide-react";

import { Badge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { Card } from "@/components/ui/Card";
import { ConfirmDialog } from "@/components/ui/ConfirmDialog";
import { Notice } from "@/components/ui/Notice";
import { SectionHeading } from "@/components/ui/SectionHeading";
import { Toggle } from "@/components/ui/Toggle";
import { listPowerPlans, listTweaks, setPowerPlan, setTweak } from "@/lib/api";
import { cn } from "@/lib/cn";
import { errorToMessage } from "@/lib/format";
import type { PowerPlan, TweakInfo } from "@/lib/types";

type Pending =
  | { kind: "tweak"; tweak: TweakInfo; enable: boolean }
  | { kind: "power"; plan: PowerPlan };

const GROUP_ORDER = ["privacy", "performance", "appearance", "gaming"];

export function TweaksPage() {
  const [tweaks, setTweaks] = useState<TweakInfo[]>([]);
  const [plans, setPlans] = useState<PowerPlan[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<{ tone: "success" | "error" | "info"; text: string } | null>(null);
  const [pending, setPending] = useState<Pending | null>(null);
  const [saving, setSaving] = useState(false);
  const aliveRef = useRef(true);

  const load = useCallback(async (quiet = false) => {
    if (!quiet) setLoading(true);
    try {
      const [tweakList, planList] = await Promise.all([listTweaks(), listPowerPlans()]);
      if (!aliveRef.current) return;
      setTweaks(tweakList);
      setPlans(planList);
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

  const groups = useMemo(() => {
    const map = new Map<string, { label: string; items: TweakInfo[] }>();
    for (const tweak of tweaks) {
      const existing = map.get(tweak.group);
      if (existing) {
        existing.items.push(tweak);
      } else {
        map.set(tweak.group, { label: tweak.groupLabel, items: [tweak] });
      }
    }
    return [...map.entries()].sort(([a], [b]) => {
      const ai = GROUP_ORDER.indexOf(a);
      const bi = GROUP_ORDER.indexOf(b);
      return (ai === -1 ? 99 : ai) - (bi === -1 ? 99 : bi);
    });
  }, [tweaks]);

  const appliedCount = tweaks.filter((tweak) => tweak.applied).length;

  const confirm = async () => {
    if (!pending) return;
    setSaving(true);
    try {
      if (pending.kind === "tweak") {
        const { tweak, enable } = pending;
        const changed = await setTweak(tweak.id, enable);
        setNotice({
          tone: "success",
          text: changed
            ? `"${tweak.title}" ${enable ? "uygulandı" : "Windows varsayılanına döndürüldü"}. Değişiklik geri alınabilir.`
            : `"${tweak.title}" zaten istenen durumda; değişiklik yapılmadı.`,
        });
        await load(true);
      } else {
        const { plan } = pending;
        const updated = await setPowerPlan(plan.guid);
        setPlans(updated);
        setNotice({ tone: "success", text: `Etkin güç planı "${plan.name}" olarak değiştirildi. Bu değişiklik geri alınabilir.` });
      }
      setPending(null);
    } catch (cause) {
      setNotice({ tone: "error", text: errorToMessage(cause) });
      setPending(null);
      if (pending.kind === "tweak") {
        await load(true);
      }
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="space-y-7">
      <SectionHeading
        eyebrow="Performans"
        title="İnce Ayarlar"
        description="Her ayar ne yaptığını, beklenen faydasını ve olası yan etkisini açıklar. Durumlar Windows'tan anlık okunur; her değişiklik geri alınabilir."
        action={
          <>
            <Badge tone="violet" className="hidden sm:inline-flex">
              {appliedCount} / {tweaks.length} ayar uygulanmış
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
          Ayarlar okunamadı: {error}
        </Notice>
      ) : null}

      {loading && tweaks.length === 0 ? (
        <div className="flex items-center justify-center gap-2 py-16 text-[13px] text-mist-400">
          <LoaderCircle className="size-4 animate-spin" aria-hidden="true" />
          Ayarlar okunuyor…
        </div>
      ) : (
        <>
          {groups.map(([groupKey, group]) => (
            <section key={groupKey}>
              <div className="mb-3 flex items-center gap-2.5">
                <GroupIcon group={groupKey} />
                <h2 className="font-display text-[16px] font-semibold tracking-tight text-mist-50">{group.label}</h2>
                <span className="rounded-md border border-white/[0.06] bg-white/[0.03] px-1.5 py-0.5 text-[11px] text-mist-500">
                  {group.items.length} ayar
                </span>
              </div>

              <div className="space-y-3">
                {group.items.map((tweak, index) => (
                  <Card
                    key={tweak.id}
                    className={cn(
                      "animate-rise p-4 transition-colors duration-300 sm:p-5",
                      tweak.applied ? "border-violet-400/20" : "hover:border-white/[0.11]",
                    )}
                    style={{ animationDelay: `${index * 40}ms` }}
                  >
                    <div className="flex items-start gap-4">
                      <div className="min-w-0 flex-1">
                        <div className="flex flex-wrap items-center gap-2">
                          <h3 className="font-display text-[14.5px] font-semibold tracking-tight text-mist-50">{tweak.title}</h3>
                          {tweak.applied ? <Badge tone="mint">Uygulanmış</Badge> : <Badge tone="neutral">Windows varsayılanı</Badge>}
                          {tweak.requiresAdmin ? (
                            <Badge tone="amber" icon={<ShieldAlert className="size-3" aria-hidden="true" />}>
                              Yönetici gerekir
                            </Badge>
                          ) : null}
                          {!tweak.available ? <Badge tone="rose">Bu sürümde kullanılamaz</Badge> : null}
                        </div>

                        <p className="mt-1.5 text-[13px] leading-relaxed text-mist-300">{tweak.description}</p>

                        <div className="mt-2.5 grid gap-x-6 gap-y-1.5 text-[12.5px] leading-relaxed sm:grid-cols-2">
                          <p className="flex items-start gap-1.5 text-mist-400">
                            <Zap className="mt-0.5 size-3.5 shrink-0 text-mint-400" aria-hidden="true" />
                            <span>
                              <span className="font-medium text-mist-200">Beklenen fayda:</span> {tweak.benefit}
                            </span>
                          </p>
                          <p className="flex items-start gap-1.5 text-mist-400">
                            <TriangleAlert className="mt-0.5 size-3.5 shrink-0 text-amber-400" aria-hidden="true" />
                            <span>
                              <span className="font-medium text-mist-200">Yan etki:</span> {tweak.sideEffect}
                            </span>
                          </p>
                        </div>

                        {!tweak.available && tweak.unavailableReason ? (
                          <p className="mt-2.5 flex items-start gap-1.5 rounded-lg border border-amber-400/20 bg-amber-400/[0.06] px-3 py-2 text-[12px] leading-relaxed text-mist-300">
                            <Info className="mt-0.5 size-3.5 shrink-0 text-amber-400" aria-hidden="true" />
                            {tweak.unavailableReason}
                          </p>
                        ) : null}
                      </div>

                      <div className="flex shrink-0 flex-col items-center gap-1.5 pt-0.5">
                        <Toggle
                          checked={tweak.applied}
                          disabled={!tweak.available}
                          label={tweak.applied ? `${tweak.title} ayarını geri al` : `${tweak.title} ayarını uygula`}
                          onChange={() => setPending({ kind: "tweak", tweak, enable: !tweak.applied })}
                        />
                        <span className={cn("text-[11px] font-medium", tweak.applied ? "text-mint-400" : "text-mist-500")}>
                          {tweak.applied ? "Açık" : "Kapalı"}
                        </span>
                      </div>
                    </div>
                  </Card>
                ))}
              </div>
            </section>
          ))}

          <section>
            <div className="mb-3 flex items-center gap-2.5">
              <span className="grid size-8 place-items-center rounded-lg border border-azure-500/25 bg-azure-500/12 text-azure-400" aria-hidden="true">
                <BatteryCharging className="size-4" strokeWidth={1.9} />
              </span>
              <h2 className="font-display text-[16px] font-semibold tracking-tight text-mist-50">Güç Planı</h2>
              <span className="text-[12px] text-mist-500">Etkin plan değiştirilebilir · geri alınabilir</span>
            </div>

            <div className="grid gap-3 md:grid-cols-3">
              {plans.map((plan) => (
                <button
                  key={plan.guid}
                  type="button"
                  disabled={plan.active || saving}
                  onClick={() => setPending({ kind: "power", plan })}
                  className={cn(
                    "group relative rounded-2xl border p-4 text-left transition-all duration-200 disabled:cursor-default",
                    plan.active
                      ? "border-violet-400/40 bg-gradient-to-br from-violet-500/[0.16] to-azure-500/[0.08] shadow-[0_0_30px_-14px_rgba(139,92,246,0.7)]"
                      : "border-white/[0.07] bg-white/[0.02] hover:border-white/[0.16] hover:bg-white/[0.04]",
                  )}
                >
                  <div className="flex items-center justify-between gap-2">
                    <span
                      className={cn(
                        "grid size-9 place-items-center rounded-xl border",
                        plan.active ? "border-violet-400/30 bg-violet-500/20 text-violet-200" : "border-white/[0.08] bg-white/[0.03] text-mist-400 group-hover:text-mist-200",
                      )}
                      aria-hidden="true"
                    >
                      <Zap className="size-4" strokeWidth={1.9} />
                    </span>
                    {plan.active ? <Badge tone="violet">Etkin</Badge> : <span className="text-[11.5px] text-mist-500">Seçmek için tıklayın</span>}
                  </div>
                  <p className="mt-3 font-display text-[14.5px] font-semibold text-mist-50">{plan.name}</p>
                  <p className="mt-0.5 truncate font-mono text-[11px] text-mist-500" title={plan.guid}>
                    {plan.guid}
                  </p>
                </button>
              ))}
            </div>
            {plans.length === 0 && !loading ? (
              <p className="rounded-xl border border-dashed border-white/[0.08] px-4 py-6 text-center text-[13px] text-mist-400">
                Bu sistemde güç planı bulunamadı.
              </p>
            ) : null}
          </section>
        </>
      )}

      <ConfirmDialog
        open={pending !== null}
        title={
          pending === null
            ? ""
            : pending.kind === "tweak"
              ? pending.enable
                ? "Ayar uygulansın mı?"
                : "Ayar geri alınsın mı?"
              : "Güç planı değiştirilsin mi?"
        }
        confirmLabel={pending === null ? "Onayla" : pending.kind === "tweak" ? (pending.enable ? "Uygula" : "Geri Al") : "Planı Değiştir"}
        loading={saving}
        onCancel={() => setPending(null)}
        onConfirm={() => void confirm()}
        description={
          pending === null ? null : pending.kind === "tweak" ? (
            <>
              <p>
                <span className="font-medium text-mist-100">{pending.tweak.title}</span>{" "}
                {pending.enable ? "uygulanacak." : "Windows varsayılanına döndürülecek."}
              </p>
              <p className="text-mist-400">{pending.tweak.description}</p>
              <p className="text-mist-400">
                <span className="font-medium text-mist-200">Yan etki:</span> {pending.tweak.sideEffect}
              </p>
              <p className="text-mist-400">
                {pending.enable
                  ? "Değişiklik kayıt defterine yazılır, geri alma için saklanır ve Geri Yükleme sayfasından tek tıkla geri alınabilir."
                  : "Kayıt defteri değerleri Windows varsayılanına döndürülür; bu işlem de geri alınabilir."}
              </p>
              {pending.tweak.requiresAdmin ? (
                <p className="flex items-start gap-1.5 text-amber-300/90">
                  <ShieldAlert className="mt-0.5 size-3.5 shrink-0" aria-hidden="true" />
                  Bu ayar için WinPilot'un yönetici olarak çalışması gerekir.
                </p>
              ) : null}
            </>
          ) : (
            <>
              <p>
                Etkin güç planı{" "}
                <span className="font-medium text-mist-100">
                  {plans.find((plan) => plan.active)?.name ?? "bilinmiyor"} → {pending.plan.name}
                </span>{" "}
                olarak değiştirilecek.
              </p>
              <p className="text-mist-400">
                {pending.plan.name.toLocaleLowerCase("tr-TR").includes("yüksek")
                  ? "Yüksek performans planı işlemciyi daha çabuk yüksek frekansa çıkarır; dizüstü bilgisayarlarda pil tüketimi ve ısı artabilir."
                  : pending.plan.name.toLocaleLowerCase("tr-TR").includes("dengeli")
                    ? "Dengeli plan performans ile enerji tüketimi arasında denge kurar."
                    : "Seçilen plan güç yönetimi davranışını değiştirir."}
              </p>
              <p className="text-mist-400">Bu değişiklik geri alınabilir ve Geri Yükleme sayfasında görünür.</p>
            </>
          )
        }
      />

      <div className="flex items-start gap-2 text-[12px] leading-relaxed text-mist-500">
        <SlidersHorizontal className="mt-0.5 size-3.5 shrink-0" aria-hidden="true" />
        Kayıt defteri ayarları bir sonraki oturum açılışında veya ilgili bileşen yenilendiğinde tam olarak etkili olabilir. WinPilot güvenlik,
        güncelleme veya sistem dosyalarıyla ilgili hiçbir ayarı kapatmaz.
      </div>
    </div>
  );
}

function GroupIcon({ group }: { group: string }) {
  const config: Record<string, { icon: typeof Sparkles; className: string }> = {
    privacy: { icon: ShieldCheck, className: "border-violet-500/25 bg-violet-500/12 text-violet-300" },
    performance: { icon: Gauge, className: "border-mint-400/25 bg-mint-400/10 text-mint-400" },
    appearance: { icon: Palette, className: "border-azure-500/25 bg-azure-500/12 text-azure-400" },
    gaming: { icon: Gamepad2, className: "border-amber-400/25 bg-amber-400/10 text-amber-400" },
  };
  const selected = config[group] ?? { icon: Sparkles, className: "border-violet-500/25 bg-violet-500/12 text-violet-300" };
  const Icon = selected.icon;
  return (
    <span className={cn("grid size-8 place-items-center rounded-lg border", selected.className)} aria-hidden="true">
      <Icon className="size-4" strokeWidth={1.9} />
    </span>
  );
}
