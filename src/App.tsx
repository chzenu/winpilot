import { lazy, Suspense, useCallback, useEffect, useMemo, useState } from "react";
import { LoaderCircle } from "lucide-react";

import { ErrorBoundary } from "@/components/ErrorBoundary";
import { AppShell } from "@/components/layout/AppShell";
import { getSystemInfo, isTauriRuntime } from "@/lib/api";
import { errorToMessage } from "@/lib/format";
import type { SystemInfo } from "@/lib/types";
import { getNavItem, isPageId, type PageId } from "@/navigation";

const Dashboard = lazy(() => import("@/pages/Dashboard").then((module) => ({ default: module.Dashboard })));
const OptimizePage = lazy(() => import("@/pages/Optimize").then((module) => ({ default: module.OptimizePage })));
const BackgroundPage = lazy(() => import("@/pages/Background").then((module) => ({ default: module.BackgroundPage })));
const StartupPage = lazy(() => import("@/pages/Startup").then((module) => ({ default: module.StartupPage })));
const ServicesPage = lazy(() => import("@/pages/Services").then((module) => ({ default: module.ServicesPage })));
const GamingPage = lazy(() => import("@/pages/Gaming").then((module) => ({ default: module.GamingPage })));
const TweaksPage = lazy(() => import("@/pages/Tweaks").then((module) => ({ default: module.TweaksPage })));
const RestorePage = lazy(() => import("@/pages/Restore").then((module) => ({ default: module.RestorePage })));

const PAGE_STORAGE_KEY = "winpilot:last-page";

const NOT_IN_TAURI_MESSAGE =
  "WinPilot arka ucuna bağlanılamadı. Uygulamayı `npm run tauri dev` komutuyla başlattığınızdan emin olun.";

function readStoredPage(): PageId {
  try {
    const stored = window.localStorage.getItem(PAGE_STORAGE_KEY);
    if (stored && isPageId(stored)) {
      return stored;
    }
  } catch {
    // localStorage kullanılamıyorsa varsayılan sayfayla devam et.
  }
  return "dashboard";
}

export default function App() {
  const [page, setPage] = useState<PageId>(readStoredPage);
  const [systemInfo, setSystemInfo] = useState<SystemInfo | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const refreshSystemInfo = useCallback(async () => {
    if (!isTauriRuntime()) {
      setLoading(false);
      setError(NOT_IN_TAURI_MESSAGE);
      return;
    }

    setLoading(true);
    setError(null);
    try {
      const info = await getSystemInfo();
      setSystemInfo(info);
    } catch (cause) {
      setError(errorToMessage(cause));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void refreshSystemInfo();
  }, [refreshSystemInfo]);

  const activeItem = useMemo(() => getNavItem(page), [page]);

  useEffect(() => {
    document.title = `${activeItem.label} · WinPilot`;
    try {
      window.localStorage.setItem(PAGE_STORAGE_KEY, page);
    } catch {
      // Kalıcılık kritik değil; sessizce devam et.
    }
  }, [activeItem.label, page]);

  const renderPage = () => {
    switch (page) {
      case "dashboard":
        return (
          <Dashboard
            systemInfo={systemInfo}
            loading={loading}
            error={error}
            onRefresh={() => void refreshSystemInfo()}
            onNavigate={setPage}
          />
        );
      case "optimize":
        return <OptimizePage />;
      case "background":
        return <BackgroundPage />;
      case "startup":
        return <StartupPage />;
      case "services":
        return <ServicesPage />;
      case "gaming":
        return <GamingPage />;
      case "tweaks":
        return <TweaksPage />;
      case "restore":
        return <RestorePage />;
    }
  };

  return (
    <ErrorBoundary>
      <AppShell
        activePage={page}
        activeItem={activeItem}
        systemInfo={systemInfo}
        refreshing={loading && systemInfo !== null}
        onNavigate={setPage}
        onRefresh={() => void refreshSystemInfo()}
      >
        <div key={page} className="animate-rise">
          <Suspense
            fallback={
              <div className="flex min-h-[50vh] flex-col items-center justify-center gap-3 text-mist-400" role="status">
                <LoaderCircle className="size-5 animate-spin text-violet-300" aria-hidden="true" />
                <span className="text-[13px]">Modül yükleniyor…</span>
              </div>
            }
          >
            {renderPage()}
          </Suspense>
        </div>
      </AppShell>
    </ErrorBoundary>
  );
}
