"use client";

import { useInView } from "motion/react";
import { type CSSProperties, type ReactNode, useRef } from "react";

type RevealProps = {
  children: ReactNode;
  step?: number;
  className?: string;
};

export function Reveal({ children, step = 0, className }: RevealProps) {
  const element = useRef<HTMLDivElement>(null);
  const isRevealed = useInView(element, { once: true, margin: "0px 0px -12% 0px" });

  return (
    <div
      ref={element}
      data-slot="reveal"
      data-revealed={isRevealed ? "" : undefined}
      style={{ "--reveal-step": step } as CSSProperties}
      className={className}
    >
      {children}
    </div>
  );
}
