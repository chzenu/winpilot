import { Component, type ErrorInfo, type ReactNode } from "react";
import { RotateCcw, TriangleAlert } from "lucide-react";

import { BrandMark } from "@/components/BrandMark";
import { Button } from "@/components/ui/Button";

interface ErrorBoundaryProps {
  children: ReactNode;
}

interface ErrorBoundaryState {
  hasError: boolean;
  errorMessage: string | null;
}

/**
 * Arayüzde beklenmeyen bir çizim hatası oluşursa beyaz ekran yerine
 * kullanıcıya anlaşılır bir kurtarma ekranı gösterir.
 */
export class ErrorBoundary extends Component<ErrorBoundaryProps, ErrorBoundaryState> {
  state: ErrorBoundaryState = { hasError: false, errorMessage: null };

  static getDerivedStateFromError(error: unknown): ErrorBoundaryState {
    const message = error instanceof Error ? error.message : typeof error === "string" ? error : null;
    return { hasError: true, errorMessage: message };
  }

  componentDidCatch(error: Error, info: ErrorInfo): void {
    console.error("WinPilot arayüz hatası:", error, info);
  }

  render(): ReactNode {
    if (!this.state.hasError) {
      return this.props.children;
    }

    return (
      <div className="app-backdrop relative grid h-full w-full place-items-center p-6 text-mist-100">
        <div className="app-grid pointer-events-none absolute inset-0" aria-hidden="true" />
        <div className="glass-card relative w-full max-w-md animate-rise overflow-hidden rounded-3xl p-7 text-center shadow-float">
          <div className="pointer-events-none absolute inset-x-10 top-0 h-px bg-gradient-to-r from-transparent via-rose-300/70 to-transparent" aria-hidden="true" />
          <div className="mx-auto flex items-center justify-center gap-3">
            <BrandMark className="size-10" />
            <span
              className="grid size-10 place-items-center rounded-2xl border border-rose-400/25 bg-rose-400/10 text-rose-400"
              aria-hidden="true"
            >
              <TriangleAlert className="size-5" strokeWidth={1.9} />
            </span>
          </div>
          <p className="eyebrow mt-5">WinPilot · Kurtarma Modu</p>
          <h1 className="mt-2 font-display text-[20px] font-semibold tracking-tight text-mist-50">
            Arayüzde beklenmeyen bir hata oluştu
          </h1>
          <p className="mt-2.5 text-[13px] leading-relaxed text-mist-400">
            WinPilot bu ekranı görüntüleyemiyor. Sistem ayarlarınız etkilenmedi; arayüzü yeniden yüklemek sorunu büyük olasılıkla
            çözecektir.
          </p>
          {this.state.errorMessage ? (
            <details className="mt-4 rounded-xl border border-white/[0.07] bg-ink-950/50 p-3 text-left">
              <summary className="cursor-pointer text-[12px] font-medium text-mist-300">Teknik ayrıntı</summary>
              <p className="app-scroll mt-2 max-h-28 overflow-auto break-words font-mono text-[11.5px] leading-relaxed text-rose-300/90">
                {this.state.errorMessage}
              </p>
            </details>
          ) : null}
          <Button
            variant="primary"
            className="mt-5 w-full"
            onClick={() => window.location.reload()}
            icon={<RotateCcw className="size-4" aria-hidden="true" />}
          >
            Arayüzü yeniden yükle
          </Button>
        </div>
      </div>
    );
  }
}
