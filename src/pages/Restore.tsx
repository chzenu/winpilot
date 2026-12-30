import { useCallback, useEffect, useRef, useState } from "react";
import {
  Archive,
  CheckCircle2,
  Clock,
  History,
  LoaderCircle,
  Plus,
  RefreshCw,
  RotateCcw,
  ShieldCheck,
  Trash2,
  TriangleAlert,
  Undo2,
  XCircle,
} from "lucide-react";

import { Badge, type BadgeTone } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { Card } from "@/components/ui/Card";
import { ConfirmDialog } from "@/components/ui/ConfirmDialog";
import { EmptyState } from "@/components/ui/EmptyState";
import { Notice } from "@/components/ui/Notice";
import { SectionHeading } from "@/components/ui/SectionHeading";
import {
  createBackup,
  deleteBackup,
  getHistory,
  listBackups,
  listChanges,
  restoreBackup,
  undoAllChanges,
  undoChange,
} from "@/lib/api";
import { errorToMessage, formatBytes, formatDateTime, formatNumber } from "@/lib/format";
import type { BackupInfo, ChangeRecord, HistoryEntry } from "@/lib/types";

type Tab = "changes" | "backups" | "history";

type PendingAction =
  | { kind: "undo"; change: ChangeRecord }
  | { kind: "undoAll" }
  | { kind: "restore"; backup: BackupInfo }
  | { kind: "delete"; backup: BackupInfo };

const CATEGORY_LABELS: Record<string, string> = {
  optimize: "Optimizasyon",
  startup: "Başlangıç",
  service: "Servis",
  tweak: "İnce Ayar",
  gaming: "Oyun Modu",
  restore: "Geri Yükleme",
  background: "Arka Plan",
};

const CATEGORY_TONES: Record<string, BadgeTone> = {
  optimize: "violet",
  startup: "azure",
  service: "amber",
  tweak: "violet",
  gaming: "mint",
  restore: "neutral",
  background: "neutral",
};

const KIND_LABELS: Record<string, string> = {
  registry_value: "Kayıt Defteri",
  power_plan: "Güç Planı",
  service_start_type: "Servis Başlangıç Türü",
};

function categoryLabel(category: string): string {
  return CATEGORY_LABELS[category] ?? category;
}

function kindLabel(kind: string): string {
  return KIND_LABELS[kind] ?? kind;
}

