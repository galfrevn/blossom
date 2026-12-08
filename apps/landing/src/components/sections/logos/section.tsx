import { Hydrated } from "@/components/ui/hydrated";
import { Reveal } from "@/components/ui/reveal";
import { Logo } from "@/components/ui/logo";
import { agents } from "@/lib/data/adapters";
import { checkIncludedAdapters } from "@/lib/data/included";

checkIncludedAdapters();

function Row({ isCopy }: { isCopy: boolean }) {
  return (
    <ul aria-hidden={isCopy} className="flex shrink-0 gap-2.5 pr-2.5">
      {agents.map((adapter) => (
        <li
          key={adapter.identifier}
          className="flex h-14 shrink-0 items-center gap-2.5 rounded-card border border-line-subtle bg-card px-4 transition-colors hover:border-line hover:bg-card-hover"
        >
          <Logo
            name={adapter.name}
            logo={adapter.logo}
            colors={adapter.colors}
            picture={adapter.picture}
            className="size-6 rounded-panel"
          />
          <span className="text-small whitespace-nowrap text-ink">{adapter.name}</span>
        </li>
      ))}
    </ul>
  );
}

export function LogosSection() {
  return (
    <section id="logos" aria-labelledby="logos-title" className="bg-surface pt-2 pb-12">
      <Reveal className="mx-auto mb-6 w-full max-w-site px-5 text-center">
        <h2 id="logos-title" className="text-small text-ink">
          Works with {agents.length} coding agents, and any other through an adapter
        </h2>
      </Reveal>
      <Reveal step={1}>
        <div data-slot="marquee-track" className="mx-auto w-full max-w-site overflow-hidden">
          <div data-slot="marquee" className="flex w-max">
            <Row isCopy={false} />
            <Hydrated>
              <Row isCopy />
            </Hydrated>
          </div>
        </div>
      </Reveal>
    </section>
  );
}
