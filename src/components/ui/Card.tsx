import type { HTMLAttributes } from "react";

import { cn } from "@/lib/cn";

/** Yarı saydam, ince çerçeveli standart kart yüzeyi. */
export function Card({ className, ...rest }: HTMLAttributes<HTMLDivElement>) {
  return <div className={cn("glass-card rounded-2xl", className)} {...rest} />;
}

/** Sol kenarında vurgu çizgisi bulunan bilgi paneli. */
export function AccentCard({ className, ...rest }: HTMLAttributes<HTMLDivElement>) {
  return (
    <div
      className={cn(
        "glass-card relative overflow-hidden rounded-2xl before:pointer-events-none before:absolute before:inset-y-4 before:left-0 before:w-[2px] before:rounded-full before:bg-gradient-to-b before:from-violet-400 before:via-azure-400 before:to-transparent before:opacity-80",
        className,
      )}
      {...rest}
    />
  );
}
