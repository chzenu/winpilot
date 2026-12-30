import { useCallback, useEffect, useRef, useState } from "react";
import {
  BatteryCharging,
  BellOff,
  Check,
  CircleAlert,
  Gamepad2,
  LoaderCircle,
  RefreshCw,
  ShieldAlert,
  Video,
  Zap,
} from "lucide-react";

import { Badge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { Card } from "@/components/ui/Card";
import { ConfirmDialog } from "@/components/ui/ConfirmDialog";
import { Notice } from "@/components/ui/Notice";
import { SectionHeading } from "@/components/ui/SectionHeading";
import { Toggle } from "@/components/ui/Toggle";
import { getGamingStatus, setGamingMode } from "@/lib/api";
import { cn } from "@/lib/cn";
import { errorToMessage } from "@/lib/format";
import type { GamingStatus } from "@/lib/types";

export function GamingPage() {
  const [status, setStatus] = useState<GamingStatus | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<{ tone: "success" | "error"; text: string } | null>(null);
  const [confirming, setConfirming] = useState(false);
  const [saving, setSaving] = useState(false);
  const aliveRef = useRef(true);

  const load = useCallback(async () => {
    setLoading(true);
    try {
      const current = await getGamingStatus();
      if (!aliveRef.current) return;
      setStatus(current);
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

  const apply = async () => {
    if (!status) return;
    const enable = !status.active;
    setSaving(true);
    try {
      const updated = await setGamingMode(enable);
      setStatus(updated);
      setConfirming(false);
      setNotice({
        tone: "success",
        text: enable
          ? status.highPerformanceAvailable
            ? "Oyun Modu etkinleştirildi: Game DVR arka plan kaydı kapatıldı, bildirimler susturuldu ve yüksek performans güç planı seçildi."
            : "Oyun Modu etkinleştirildi: Game DVR arka plan kaydı kapatıldı ve bildirimler susturuldu. Bu sistemde ayrı yüksek performans güç planı tanımlı değil."
          : "Oyun Modu kapatıldı: Game DVR ve bildirim ayarları Windows varsayılanına döndürüldü, güç planı önceki durumuna alındı.",
      });
    } catch (cause) {
      setNotice({ tone: "error", text: errorToMessage(cause) });
      setConfirming(false);
      await load();
    } finally {
      setSaving(false);
    }
  };

  const active = status?.active ?? false;

  return (
    <div className="space-y-6">
      <SectionHeading
        eyebrow="Performans"
        title="Oyun Modu"
        description="Oyun sırasında arka plan yükünü ve kesintileri azaltan üç gerçek sistem ayarını tek anahtarla yönetir. Durum doğrudan kayıt defteri ve güç planından okunur."
        action={
          <Button
            size="sm"
            variant="secondary"
            onClick={() => void load()}
            loading={loading}
            icon={<RefreshCw className="size-3.5" aria-hidden="true" />}
          >
            Yenile
          </Button>
        }
      />

      {notice ? (
        <Notice tone={notice.tone} onClose={() => setNotice(null)}>
          {notice.text}
        </Notice>
      ) : null}

      {error ? (
        <Notice tone="error" onClose={() => setError(null)}>
          Oyun Modu durumu okunamadı: {error}
        </Notice>
      ) : null}

      {status === null ? (
        loading ? (
          <div className="flex items-center justify-center gap-2 py-16 text-[13px] text-mist-400">
            <LoaderCircle className="size-4 animate-spin" aria-hidden="true" />
            Durum okunuyor…
          </div>
        ) : null
      ) : (
        <>
          <section
            className={cn(
              "hero-sheen relative animate-rise overflow-hidden rounded-3xl border p-6 transition-colors duration-500 sm:p-8",
              active
                ? "border-mint-400/25 bg-gradient-to-br from-mint-400/[0.14] via-ink-850 to-azure-600/[0.12]"
                : "border-white/[0.07] bg-gradient-to-br from-violet-600/[0.16] via-ink-850 to-azure-600/[0.08]",
            )}
          >
            <div className="pointer-events-none absolute -right-20 -top-24 hidden md:block" aria-hidden="true">
              <div className="absolute right-8 top-8 size-[300px] rounded-full border border-violet-400/12" />
              <div className="absolute right-24 top-24 size-[190px] rounded-full border border-azure-400/12" />
              <Gamepad2 className="absolute right-[92px] top-[92px] size-[92px] rotate-6 text-violet-300/25" strokeWidth={1.2} />
            </div>

            <div className="relative flex flex-col gap-6 md:flex-row md:items-center md:justify-between">
              <div className="max-w-xl">
                <div className="flex flex-wrap items-center gap-2">
                  <Badge tone={active ? "mint" : "neutral"} icon={<span className={cn("size-1.5 rounded-full", active ? "bg-mint-400" : "bg-mist-500")} aria-hidden="true" />}>
                    {active ? "Oyun Modu etkin" : "Oyun Modu kapalı"}
                  </Badge>
                  <Badge tone={status.highPerformanceActive ? "violet" : "neutral"} icon={<BatteryCharging className="size-3.5" aria-hidden="true" />}>
                    Güç planı: {status.powerPlanName}
                  </Badge>
                </div>

                <h2 className="mt-4 font-display text-[24px] font-semibold leading-tight tracking-tight text-mist-50 sm:text-[28px]">
                  {active ? "Sistem oyun için hazır." : "Oyun öncesi tek anahtar."}
                </h2>
                <p className="mt-2 max-w-lg text-[13.5px] leading-relaxed text-mist-300">
                  {active
                    ? status.highPerformanceAvailable
                      ? "Game DVR arka plan kaydı kapalı, bildirim balonları susturuldu ve yüksek performans güç planı etkin. Oyun bitince kapatarak pil ömrünü ve bildirimleri geri kazanabilirsiniz."
                      : "Game DVR arka plan kaydı kapalı ve bildirim balonları susturuldu. Bu sistemde ayrı yüksek performans güç planı tanımlı olmadığından güç planı değiştirilmedi."
                    : "Oyun Modu'nu açtığınızda Game DVR arka plan kaydı kapatılır, bildirim balonları susturulur ve varsa güç planı yüksek performansa alınır."}
                </p>

                <div className="mt-5 flex items-center gap-3">
                  <Toggle
                    checked={active}
                    loading={saving}
                    label={active ? "Oyun Modunu kapat" : "Oyun Modunu aç"}
                    onChange={() => setConfirming(true)}
                  />
                  <Button
                    variant="primary"
                    onClick={() => setConfirming(true)}
                    loading={saving}
                    icon={<Zap className="size-4" aria-hidden="true" />}
                  >
                    {active ? "Oyun Modunu Kapat" : "Oyun Modunu Etkinleştir"}
                  </Button>
                </div>
              </div>

              <div className="grid shrink-0 grid-cols-3 gap-2 md:w-[300px]">
                <ComponentChip label="Game DVR" ok={status.gameDvrOff} />
                <ComponentChip label="Bildirimler" ok={status.notificationsOff} />
                <ComponentChip
                label="Güç planı"
                ok={status.highPerformanceActive || !status.highPerformanceAvailable}
                note={!status.highPerformanceAvailable ? "Tanımlı değil" : undefined}
              />
              </div>
            </div>
          </section>

          <section>
            <h3 className="mb-3 font-display text-[15px] font-semibold tracking-tight text-mist-100">Oyun Modu bileşenleri</h3>
            <div className="grid gap-3 lg:grid-cols-3">
              <ComponentCard
                icon={Video}
                title="Game DVR arka plan kaydı"
                ok={status.gameDvrOff}
                okText="Kapalı"
                offText="Açık"
                description="Oyun içi arka plan video yakalama kapatılır. Faydası: kayıt yükü, FPS dalgalanmaları ve bellek kullanımı azalır. Yan etkisi: Win+Alt+R oyun klibi kaydı çalışmaz."
              />
              <ComponentCard
                icon={BellOff}
                title="Bildirim balonları"
                ok={status.notificationsOff}
                okText="Susturuldu"
                offText="Açık"
                description="Uygulama bildirimleri (toast) kapatılır. Faydası: oyun ve tam ekran sırasında kesinti ve arka plan uyanmaları azalır. Yan etkisi: Windows bildirimleri sessiz kalır."
              />
              <ComponentCard
                icon={BatteryCharging}
                title="Yüksek performans güç planı"
                ok={status.highPerformanceActive}
                okText="Etkin"
                offText={status.highPerformanceAvailable ? "Etkin değil" : "Tanımlı değil"}
                description={
                  status.highPerformanceAvailable
                    ? "İşlemci ve disk gecikmesini azaltmak için yüksek performans güç planı seçilir. Yan etkisi: dizüstü bilgisayarlarda pil tüketimi ve ısı artabilir."
                    : "Bu sistemde 'Yüksek performans' güç planı tanımlı değil (Modern Standby dizüstülerde Windows tarafından gizlenebilir); diğer iki ayar yine de uygulanır."
                }
              />
            </div>
          </section>

          <Notice tone="info">
            Oyun Modu kapatıldığında Game DVR ve bildirim ayarları Windows varsayılanına döndürülür. Güç planı etkinse kullanıcının önceki
            planına (yoksa Dengeli'ye) döndürülür. Kayıt defteri değişiklikleri geri alma geçmişine eklenir; güç planı geçmişi Geri Yükleme
            sayfasından ayrıca geri alınabilir.
          </Notice>

          <div className="flex items-start gap-2 text-[12px] leading-relaxed text-mist-500">
            <ShieldAlert className="mt-0.5 size-3.5 shrink-0" aria-hidden="true" />
            Oyun Modu yönetici izni gerektirmez. Kayıt defteri değişiklikleri çoğu oyunda anında etkilidir; bazı bileşenler için oturumu kapatıp
            açmanız gerekebilir.
          </div>
        </>
      )}

      <ConfirmDialog
        open={confirming}
        title={active ? "Oyun Modu kapatılsın mı?" : "Oyun Modu etkinleştirilsin mi?"}
        confirmLabel={active ? "Kapat" : "Etkinleştir"}
        loading={saving}
        onCancel={() => setConfirming(false)}
        onConfirm={() => void apply()}
        description={
          active ? (
            <>
              <p>
                Game DVR arka plan kaydı ve bildirim ayarları Windows varsayılanına döndürülecek; güç planı önceki durumuna (yoksa
                Dengeli'ye) alınacak.
              </p>
              <p className="text-mist-400">
                Beklenen fayda: pil ömrü artar ve bildirimler yeniden çalışır. Oyunlarda arka plan kayıt yükü geri gelebilir. Bu işlem geri
                alınabilir.
              </p>
            </>
          ) : (
            <>
              <p>Üç ayar birlikte uygulanacak:</p>
              <ul className="space-y-1.5 text-[12.5px] text-mist-200">
                <li className="flex items-start gap-2">
                  <Check className="mt-0.5 size-3.5 shrink-0 text-mint-400" aria-hidden="true" />
                  Game DVR arka plan yakalama kapatılır (kayıt yükü ve FPS dalgalanmaları azalır; oyun klibi kaydı çalışmaz).
                </li>
                <li className="flex items-start gap-2">
                  <Check className="mt-0.5 size-3.5 shrink-0 text-mint-400" aria-hidden="true" />
                  Bildirim balonları susturulur (oyun sırasında kesinti azalır; Windows bildirimleri sessiz kalır).
                </li>
                <li className="flex items-start gap-2">
                  <Check className="mt-0.5 size-3.5 shrink-0 text-mint-400" aria-hidden="true" />
                  {status?.highPerformanceAvailable
                    ? "Güç planı yüksek performansa alınır (pil tüketimi ve ısı artabilir)."
                    : "Yüksek performans güç planı bu sistemde tanımlı değil; yalnızca diğer iki ayar uygulanır."}
                </li>
              </ul>
              <p className="text-mist-400">Tüm değişiklikler geri alma kaydına eklenir ve Geri Yükleme sayfasından geri alınabilir.</p>
            </>
          )
        }
      />
    </div>
  );
}

function ComponentChip({ label, ok, note }: { label: string; ok: boolean; note?: string }) {
  return (
    <div
      className={cn(
        "rounded-xl border px-2.5 py-3 text-center",
        ok ? "border-mint-400/25 bg-mint-400/[0.08]" : "border-white/[0.08] bg-white/[0.03]",
      )}
    >
      {ok ? (
        <Check className="mx-auto size-4 text-mint-400" aria-hidden="true" />
      ) : (
        <CircleAlert className="mx-auto size-4 text-mist-500" aria-hidden="true" />
      )}
      <p className="mt-1.5 text-[11.5px] font-medium leading-tight text-mist-100">{label}</p>
      <p className={cn("mt-0.5 text-[10.5px]", ok ? "text-mint-400" : "text-mist-500")}>{note ?? (ok ? "Tamam" : "Bekliyor")}</p>
    </div>
  );
}

function ComponentCard({
  icon: Icon,
  title,
  ok,
  okText,
  offText,
  description,
}: {
  icon: typeof Video;
  title: string;
  ok: boolean;
  okText: string;
  offText: string;
  description: string;
}) {
  return (
    <Card className="p-4 sm:p-5">
      <div className="flex items-center justify-between gap-3">
        <div className="flex items-center gap-2.5">
          <span
            className={cn(
              "grid size-9 place-items-center rounded-xl border",
              ok ? "border-mint-400/25 bg-mint-400/10 text-mint-400" : "border-white/[0.08] bg-white/[0.03] text-mist-400",
            )}
            aria-hidden="true"
          >
            <Icon className="size-[18px]" strokeWidth={1.9} />
          </span>
          <p className="font-display text-[14px] font-semibold tracking-tight text-mist-50">{title}</p>
        </div>
        <Badge tone={ok ? "mint" : "neutral"}>{ok ? okText : offText}</Badge>
      </div>
      <p className="mt-3 text-[12.5px] leading-relaxed text-mist-400">{description}</p>
    </Card>
  );
}
