import Image from "next/image";
import { ButtonLink } from "@/components/ui/button";
import { Mark } from "@/components/ui/mark";
import { Reveal } from "@/components/ui/reveal";
import { repository } from "@/lib/links";
import { author } from "@/lib/seo/site";
import { FooterColumn } from "./column";
import { footerColumns } from "./links";

export function Footer() {
  return (
    <footer className="w-full overflow-hidden bg-surface px-5 pt-8">
      <div className="mx-auto w-full max-w-site">
        <div className="relative isolate overflow-hidden rounded-card border border-line-subtle bg-sand">
          <Image
            src="/art/waiting.jpg"
            alt="A samurai kneels beneath a cherry tree in bloom, his sword at rest beside him."
            fill
            sizes="(min-width: 1300px) 1300px, 100vw"
            className="-z-1 object-cover object-[78%_center]"
          />
          <div className="flex max-w-[34rem] flex-col items-start gap-6 p-8 sm:p-12 lg:py-16">
            <h2 className="text-closing text-balance text-ink">
              Give your agents a place to wait for you.
            </h2>
            <div className="flex flex-col items-start gap-3">
              <ButtonLink href="/download" variant="download">
                Download for macOS
                <span data-slot="download-glyph" aria-hidden="true">
                  ⤓
                </span>
              </ButtonLink>
              <p className="flex gap-1.5 text-caption text-ink-secondary">
                <span className="rounded-full border border-line-strong px-2 py-0.5">
                  Linux soon
                </span>
                <span className="rounded-full border border-line-strong px-2 py-0.5">
                  Windows soon
                </span>
              </p>
            </div>
          </div>
        </div>
        <div className="grid grid-cols-2 gap-x-4 gap-y-10 pt-16 pb-12 md:grid-cols-[1.6fr_repeat(4,1fr)]">
          <div className="col-span-2 flex flex-col gap-3 md:col-span-1">
            <span className="flex items-center gap-2 text-ink">
              <Mark className="size-5 text-accent" />
              <span className="font-display text-body font-semibold tracking-tight">Blossom</span>
            </span>
            <p className="max-w-[18rem] text-small text-ink-secondary">
              A control center for your coding agents, CI and plugins, right in the notch.
            </p>
            <a
              href={repository}
              target="_blank"
              rel="noopener noreferrer"
              className="text-small text-ink underline decoration-line-strong underline-offset-4 hover:decoration-ink"
            >
              galfrevn/blossom
            </a>
          </div>
          <nav aria-label="Footer" className="contents">
            {footerColumns.map((column) => (
              <FooterColumn key={column.title} column={column} />
            ))}
          </nav>
        </div>
        <div className="border-t border-line-soft py-6 text-small text-ink-secondary">
          <p>
            © 2026 Blossom · MIT · Built by{" "}
            <a
              href={author.url}
              target="_blank"
              rel="noopener noreferrer"
              className="text-ink hover:text-accent"
            >
              {author.name}
            </a>
          </p>
        </div>
      </div>
      <div className="relative isolate -mx-5 mt-14 aspect-[1900/680] min-h-64">
        <Image
          src="/art/closing.webp"
          alt=""
          fill
          quality={90}
          sizes="100vw"
          className="-z-1 object-cover object-bottom"
        />
        <div
          aria-hidden="true"
          className="pointer-events-none absolute inset-x-0 top-0 h-[30%] bg-linear-to-b from-surface via-surface/50 to-transparent"
        />
        <Reveal
          step={2}
          className="pointer-events-none absolute inset-0 flex items-center justify-center"
        >
          <p
            aria-hidden="true"
            className="flex items-center justify-center gap-[0.2em] font-display text-wordmark leading-none text-accent/40 select-none"
          >
            <Mark className="size-[0.7em] shrink-0" />
            blossom
          </p>
        </Reveal>
      </div>
    </footer>
  );
}
