import Link from "next/link";
import type { CSSProperties, ReactNode } from "react";
import { Hydrated } from "./hydrated";

const variants = {
  primary:
    "rounded-full border border-ink bg-ink text-surface hover:border-ink-hover hover:bg-ink-hover active:bg-ink",
  download: "download-action rounded-full",
  secondary:
    "rounded-full border border-line-subtle bg-card-raised text-ink hover:bg-card-deep active:bg-card-raised",
  tertiary: "bg-transparent p-0 text-accent hover:text-accent-hover",
};

const sizes = {
  default: "px-[1.45em] py-[0.89em] text-body leading-none",
  small: "h-8 px-[1.15em] text-caption font-medium leading-none",
  plain: "text-body leading-normal",
};

const pixelColumns = 24;
const pixelRows = 6;
const pixelSpread = 240;

const pixels = Array.from({ length: pixelColumns * pixelRows }, (_, index) => {
  const column = index % pixelColumns;
  const row = Math.floor(index / pixelColumns);
  const noise = ((column * 73 + row * 151) % 97) / 97;
  const rise = (pixelRows - 1 - row) / (pixelRows - 1);
  const delay = Math.round((rise * 0.5 + noise * 0.5) * pixelSpread);
  return { "--delay": `${delay}ms`, "--delay-out": `${Math.round((pixelSpread - delay) * 0.6)}ms` };
});

function Pixels() {
  return (
    <span data-slot="download-pixels" aria-hidden="true">
      <Hydrated>
        {pixels.map((style, index) => (
          <span key={index} style={style as CSSProperties} />
        ))}
      </Hydrated>
    </span>
  );
}

type ButtonLinkProps = {
  href: string;
  variant: keyof typeof variants;
  size?: keyof typeof sizes;
  external?: boolean;
  className?: string;
  children: ReactNode;
};

export function ButtonLink({
  href,
  variant,
  size,
  external = false,
  className = "",
  children,
}: ButtonLinkProps) {
  const resolvedSize = size ?? (variant === "tertiary" ? "plain" : "default");
  const classes = `inline-flex items-center justify-center gap-1.5 ${variants[variant]} ${sizes[resolvedSize]} ${className}`;
  const surface = variant === "primary" || variant === "download" ? "dark" : undefined;
  const content = (
    <>
      {variant === "download" ? <Pixels /> : null}
      {children}
    </>
  );

  if (external || href.startsWith("http") || href.startsWith("#")) {
    return (
      <a
        href={href}
        target={external ? "_blank" : undefined}
        rel={external ? "noopener noreferrer" : undefined}
        data-surface={surface}
        className={classes}
      >
        {content}
      </a>
    );
  }

  return (
    <Link href={href} data-surface={surface} className={classes}>
      {content}
    </Link>
  );
}
