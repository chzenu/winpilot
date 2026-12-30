import type { ReactNode } from "react";

import { cn } from "@/lib/cn";

export type BadgeTone = "neutral" | "violet" | "azure" | "mint" | "amber" | "rose";

const TONE_CLASSES: Record<BadgeTone, string> = {
  neutral: "border-white/10 bg-white/[0.045] text-mist-300",
  violet: "border-violet-500/25 bg-violet-500/12 text-violet-300",
  azure: "border-azure-500/25 bg-azure-500/12 text-azure-400",
  mint: "border-mint-400/25 bg-mint-400/10 text-mint-400",
  amber: "border-amber-400/25 bg-amber-400/10 text-amber-400",
  rose: "border-rose-400/25 bg-rose-400/10 text-rose-400",
};

interface BadgeProps {
  tone?: BadgeTone;
  icon?: ReactNode;
  className?: string;
  children: ReactNode;
}

export function Badge({ tone = "neutral", icon, className, children }: BadgeProps) {
  return (
    <span
      className={cn(
        "inline-flex items-center gap-1.5 whitespace-nowrap rounded-lg border px-2 py-0.5 text-[11px] font-medium tracking-wide",
        TONE_CLASSES[tone],
        className,
      )}
    >
      {icon}
      {children}
    </span>
  );
}
