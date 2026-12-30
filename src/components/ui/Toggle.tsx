import { cn } from "@/lib/cn";

interface ToggleProps {
  checked: boolean;
  onChange: () => void;
  disabled?: boolean;
  loading?: boolean;
  label: string;
  /** Küçük varyant (tablo satırları için). */
  size?: "sm" | "md";
  className?: string;
}

/** Erişilebilir açma/kapama anahtarı (`role="switch"`). */
export function Toggle({ checked, onChange, disabled = false, loading = false, label, size = "md", className }: ToggleProps) {
  const isDisabled = disabled || loading;
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      title={label}
      disabled={isDisabled}
      onClick={onChange}
      className={cn(
        "relative inline-flex shrink-0 items-center rounded-full border transition-all duration-200 disabled:cursor-not-allowed disabled:opacity-45",
        size === "sm" ? "h-[18px] w-[32px]" : "h-[22px] w-[40px]",
        checked
          ? "border-violet-400/45 bg-gradient-to-r from-violet-500 to-azure-500 shadow-[0_0_18px_-2px_rgba(139,92,246,0.7)]"
          : "border-white/10 bg-white/[0.07]",
        loading && "animate-pulse-soft",
        className,
      )}
    >
      <span
        className={cn(
          "pointer-events-none inline-block rounded-full bg-white shadow-[0_1px_4px_rgba(0,0,0,0.45)] transition-transform duration-200",
          size === "sm" ? "size-[12px]" : "size-[16px]",
          checked ? (size === "sm" ? "translate-x-[16px]" : "translate-x-[20px]") : "translate-x-[2px]",
        )}
        aria-hidden="true"
      />
    </button>
  );
}
