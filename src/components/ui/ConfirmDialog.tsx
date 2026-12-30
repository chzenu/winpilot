import { useEffect, useId, useRef, type ReactNode } from "react";
import { LoaderCircle, TriangleAlert, X } from "lucide-react";

import { Button } from "@/components/ui/Button";
import { cn } from "@/lib/cn";

interface ConfirmDialogProps {
  open: boolean;
  title: string;
  description: ReactNode;
  confirmLabel?: string;
  cancelLabel?: string;
  tone?: "primary" | "danger";
  loading?: boolean;
  onConfirm: () => void;
  onCancel: () => void;
}

/** İşlem öncesi ne yapılacağını ve olası etkilerini açıklayan onay penceresi. */
export function ConfirmDialog({
  open,
  title,
  description,
  confirmLabel = "Onayla",
  cancelLabel = "Vazgeç",
  tone = "primary",
  loading = false,
  onConfirm,
  onCancel,
}: ConfirmDialogProps) {
  const titleId = useId();
  const descId = useId();
  const confirmRef = useRef<HTMLButtonElement>(null);
  const previousFocusRef = useRef<HTMLElement | null>(null);

  useEffect(() => {
    if (!open) return;
    previousFocusRef.current = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    const focusTimer = window.setTimeout(() => confirmRef.current?.focus(), 30);

    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape" && !loading) {
        event.preventDefault();
        onCancel();
      }
      if (event.key === "Tab") {
        const dialog = confirmRef.current?.closest("[role='dialog']");
        if (!dialog) return;
        const focusable = dialog.querySelectorAll<HTMLElement>(
          "button:not([disabled]), [href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex='-1'])",
        );
        if (focusable.length === 0) return;
        const first = focusable[0];
        const last = focusable[focusable.length - 1];
        if (event.shiftKey && document.activeElement === first) {
          event.preventDefault();
          last?.focus();
        } else if (!event.shiftKey && document.activeElement === last) {
          event.preventDefault();
          first?.focus();
        }
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => {
      window.clearTimeout(focusTimer);
      window.removeEventListener("keydown", onKeyDown);
      previousFocusRef.current?.focus?.();
    };
  }, [open, loading, onCancel]);

  if (!open) return null;

  return (
    <div
      className="fixed inset-0 z-50 flex animate-fade items-center justify-center bg-ink-950/80 p-4 backdrop-blur-md"
      role="dialog"
      aria-modal="true"
      aria-labelledby={titleId}
      aria-describedby={descId}
      onMouseDown={(event) => {
        if (event.target === event.currentTarget && !loading) {
          onCancel();
        }
      }}
    >
      <div
        className="glass-card relative w-full max-w-md animate-rise rounded-2xl border-white/[0.1] p-5 shadow-float"
        onMouseDown={(event) => event.stopPropagation()}
      >
        <div className="pointer-events-none absolute inset-x-8 top-0 h-px bg-gradient-to-r from-transparent via-violet-300/60 to-transparent" aria-hidden="true" />
        <button
          type="button"
          aria-label="Pencereyi kapat"
          onClick={onCancel}
          disabled={loading}
          className="absolute right-3.5 top-3.5 grid size-8 place-items-center rounded-lg text-mist-400 transition-colors hover:bg-white/[0.06] hover:text-white disabled:opacity-40"
        >
          <X className="size-4" aria-hidden="true" />
        </button>

        <div className="flex items-start gap-3.5 pr-8">
          <span
            className={cn(
              "grid size-10 shrink-0 place-items-center rounded-xl border",
              tone === "danger"
                ? "border-rose-400/25 bg-rose-400/10 text-rose-400"
                : "border-violet-400/25 bg-violet-500/12 text-violet-300",
            )}
            aria-hidden="true"
          >
            <TriangleAlert className="size-5" strokeWidth={1.9} />
          </span>
          <div className="min-w-0">
            <h3 id={titleId} className="font-display text-[15.5px] font-semibold tracking-tight text-mist-50">
              {title}
            </h3>
            <div id={descId} className="mt-1.5 space-y-2 text-[13px] leading-relaxed text-mist-300">
              {description}
            </div>
          </div>
        </div>

        <div className="mt-5 flex justify-end gap-2">
          <Button variant="ghost" size="sm" onClick={onCancel} disabled={loading}>
            {cancelLabel}
          </Button>
          <Button
            ref={confirmRef}
            variant={tone === "danger" ? "danger" : "primary"}
            size="sm"
            onClick={onConfirm}
            loading={loading}
          >
            {loading ? <LoaderCircle className="size-4 animate-spin" aria-hidden="true" /> : null}
            {confirmLabel}
          </Button>
        </div>
      </div>
    </div>
  );
}
