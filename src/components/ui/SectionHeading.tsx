import type { ReactNode } from "react";

interface SectionHeadingProps {
  title: string;
  description?: string;
  action?: ReactNode;
  /** Başlığın üstünde görünen küçük bölüm etiketi. */
  eyebrow?: string;
}

/** İçerik bölümlerinin başlığı ve sağ tarafındaki eylem alanı. */
export function SectionHeading({ title, description, action, eyebrow }: SectionHeadingProps) {
  return (
    <div className="mb-4 flex flex-wrap items-end justify-between gap-3">
      <div className="min-w-0">
        {eyebrow ? <p className="eyebrow mb-1.5">{eyebrow}</p> : null}
        <h2 className="font-display text-[21px] font-semibold tracking-tight text-mist-50">{title}</h2>
        {description ? <p className="mt-1.5 max-w-3xl text-[13px] leading-relaxed text-mist-400">{description}</p> : null}
      </div>
      {action ? <div className="flex flex-wrap items-center gap-2">{action}</div> : null}
    </div>
  );
}
