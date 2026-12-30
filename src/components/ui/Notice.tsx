import type { ReactNode } from "react";
import { CircleCheck, CircleX, Info, TriangleAlert, X } from "lucide-react";

import { cn } from "@/lib/cn";

export type NoticeTone = "success" | "error" | "info" | "warning";

const TONE_CLASSES: Record<NoticeTone, string> = {
  success: "border-mint-400/20 bg-mint-400/[0.065] text-mist-100",
  error: "border-rose-400/25 bg-rose-400/[0.075] text-mist-100",
  info: "border-azure-500/25 bg-azure-500/[0.075] text-mist-100",
  warning: "border-amber-400/25 bg-amber-400/[0.065] text-mist-100",
};

const ICON_CLASSES: Record<NoticeTone, string> = {
  success: "text-mint-400",
  error: "text-rose-400",
  info: "text-azure-400",
  warning: "text-amber-400",
};

const ICONS: Record<NoticeTone, typeof Info> = {
  success: CircleCheck,
  error: CircleX,
  info: Info,
  warning: TriangleAlert,
};

interface NoticeProps {
  tone?: NoticeTone;
  children: ReactNode;
  onClose?: () => void;
  className?: string;
}

/** Sayfa içi bilgi / başarı / hata bildirimi. */
export function Notice({ tone = "info", children, onClose, className }: NoticeProps) {
  const Icon = ICONS[tone];
  return (
    <div
      role={tone === "error" ? "alert" : "status"}
      className={cn(
        "flex animate-fade items-start gap-2.5 rounded-xl border px-4 py-3 text-[13px] leading-relaxed shadow-[inset_0_1px_0_rgba(255,255,255,0.04)]",
        TONE_CLASSES[tone],
        className,
      )}
    >
      <Icon className={cn("mt-0.5 size-4 shrink-0", ICON_CLASSES[tone])} aria-hidden="true" />
      <div className="min-w-0 flex-1 break-words">{children}</div>
      {onClose ? (
        <button
          type="button"
          aria-label="Bildirimi kapat"
          onClick={onClose}
          className="-mr-1 -mt-0.5 grid size-6 shrink-0 place-items-center rounded-md text-mist-400 transition-colors hover:bg-white/[0.07] hover:text-white"
        >
          <X className="size-3.5" aria-hidden="true" />
        </button>
      ) : null}
    </div>
  );
}
