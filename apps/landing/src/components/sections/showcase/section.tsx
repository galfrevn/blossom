import { ButtonLink } from "@/components/ui/button";
import { Reveal } from "@/components/ui/reveal";
import { Command } from "@/components/ui/command";
import { documentation } from "@/lib/links";
import { brewInstallCommand } from "../download/data";
import { Card } from "./card";
import { ConnectVisual } from "./connect";
import { PluginsVisual } from "./plugins";
import { RequestsVisual } from "./requests";
import { SessionsVisual } from "./sessions";

function More({ href, label }: { href: string; label: string }) {
  return (
    <ButtonLink href={href} variant="tertiary">
      {label} <span aria-hidden="true">→</span>
    </ButtonLink>
  );
}

export function ShowcaseSection() {
  return (
    <section id="product" className="bg-surface px-5 py-16">
      <div className="mx-auto w-full max-w-site">
        <Reveal className="mb-8 flex flex-col gap-2 md:flex-row md:items-end md:justify-between">
          <h2 className="max-w-[30rem] text-display text-balance text-ink">
            Your agents work. You stay in flow.
          </h2>
          <p className="max-w-[26rem] text-body text-ink-secondary">
            Everything below is live. Click, toggle and press the keys: it is how Blossom feels.
          </p>
        </Reveal>
        <Reveal step={1} className="grid grid-cols-1 gap-2.5 lg:grid-cols-5">
          <Card
            identifier="requests"
            className="lg:col-span-3"
            backdrop="bg-stone"
            title="Answer from the notch"
            description="Edits, commands, plans and questions open below the notch by themselves. Allow with A, reject with D, and your editor keeps the keyboard."
            action={<More href={documentation("product/notch.md")} label="How requests work" />}
          >
            <RequestsVisual />
          </Card>
          <Card
            identifier="sessions"
            className="lg:col-span-2"
            backdrop="bg-clay"
            title="Every session in one list"
            description="Rest the pointer on the notch to see what each agent is doing, by agent or by project."
            action={
              <More href={documentation("product/notch.md")} label="Explore peek and detail" />
            }
          >
            <SessionsVisual />
          </Card>
          <Card
            identifier="connect"
            className="lg:col-span-2"
            backdrop="bg-sage"
            title="Connected in one click"
            description="Blossom finds the agents on your Mac and adds its hooks beside yours. Disconnect gives the file back."
            action={<Command value={brewInstallCommand} />}
          >
            <ConnectVisual />
          </Card>
          <Card
            identifier="plugins"
            className="lg:col-span-3"
            backdrop="bg-sand"
            title="Make the notch yours"
            description="Plugins add indicators, commands and panels for CI, reviews and timers. They run in a sandbox, written in Rust, JavaScript or AssemblyScript."
            action={<More href={documentation("plugins.md")} label="Write a plugin" />}
          >
            <PluginsVisual />
          </Card>
        </Reveal>
      </div>
    </section>
  );
}
