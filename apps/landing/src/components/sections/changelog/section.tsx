import { ArrowUpRight } from "lucide-react";
import Image from "next/image";
import { ButtonLink } from "@/components/ui/button";
import { Reveal } from "@/components/ui/reveal";
import { type Release, releaseDate } from "@/lib/github";
import { documentation, repository } from "@/lib/links";
import { author } from "@/lib/seo/site";
import { firstRelease } from "./data";

const ways = [
  {
    title: "Star the repository",
    destination: "GitHub",
    href: repository,
  },
  {
    title: "Pick a first issue",
    destination: "good first issue",
    href: `${repository}/issues?q=is%3Aopen+label%3A%22good+first+issue%22`,
  },
  {
    title: "Connect your agent",
    destination: "contributing.md",
    href: documentation("contributing.md"),
  },
  {
    title: "Sponsor the work",
    destination: "write to us",
    href: author.url,
  },
];

export function ChangelogSection({ release }: { release: Release | undefined }) {
  return (
    <section id="changelog" className="bg-surface px-5 py-16">
      <div className="mx-auto grid w-full max-w-site grid-cols-1 gap-2.5 lg:grid-cols-2">
        <Reveal className="grid">
          <div className="flex flex-col rounded-card border border-line-subtle bg-card p-6 lg:p-8">
            <p className="flex items-center gap-2 text-small text-ink-secondary">
              <span
                className={`size-1.5 rounded-full bg-accent ${release ? "" : "animate-pulse"}`}
              />
              {release
                ? `Changelog · Blossom ${release.version}, released ${releaseDate(release)}`
                : "Changelog · first release, coming soon"}
            </p>
            <h2 className="mt-3 mb-6 text-display text-balance text-ink">What 0.1 brings</h2>
            <ol className="relative flex flex-col gap-5 border-l border-line pl-6">
              {firstRelease.map((line) => (
                <li key={line} className="relative text-body text-ink">
                  <span className="absolute top-2 -left-[1.6rem] size-2 rounded-full border-2 border-surface bg-accent" />
                  {line}
                </li>
              ))}
            </ol>
            <div className="mt-auto pt-8">
              <ButtonLink href={documentation("changelog.md")} variant="tertiary">
                Read the whole changelog <span aria-hidden="true">→</span>
              </ButtonLink>
            </div>
          </div>
        </Reveal>
        <Reveal step={1} className="grid">
          <div className="flex flex-col rounded-card border border-line-subtle bg-card p-2.5">
            <div className="relative h-44 overflow-hidden rounded-panel sm:h-52">
              <Image
                src="/art/growing.webp"
                alt="Gardeners water, plant and prune cherry trees of every size on a terraced hillside."
                fill
                quality={90}
                sizes="(min-width: 1024px) 650px, 100vw"
                className="object-cover object-center"
              />
            </div>
            <div className="flex flex-1 flex-col px-3.5 pt-6 pb-3 lg:px-5.5">
              <h2 className="text-display text-balance text-ink">Help Blossom grow</h2>
              <p className="mt-2 mb-6 max-w-[30rem] text-body text-ink-secondary">
                Made in the open by one person, under MIT.
              </p>
              <ul className="mt-auto border-t border-line">
                {ways.map((way, index) => (
                  <li key={way.title} className="border-b border-line">
                    <a
                      href={way.href}
                      target={way.href.startsWith("http") ? "_blank" : undefined}
                      rel={way.href.startsWith("http") ? "noopener noreferrer" : undefined}
                      className="group flex items-baseline gap-4 py-3.5 text-ink"
                    >
                      <span className="font-mono text-caption text-ink-tertiary tabular-nums">
                        0{index + 1}
                      </span>
                      <span className="text-lead transition-transform duration-300 group-hover:translate-x-1">
                        {way.title}
                      </span>
                      <span className="ml-auto font-mono text-caption text-ink-tertiary max-sm:hidden">
                        {way.destination}
                      </span>
                      <ArrowUpRight
                        aria-hidden="true"
                        className="size-4 shrink-0 self-center text-ink-tertiary transition group-hover:translate-x-0.5 group-hover:-translate-y-0.5 group-hover:text-accent max-sm:ml-auto"
                      />
                    </a>
                  </li>
                ))}
              </ul>
            </div>
          </div>
        </Reveal>
      </div>
    </section>
  );
}
