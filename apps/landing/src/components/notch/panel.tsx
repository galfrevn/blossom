import type { ReactNode } from "react";

type PanelProps = {
  label: ReactNode;
  aside?: ReactNode;
  className?: string;
  children: ReactNode;
};

export function Panel({ label, aside, className = "", children }: PanelProps) {
  return (
    <div
      data-surface="dark"
      className={`w-full overflow-hidden rounded-t-window rounded-b-notch bg-black text-white shadow-window ${className}`}
    >
      <div className="flex h-9 items-center justify-between gap-3 px-4 text-product text-white/60">
        <span className="truncate">{label}</span>
        {aside}
      </div>
      {children}
    </div>
  );
}
