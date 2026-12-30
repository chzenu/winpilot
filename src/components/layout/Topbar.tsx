import { ChevronRight, Monitor, RefreshCw, ShieldAlert, ShieldCheck } from "lucide-react";

import { Badge } from "@/components/ui/Badge";
import { IconButton } from "@/components/ui/Button";
import type { SystemInfo } from "@/lib/types";
import type { NavItem } from "@/navigation";

interface TopbarProps {
  item: NavItem;
  systemInfo: SystemInfo | null;
  refreshing: boolean;
  onRefresh: () => void;
}

export function Topbar({ item, systemInfo, refreshing, onRefresh }: TopbarProps) {
  const Icon = item.icon;

  return (
    <header className="relative z-10 flex h-[58px] shrink-0 items-center justify-between gap-4 border-b border-white/[0.055] bg-ink-950/45 px-6 backdrop-blur-2xl lg:px-9">
      <nav className="flex min-w-0 items-center gap-2 text-[12.5px]" aria-label="Sayfa konumu">
        <span className="font-display text-[13px] font-semibold tracking-tight text-mist-300">
          Win<span className="text-violet-300">Pilot</span>
        </span>
        <ChevronRight className="size-3.5 shrink-0 text-mist-500" aria-hidden="true" />
        <span className="inline-flex min-w-0 items-center gap-1.5 font-medium text-mist-100">
          <Icon className="size-3.5 shrink-0 text-violet-300" aria-hidden="true" />
          <span className="truncate">{item.label}</span>
        </span>
      </nav>

      <div className="flex shrink-0 items-center gap-2">
        {systemInfo ? (
          <Badge tone="neutral" icon={<Monitor className="size-3.5" aria-hidden="true" />} className="hidden md:inline-flex">
            <span className="max-w-[190px] truncate" title={`${systemInfo.osName} (${systemInfo.osVersion})`}>
              {systemInfo.osName}
            </span>
          </Badge>
        ) : null}

        {systemInfo ? (
          systemInfo.isElevated ? (
            <Badge tone="mint" icon={<ShieldCheck className="size-3.5" aria-hidden="true" />}>
              Yönetici
            </Badge>
          ) : (
            <Badge tone="amber" icon={<ShieldAlert className="size-3.5" aria-hidden="true" />}>
              Standart yetki
            </Badge>
          )
        ) : (
          <Badge tone="neutral" icon={<span className="size-1.5 animate-pulse-soft rounded-full bg-mist-400" aria-hidden="true" />}>
            Denetleniyor
          </Badge>
        )}

        <IconButton
          label="Sistem bilgilerini yenile"
          onClick={onRefresh}
          loading={refreshing}
          className="ml-1 size-8 border-white/[0.09] bg-white/[0.045]"
        >
          <RefreshCw className="size-3.5" strokeWidth={1.9} aria-hidden="true" />
        </IconButton>
      </div>
    </header>
  );
}
