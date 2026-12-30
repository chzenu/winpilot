import { ShieldAlert, ShieldCheck, WifiOff } from "lucide-react";

import { BrandMark } from "@/components/BrandMark";
import { cn } from "@/lib/cn";
import type { SystemInfo } from "@/lib/types";
import { NAV_GROUPS, type PageId } from "@/navigation";

interface SidebarProps {
  active: PageId;
  onNavigate: (page: PageId) => void;
  systemInfo: SystemInfo | null;
}

export function Sidebar({ active, onNavigate, systemInfo }: SidebarProps) {
  const version = systemInfo?.appVersion ?? "0.2.0";
  const isElevated = systemInfo?.isElevated ?? false;

  return (
    <aside className="relative z-20 flex w-[244px] shrink-0 flex-col border-r border-white/[0.055] bg-ink-950/60 backdrop-blur-2xl xl:w-[272px]">
      {/* Marka alanı */}
      <div className="flex items-center gap-3 px-5 pb-5 pt-6">
        <div className="ring-glow rounded-[15px]">
          <BrandMark className="size-10" />
        </div>
        <div className="min-w-0">
          <p className="font-display text-[17px] font-semibold leading-tight tracking-tight text-mist-50">
            Win<span className="text-gradient">Pilot</span>
          </p>
          <p className="mt-0.5 truncate text-[10px] font-semibold uppercase tracking-[0.2em] text-mist-500">
            Kontrol Merkezi
          </p>
        </div>
      </div>

      <div className="mx-5 h-px bg-gradient-to-r from-transparent via-white/[0.09] to-transparent" aria-hidden="true" />

      {/* Gezinme */}
      <nav className="app-scroll flex-1 overflow-y-auto px-3 pb-4 pt-1" aria-label="Ana gezinme">
        {NAV_GROUPS.map((group) => (
          <div key={group.label} className="mt-5 first:mt-3">
            <p className="eyebrow mb-2 px-3 text-[10px] tracking-[0.22em]">{group.label}</p>
            <ul className="space-y-1">
              {group.items.map((item) => {
                const isActive = item.id === active;
                const Icon = item.icon;
                return (
                  <li key={item.id}>
                    <button
                      type="button"
                      onClick={() => onNavigate(item.id)}
                      aria-current={isActive ? "page" : undefined}
                      className={cn(
                        "group relative flex w-full items-center gap-3 rounded-xl px-3 py-2.5 text-left text-[13.5px] font-medium transition-all duration-200",
                        isActive
                          ? "bg-gradient-to-r from-violet-500/[0.22] via-azure-500/[0.1] to-transparent text-white shadow-[inset_0_1px_0_rgba(255,255,255,0.05)]"
                          : "text-mist-400 hover:bg-white/[0.045] hover:text-mist-100",
                      )}
                    >
                      {isActive ? (
                        <span
                          className="absolute left-0 top-1/2 h-6 w-[3px] -translate-y-1/2 rounded-full bg-gradient-to-b from-violet-300 to-azure-400 shadow-[0_0_14px_rgba(167,139,250,0.9)]"
                          aria-hidden="true"
                        />
                      ) : null}
                      <span
                        className={cn(
                          "grid size-7 shrink-0 place-items-center rounded-lg border transition-all duration-200",
                          isActive
                            ? "border-violet-400/25 bg-violet-500/15 text-violet-200"
                            : "border-transparent text-mist-500 group-hover:border-white/[0.06] group-hover:bg-white/[0.035] group-hover:text-mist-200",
                        )}
                        aria-hidden="true"
                      >
                        <Icon className="size-[16px]" strokeWidth={1.9} />
                      </span>
                      <span className="flex-1 truncate">{item.label}</span>
                      {isActive ? (
                        <span className="size-1.5 shrink-0 rounded-full bg-violet-300 shadow-[0_0_10px_rgba(196,181,253,0.9)]" aria-hidden="true" />
                      ) : null}
                    </button>
                  </li>
                );
              })}
            </ul>
          </div>
        ))}
      </nav>

      {/* Alt bilgi kartı */}
      <div className="p-3.5 pt-2">
        <div className="glass-soft relative overflow-hidden rounded-2xl p-3.5">
          <div
            className={cn(
              "pointer-events-none absolute -right-8 -top-8 size-24 rounded-full blur-2xl",
              isElevated ? "bg-mint-400/15" : "bg-amber-400/12",
            )}
            aria-hidden="true"
          />
          <div className="relative flex items-center gap-2.5">
            <span
              className={cn(
                "grid size-8 shrink-0 place-items-center rounded-lg border",
                isElevated
                  ? "border-mint-400/25 bg-mint-400/10 text-mint-400"
                  : "border-amber-400/25 bg-amber-400/10 text-amber-400",
              )}
              aria-hidden="true"
            >
              {isElevated ? (
                <ShieldCheck className="size-4" strokeWidth={1.9} />
              ) : (
                <ShieldAlert className="size-4" strokeWidth={1.9} />
              )}
            </span>
            <div className="min-w-0 flex-1">
              <p className="truncate text-[12.5px] font-medium text-mist-100">
                {systemInfo == null ? "Yetki denetleniyor" : isElevated ? "Yönetici yetkisi" : "Standart yetki"}
              </p>
              <p className="truncate text-[11px] text-mist-500">
                {systemInfo == null
                  ? "Sistem bilgisi okunuyor…"
                  : isElevated
                    ? "Tüm sistem ayarları erişilebilir"
                    : "Bazı işlemler yönetici ister"}
              </p>
            </div>
          </div>
          <div className="relative mt-3 flex items-center justify-between border-t border-white/[0.055] pt-2.5 text-[10.5px] text-mist-500">
            <span className="font-medium text-mist-400">WinPilot v{version}</span>
            <span className="inline-flex items-center gap-1 rounded-md border border-white/[0.07] bg-white/[0.03] px-1.5 py-0.5 tracking-wide">
              <WifiOff className="size-2.5" aria-hidden="true" />
              Yerel
            </span>
          </div>
        </div>
      </div>
    </aside>
  );
}