export function RestorePage() {
  const [tab, setTab] = useState<Tab>("changes");
  const [changes, setChanges] = useState<ChangeRecord[]>([]);
  const [backups, setBackups] = useState<BackupInfo[]>([]);
  const [history, setHistory] = useState<HistoryEntry[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<{ tone: "success" | "error" | "info"; text: string } | null>(null);
  const [pending, setPending] = useState<PendingAction | null>(null);
  const [saving, setSaving] = useState(false);
  const [creating, setCreating] = useState(false);
  const aliveRef = useRef(true);

  const load = useCallback(async (quiet = false) => {
    if (!quiet) setLoading(true);
    try {
      const [changeList, backupList, historyList] = await Promise.all([listChanges(true), listBackups(), getHistory(100)]);
      if (!aliveRef.current) return;
      setChanges(changeList);
      setBackups(backupList);
      setHistory(historyList);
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

  const create = async () => {
    setCreating(true);
    try {
      const backup = await createBackup();
      setNotice({
        tone: "success",
        text: `Yedek oluşturuldu: ${backup.name} (${backup.changeCount} değişiklik, ${formatBytes(backup.sizeBytes)}).`,
      });
      await load(true);
    } catch (cause) {
      setNotice({ tone: "error", text: errorToMessage(cause) });
    } finally {
      setCreating(false);
    }
  };

  const confirmAction = async () => {
    if (!pending) return;
    setSaving(true);
    try {
      switch (pending.kind) {
        case "undo": {
          await undoChange(pending.change.id);
          setNotice({ tone: "success", text: `"${pending.change.title}" geri alındı. Önceki değer sisteme geri yazıldı.` });
          break;
        }
        case "undoAll": {
          const result = await undoAllChanges();
          if (result.failed.length === 0) {
            setNotice({ tone: "success", text: `${result.undone} değişikliğin tamamı geri alındı.` });
          } else {
            setNotice({
              tone: "error",
              text: `${result.undone} değişiklik geri alındı, ${result.failed.length} değişiklik geri alınamadı: ${result.failed.join(" | ")}`,
            });
          }
          break;
        }
        case "restore": {
          const result = await restoreBackup(pending.backup.name);
          if (result.failed.length === 0) {
            setNotice({
              tone: result.applied > 0 ? "success" : "info",
              text: `${pending.backup.name}: ${result.applied} değişiklik yeniden uygulandı, ${result.unchanged} değişiklik zaten güncelmiş. Her uygulanan değişiklik için taze bir geri alma kaydı oluşturuldu.`,
            });
          } else {
            setNotice({
              tone: "error",
              text: `${pending.backup.name}: ${result.applied} değişiklik uygulandı, ${result.unchanged} zaten güncel, ${result.failed.length} başarısız: ${result.failed.join(" | ")}`,
            });
          }
          break;
        }
        case "delete": {
          await deleteBackup(pending.backup.name);
          setNotice({ tone: "success", text: `${pending.backup.name} silindi. Sistem ayarlarına dokunulmadı.` });
          break;
        }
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

  const tabs: { id: Tab; label: string; count: number; icon: typeof History }[] = [
    { id: "changes", label: "Bekleyen Değişiklikler", count: changes.length, icon: Undo2 },
    { id: "backups", label: "Yedekler", count: backups.length, icon: Archive },
    { id: "history", label: "Geçmiş", count: history.length, icon: Clock },
  ];

  return (
    <div className="space-y-6">
      <SectionHeading
        eyebrow="Sistem"
        title="Geri Yükleme ve Yedekleme"
        description="WinPilot'un yaptığı her geri alınabilir değişiklik önceki değeriyle birlikte yerel veritabanına kaydedilir. Buradan tek tek veya toplu geri alabilir, JSON yedeği oluşturup yeniden uygulayabilirsiniz."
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
          Kayıtlar okunamadı: {error}
        </Notice>
      ) : null}

      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="segmented flex-wrap" role="tablist" aria-label="Geri yükleme bölümleri">
          {tabs.map((item) => {
            const Icon = item.icon;
            const isActive = tab === item.id;
            return (
              <button
                key={item.id}
                type="button"
                role="tab"
                aria-selected={isActive}
                onClick={() => setTab(item.id)}
                className="segmented-item"
              >
                <Icon className="size-3.5" aria-hidden="true" />
                {item.label}
                <span
                  className={`rounded-md px-1.5 py-px text-[10.5px] tabular-nums ${
                    isActive ? "bg-violet-400/20 text-violet-200" : "bg-white/[0.06] text-mist-500"
                  }`}
                >
                  {item.count}
                </span>
              </button>
            );
          })}
        </div>

        {tab === "changes" && changes.length > 0 ? (
          <Button
            variant="secondary"
            size="sm"
            onClick={() => setPending({ kind: "undoAll" })}
            icon={<RotateCcw className="size-3.5" aria-hidden="true" />}
          >
            Tümünü Geri Al ({changes.length})
          </Button>
        ) : null}

        {tab === "backups" ? (
          <Button
            variant="primary"
            size="sm"
            onClick={() => void create()}
            loading={creating}
            disabled={changes.length === 0}
            title={changes.length === 0 ? "Yedeklenecek bekleyen değişiklik yok" : "Bekleyen değişikliklerden yeni bir JSON yedeği oluştur"}
            icon={<Plus className="size-3.5" aria-hidden="true" />}
          >
            Yedek Oluştur
          </Button>
        ) : null}
      </div>

      {loading && changes.length === 0 && backups.length === 0 && history.length === 0 ? (
        <div className="flex items-center justify-center gap-2 py-16 text-[13px] text-mist-400">
          <LoaderCircle className="size-4 animate-spin" aria-hidden="true" />
          Kayıtlar okunuyor…
        </div>
      ) : tab === "changes" ? (
        changes.length === 0 ? (
          <EmptyState
            icon={ShieldCheck}
            title="Geri alınacak bekleyen değişiklik yok"
            description="Bir ince ayar, başlangıç öğesi, servis başlangıç türü veya güç planı değiştirdiğinizde önceki değer burada görünür ve tek tıkla geri alınabilir."
          />
        ) : (
          <div className="space-y-3">
            {changes.map((change, index) => (
              <Card
                key={change.id}
                className="animate-rise p-4 transition-colors hover:border-white/[0.12] sm:p-5"
                style={{ animationDelay: `${index * 35}ms` }}
              >
                <div className="flex flex-wrap items-start justify-between gap-3">
                  <div className="min-w-0 flex-1">
                    <div className="flex flex-wrap items-center gap-2">
                      <h3 className="font-display text-[14px] font-semibold tracking-tight text-mist-50">{change.title}</h3>
                      <Badge tone="azure">{kindLabel(change.kind)}</Badge>
                    </div>
                    <p className="mt-1.5 text-[12.5px] leading-relaxed text-mist-400">{change.description}</p>
                    <div className="mt-2 flex flex-wrap items-center gap-x-4 gap-y-1 text-[11.5px] text-mist-500">
                      <span className="inline-flex items-center gap-1.5">
                        <Clock className="size-3.5" aria-hidden="true" />
                        {formatDateTime(change.createdAt)}
                      </span>
                      <span>
                        Önceki değer: <span className="font-medium text-mist-300">{change.previousValue}</span>
                      </span>
                    </div>
                  </div>
                  <Button
                    size="sm"
                    variant="secondary"
                    disabled={saving}
                    onClick={() => setPending({ kind: "undo", change })}
                    icon={<Undo2 className="size-3.5" aria-hidden="true" />}
                  >
                    Geri Al
                  </Button>
                </div>
              </Card>
            ))}
          </div>
        )
      ) : tab === "backups" ? (
        <div className="space-y-4">
          <p className="rounded-xl border border-white/[0.06] bg-white/[0.02] px-4 py-3 text-[12.5px] leading-relaxed text-mist-400">
            Yedekler bilgisayarınızda <span className="font-mono text-mist-300">%APPDATA%\WinPilot\backups</span> klasöründe JSON dosyası
            olarak saklanır. Yedek oluşturmak bekleyen değişikliklerin anlık bir kopyasını alır. Geri yükleme, yedekteki ayarları güncel
            sistem durumuna göre yeniden uygular ve her biri için taze bir geri alma kaydı oluşturur.
          </p>

          {backups.length === 0 ? (
            <EmptyState
              icon={Archive}
              title="Henüz yedek yok"
              description={
                changes.length === 0
                  ? "Önce bir ayar uygulayın; ardından bekleyen değişikliklerden yedek oluşturabilirsiniz."
                  : "'Yedek Oluştur' düğmesiyle bekleyen değişikliklerinizin ilk yedeğini alın."
              }
            />
          ) : (
            <div className="space-y-3">
              {backups.map((backup) => (
                <Card key={backup.name} className="flex flex-wrap items-center justify-between gap-3 p-4 sm:p-5">
                  <div className="min-w-0 flex-1">
                    <div className="flex flex-wrap items-center gap-2">
                      <p className="truncate font-mono text-[12.5px] font-medium text-mist-100">{backup.name}</p>
                      <Badge tone="violet">{backup.changeCount} değişiklik</Badge>
                      <Badge tone="neutral">{formatBytes(backup.sizeBytes)}</Badge>
                    </div>
                    <p className="mt-1.5 text-[12px] text-mist-400">Oluşturulma: {formatDateTime(backup.createdAt)}</p>
                  </div>
                  <div className="flex items-center gap-2">
                    <Button
                      size="sm"
                      variant="secondary"
                      disabled={saving}
                      onClick={() => setPending({ kind: "restore", backup })}
                      icon={<RotateCcw className="size-3.5" aria-hidden="true" />}
                    >
                      Geri Yükle
                    </Button>
                    <Button
                      size="sm"
                      variant="ghost"
                      disabled={saving}
                      onClick={() => setPending({ kind: "delete", backup })}
                      icon={<Trash2 className="size-3.5" aria-hidden="true" />}
                      className="text-rose-300 hover:bg-rose-400/10 hover:text-rose-200"
                    >
                      Sil
                    </Button>
                  </div>
                </Card>
              ))}
            </div>
          )}
        </div>
      ) : history.length === 0 ? (
        <EmptyState
          icon={History}
          title="Henüz geçmiş kaydı yok"
          description="WinPilot ile yaptığınız her işlem (uygulanan ayarlar, sonlandırılan süreçler, geri almalar ve hatalar) burada zaman sırasıyla listelenir."
        />
      ) : (
        <Card className="overflow-hidden">
          <ul className="divide-y divide-white/[0.05]">
            {history.map((entry) => (
              <li key={entry.id} className="flex items-start gap-3.5 px-4 py-3.5 transition-colors hover:bg-white/[0.02] sm:px-5">
                <span
                  className={`mt-0.5 grid size-8 shrink-0 place-items-center rounded-lg border ${
                    entry.success
                      ? "border-mint-400/20 bg-mint-400/[0.08] text-mint-400"
                      : "border-rose-400/25 bg-rose-400/[0.08] text-rose-400"
                  }`}
                  aria-hidden="true"
                >
                  {entry.success ? <CheckCircle2 className="size-4" /> : <XCircle className="size-4" />}
                </span>
                <div className="min-w-0 flex-1">
                  <div className="flex flex-wrap items-center gap-2">
                    <p className="font-medium text-mist-100">{entry.title}</p>
                    <Badge tone={CATEGORY_TONES[entry.category] ?? "neutral"}>{categoryLabel(entry.category)}</Badge>
                    {entry.undoable && entry.success ? <Badge tone="neutral">Geri alınabilir</Badge> : null}
                  </div>
                  <p className="mt-1 break-words text-[12.5px] leading-relaxed text-mist-400">{entry.detail}</p>
                </div>
                <time className="hidden shrink-0 pt-0.5 text-[11.5px] tabular-nums text-mist-500 sm:block">{formatDateTime(entry.createdAt)}</time>
              </li>
            ))}
          </ul>
        </Card>
      )}

      {tab === "history" && history.length > 0 ? (
        <p className="text-[12px] text-mist-500">Son {formatNumber(history.length)} kayıt gösteriliyor. Veriler yerel SQLite veritabanında saklanır.</p>
      ) : null}

      <ConfirmDialog
        open={pending !== null}
        tone={pending?.kind === "delete" || pending?.kind === "undoAll" ? "danger" : "primary"}
        title={
          pending === null
            ? ""
            : pending.kind === "undo"
              ? "Değişiklik geri alınsın mı?"
              : pending.kind === "undoAll"
                ? "Tüm bekleyen değişiklikler geri alınsın mı?"
                : pending.kind === "restore"
                  ? "Yedekten geri yüklensin mi?"
                  : "Yedek dosyası silinsin mi?"
        }
        confirmLabel={
          pending === null
            ? "Onayla"
            : pending.kind === "undo"
              ? "Geri Al"
              : pending.kind === "undoAll"
                ? "Tümünü Geri Al"
                : pending.kind === "restore"
                  ? "Geri Yükle"
                  : "Sil"
        }
        loading={saving}
        onCancel={() => setPending(null)}
        onConfirm={() => void confirmAction()}
        description={
          pending === null ? null : pending.kind === "undo" ? (
            <>
              <p>
                <span className="font-medium text-mist-100">{pending.change.title}</span> için önceki değer sisteme geri yazılacak.
              </p>
              <p className="text-mist-400">
                Önceki değer: <span className="font-medium text-mist-200">{pending.change.previousValue}</span>. Değer daha önce yoksa kayıt
                defterinden kaldırılır.
              </p>
            </>
          ) : pending.kind === "undoAll" ? (
            <>
              <p>{changes.length} bekleyen değişikliğin tamamı en yeniden eskiye doğru geri alınacak.</p>
              <p className="text-mist-400">
                Bazı değişiklikler geri alınamazsa (örn. yönetici izni gerekirse) diğerleri yine de geri alınır ve sonuç raporlanır.
              </p>
            </>
          ) : pending.kind === "restore" ? (
            <>
              <p>
                <span className="font-mono text-mist-100">{pending.backup.name}</span> yedeğindeki {pending.backup.changeCount} değişiklik
                güncel sistem durumuna göre yeniden uygulanacak.
              </p>
              <p className="text-mist-400">
                Yedekteki bazı ayarlar sistemde zaten aynıysa atlanır. Uygulanan her değişiklik için yeni bir geri alma kaydı oluşturulur;
                böylece bu işlemi de sonradan geri alabilirsiniz. Yönetici izni gerektiren ayarlar yükseltilmiş yetki yoksa uygulanamaz.
              </p>
            </>
          ) : (
            <>
              <p>
                <span className="font-mono text-mist-100">{pending.backup.name}</span> yedek dosyası diskten kalıcı olarak silinecek.
              </p>
              <p className="text-mist-400">Sistem ayarları ve geri alma kayıtları etkilenmez; yalnızca yedek dosyası kaldırılır.</p>
            </>
          )
        }
      />

      <div className="flex items-start gap-2 text-[12px] leading-relaxed text-mist-500">
        <TriangleAlert className="mt-0.5 size-3.5 shrink-0" aria-hidden="true" />
        Geri alma yalnızca WinPilot'un yaptığı değişiklikler için çalışır. Aynı ayarı sonradan başka bir araçla değiştirdiyseniz geri alma o
        değeri WinPilot'un kaydettiği önceki değerle değiştirir; bu nedenle işlem öncesi açıklamayı okumanız önerilir.
      </div>
    </div>
  );
}
