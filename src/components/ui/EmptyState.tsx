import type { ReactNode } from "react";
import type { LucideIcon } from "lucide-react";

import { cn } from "@/lib/cn";

interface EmptyStateProps {
  icon: LucideIcon;
  title: string;
  description?: ReactNode;
  action?: ReactNode;
  className?: string;
}

/** Liste boşken veya sonuç yokken gösterilen açıklayıcı durum kutusu. */
export function EmptyState({ icon: Icon, title, description, action, className }: EmptyStateProps) {
  return (
    <div className={cn("flex flex-col items-center justify-center rounded-2xl border border-dashed border-white/[0.09] bg-white/[0.015] px-6 py-10 text-center", className)}>
      <span className="grid size-12 place-items-center rounded-2xl border border-white/[0.08] bg-white/[0.035] text-mist-400" aria-hidden="true">
        <Icon className="size-5" strokeWidth={1.8} />
      </span>
      <p className="mt-3.5 font-display text-[14.5px] font-semibold text-mist-100">{title}</p>
      {description ? <p className="mt-1 max-w-md text-[13px] leading-relaxed text-mist-400">{description}</p> : null}
      {action ? <div className="mt-4">{action}</div> : null}
    </div>
  );
}
