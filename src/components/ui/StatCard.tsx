import type { LucideIcon } from "lucide-react";

import { cn } from "@/lib/cn";

export type StatTone = "violet" | "azure" | "mint" | "amber" | "neutral";

const ICON_TONE_CLASSES: Record<StatTone, string> = {
  violet: "border-violet-500/25 bg-violet-500/12 text-violet-300",
  azure: "border-azure-500/25 bg-azure-500/12 text-azure-400",
  mint: "border-mint-400/25 bg-mint-400/10 text-mint-400",
  amber: "border-amber-400/25 bg-amber-400/10 text-amber-400",
  neutral: "border-white/10 bg-white/[0.05] text-mist-200",
};

const GLOW_TONE_CLASSES: Record<StatTone, string> = {
  violet: "bg-violet-500/12",
  azure: "bg-azure-500/12",
  mint: "bg-mint-400/10",
  amber: "bg-amber-400/10",
  neutral: "bg-white/[0.06]",
};

interface StatCardProps {
  icon: LucideIcon;
  label: string;
  value: string;
  hint?: string;
  tone?: StatTone;
  /** Kartın giriş animasyonu için gecikme (ms). */
  delayMs?: number;
  className?: string;
}

/** Ana panelde gerçek sistem verilerini gösteren özet kartı. */
export function StatCard({ icon: Icon, label, value, hint, tone = "neutral", delayMs = 0, className }: StatCardProps) {
  return (
    <div
      className={cn(
        "glass-card glass-card-hover group relative animate-rise overflow-hidden rounded-2xl p-5",
        className,
      )}
      style={{ animationDelay: `${delayMs}ms` }}
    >
      <div
        className={cn(
          "pointer-events-none absolute -right-12 -top-14 size-36 rounded-full opacity-70 blur-3xl transition-opacity duration-500 group-hover:opacity-100",
          GLOW_TONE_CLASSES[tone],
        )}
        aria-hidden="true"
      />
      <div className="relative flex items-start justify-between gap-3">
        <span className="eyebrow">{label}</span>
        <span
          className={cn(
            "grid size-9 shrink-0 place-items-center rounded-xl border transition-transform duration-300 group-hover:scale-105",
            ICON_TONE_CLASSES[tone],
          )}
          aria-hidden="true"
        >
          <Icon className="size-[18px]" strokeWidth={1.9} />
        </span>
      </div>
      <p className="relative mt-3.5 text-pretty font-display text-[19px] font-semibold leading-snug tracking-tight text-mist-50">
        {value}
      </p>
      {hint ? <p className="relative mt-1.5 text-[12.5px] leading-relaxed text-mist-400">{hint}</p> : null}
    </div>
  );
}
