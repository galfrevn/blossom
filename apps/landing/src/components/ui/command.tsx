"use client";

import { useEffect, useState } from "react";

type CommandProps = {
  value: string;
  className?: string;
};

export function Command({ value, className = "" }: CommandProps) {
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    if (!copied) {
      return;
    }

    const timer = window.setTimeout(() => setCopied(false), 1800);
    return () => window.clearTimeout(timer);
  }, [copied]);

  async function copyCommand() {
    try {
      await navigator.clipboard.writeText(value);
      setCopied(true);
    } catch {
      setCopied(false);
    }
  }

  return (
    <button
      type="button"
      onClick={copyCommand}
      data-copied={copied ? "" : undefined}
      aria-label={copied ? `Copied ${value}` : `Copy command: ${value}`}
      className={`group inline-grid max-w-full grid-cols-[minmax(0,1fr)_auto] items-center gap-4 rounded-card border border-line-subtle bg-card-hover px-3.5 py-2.5 text-left font-mono text-small text-ink transition-[background-color,border-color] duration-200 hover:border-line hover:bg-card-raised ${className}`}
    >
      <span className="truncate">{value}</span>
      <span
        data-slot="copy-icon"
        aria-hidden="true"
        className="relative size-4.5 text-ink-secondary transition-all duration-200 group-hover:scale-110 group-hover:text-ink"
      >
        <svg
          viewBox="0 0 16 16"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.4"
          className="absolute inset-0 size-full transition-all"
        >
          <rect x="5" y="5" width="8.5" height="8.5" rx="1.5" />
          <path d="M11 5V3.5A1.5 1.5 0 0 0 9.5 2h-6A1.5 1.5 0 0 0 2 3.5v6A1.5 1.5 0 0 0 3.5 11H5" />
        </svg>
        <svg
          viewBox="0 0 16 16"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.8"
          strokeLinecap="round"
          strokeLinejoin="round"
          className="absolute inset-0 size-full text-ink"
        >
          <path d="M3 8.5l3.2 3.2L13 4.8" />
        </svg>
      </span>
    </button>
  );
}
