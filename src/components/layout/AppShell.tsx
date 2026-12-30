import type { ReactNode } from "react";

import { Sidebar } from "@/components/layout/Sidebar";
import { Topbar } from "@/components/layout/Topbar";
import type { SystemInfo } from "@/lib/types";
import type { NavItem, PageId } from "@/navigation";

interface AppShellProps {
  activePage: PageId;
  activeItem: NavItem;
  systemInfo: SystemInfo | null;
  refreshing: boolean;
  onNavigate: (page: PageId) => void;
  onRefresh: () => void;
  children: ReactNode;
}

/** Uygulamanın kalıcı çerçevesi: arka plan katmanı, kenar çubuğu, üst çubuk ve içerik. */
export function AppShell({
  activePage,
  activeItem,
  systemInfo,
  refreshing,
  onNavigate,
  onRefresh,
  children,
}: AppShellProps) {
  return (
    <div className="app-backdrop relative flex h-full w-full overflow-hidden text-mist-100">
      {/* Dekoratif katmanlar */}
      <div className="app-grid pointer-events-none absolute inset-0" aria-hidden="true" />
      <div className="app-vignette pointer-events-none absolute inset-0" aria-hidden="true" />
      <div
        className="pointer-events-none absolute -left-32 top-1/3 size-[420px] rounded-full bg-violet-600/[0.08] blur-3xl"
        aria-hidden="true"
      />
      <div
        className="pointer-events-none absolute -right-40 bottom-0 size-[520px] rounded-full bg-azure-600/[0.07] blur-3xl"
        aria-hidden="true"
      />

      <Sidebar active={activePage} onNavigate={onNavigate} systemInfo={systemInfo} />

      <div className="relative z-10 flex min-w-0 flex-1 flex-col">
        <Topbar item={activeItem} systemInfo={systemInfo} refreshing={refreshing} onRefresh={onRefresh} />
        <main className="app-scroll relative flex-1 overflow-y-auto overscroll-contain">
          <div className="mx-auto w-full max-w-[1360px] px-5 py-6 sm:px-7 lg:px-9 lg:py-8">{children}</div>
        </main>
      </div>
    </div>
  );
}
