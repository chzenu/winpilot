import { useId } from "react";

import { cn } from "@/lib/cn";

/**
 * WinPilot amblemi: koyu zemin üzerinde mor-mavi geçişli "W" ve pilot noktası.
 * Uygulama ikonuyla (`src-tauri/icons/app-icon.svg`) aynı çizimi kullanır.
 */
export function BrandMark({ className }: { className?: string }) {
  const id = useId();
  const bgId = `wp-bg-${id}`;
  const accentId = `wp-accent-${id}`;

  return (
    <svg viewBox="0 0 1024 1024" className={cn("shrink-0", className)} aria-hidden="true">
      <defs>
        <linearGradient id={bgId} x1="0" y1="0" x2="1" y2="1">
          <stop offset="0" stopColor="#161c3d" />
          <stop offset="1" stopColor="#080b18" />
        </linearGradient>
        <linearGradient id={accentId} x1="0" y1="0" x2="1" y2="1">
          <stop offset="0" stopColor="#a78bfa" />
          <stop offset="0.5" stopColor="#8b5cf6" />
          <stop offset="1" stopColor="#3b82f6" />
        </linearGradient>
      </defs>
      <rect x="32" y="32" width="960" height="960" rx="224" fill={`url(#${bgId})`} />
      <rect
        x="44"
        y="44"
        width="936"
        height="936"
        rx="212"
        fill="none"
        stroke="#ffffff"
        strokeOpacity="0.09"
        strokeWidth="10"
      />
      <path
        d="M292 356 L416 712 L512 472 L608 712 L732 356"
        fill="none"
        stroke={`url(#${accentId})`}
        strokeWidth="92"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      <circle cx="512" cy="242" r="42" fill="#a78bfa" />
    </svg>
  );
}
