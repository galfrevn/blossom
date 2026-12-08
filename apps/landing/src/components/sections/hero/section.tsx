import { Suspense } from "react";
import { RepositoryStars } from "@/components/layout/stars";
import { ButtonLink } from "@/components/ui/button";
import type { Release } from "@/lib/github";
import { repository } from "@/lib/links";
import { Headline } from "@/components/ui/headline";
import { HeroDemo } from "./demo/stage";

export function HeroSection({ release }: { release: Release | undefined }) {
  return (
    <section className="bg-surface px-5 pt-24 pb-16 lg:pt-28">
      <div className="mx-auto w-full max-w-site">
        <div className="mb-9 max-w-[42rem] text-left">
          <Headline
            text="Every coding agent you run, one glance away."
            className="mb-3 text-hero text-balance text-ink"
          />
          <p className="mb-6 max-w-[36rem] animate-rise text-body text-ink-secondary text-pretty">
            Claude Code, Codex and 25 more agents, answered from the notch.
          </p>
          <div className="flex animate-rise-later flex-wrap items-center gap-2.5">
            <ButtonLink href={release?.archive?.url ?? "/download"} variant="download">
              Download for macOS
              <span data-slot="download-glyph" aria-hidden="true">
                ⤓
              </span>
            </ButtonLink>
            <ButtonLink href={repository} variant="secondary" external>
              Star on GitHub
              <Suspense fallback={null}>
                <RepositoryStars />
              </Suspense>
            </ButtonLink>
          </div>
        </div>
        <div className="animate-rise-last">
          <HeroDemo />
        </div>
      </div>
    </section>
  );
}
