import type { ReactNode } from "react";
import { ButtonLink } from "@/components/ui/button";
import { Reveal } from "@/components/ui/reveal";
import { documentation } from "@/lib/links";
import { ActingVisual } from "./acting";
import { PrivacyVisual } from "./privacy";
import { ProtocolVisual } from "./protocol";

type Principle = {
  title: string;
  description: string;
  link: { label: string; href: string };
  backdrop: string;
  visual: ReactNode;
};

const principles: readonly Principle[] = [
  {
    title: "Any agent, one open protocol",
    description:
      "Adapters speak JSON-RPC over stdio, in the shapes of the Agent Client Protocol. Bring the agent you use, or write its adapter in an afternoon.",
    link: { label: "Read the protocol", href: documentation("architecture/protocol.md") },
    backdrop: "bg-stone",
    visual: <ProtocolVisual />,
  },
  {
    title: "It acts only when you let it",
    description:
      "Starting, replying and stopping sessions stay off until you turn them on, agent by agent. A new session can work in its own git worktree.",
    link: { label: "How acting works", href: documentation("decisions/acting.md") },
    backdrop: "bg-clay",
    visual: <ActingVisual />,
  },
  {
    title: "Private by design",
    description:
      "What a request would do lives only in memory. Hooks print nothing, plugins reach the network only once you allow it, and there is no telemetry.",
    link: { label: "Read the privacy notes", href: documentation("privacy.md") },
    backdrop: "bg-sage",
    visual: <PrivacyVisual />,
  },
];

export function FrontierSection() {
  return (
    <section id="frontier" className="bg-surface px-5 py-16">
      <div className="mx-auto w-full max-w-site">
        <Reveal className="mb-8">
          <h2 className="max-w-[30rem] text-display text-balance text-ink">
            Open, careful and yours
          </h2>
        </Reveal>
        <Reveal step={1} className="grid grid-cols-1 gap-2.5 lg:grid-cols-3">
          {principles.map((principle) => (
            <article
              key={principle.title}
              className="group flex flex-col overflow-hidden rounded-card border border-line-subtle bg-card transition-colors hover:border-line"
            >
              <div
                className={`m-2 mb-0 flex min-h-[20rem] items-center rounded-panel px-5 py-8 ${principle.backdrop}`}
              >
                {principle.visual}
              </div>
              <div className="flex grow flex-col gap-1.5 p-6">
                <h3 className="text-lead text-ink">{principle.title}</h3>
                <p className="text-body text-ink-secondary text-pretty">{principle.description}</p>
                <div className="mt-auto pt-3">
                  <ButtonLink href={principle.link.href} variant="tertiary">
                    {principle.link.label} <span aria-hidden="true">→</span>
                  </ButtonLink>
                </div>
              </div>
            </article>
          ))}
        </Reveal>
      </div>
    </section>
  );
}
