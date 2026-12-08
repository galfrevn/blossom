"use client";

import { ArrowRight } from "lucide-react";
import Image from "next/image";
import Link from "next/link";
import type { ReactNode } from "react";
import {
  NavigationMenu,
  NavigationMenuContent,
  NavigationMenuItem,
  NavigationMenuLink,
  NavigationMenuList,
  NavigationMenuTrigger,
} from "@/components/ui/navigation";
import { documentation } from "@/lib/links";
import { navigation, type MenuLink } from "./links";

const topLevel =
  "px-3 py-1.5 text-small font-medium text-ink-secondary hover:bg-transparent hover:text-ink";

function PanelItem({ link }: { link: MenuLink }) {
  const Icon = link.icon;
  return (
    <NavigationMenuLink asChild className="items-center gap-3 px-3 py-2.5">
      <Link href={link.href}>
        <span className="grid size-8 shrink-0 place-items-center rounded-card border border-line text-ink">
          <Icon aria-hidden="true" className="size-4" strokeWidth={1.75} />
        </span>
        <span className="flex flex-col">
          <span className="font-medium text-ink">{link.label}</span>
          <span className="text-ink-secondary">{link.description}</span>
        </span>
      </Link>
    </NavigationMenuLink>
  );
}

function DownloadCard() {
  return (
    <NavigationMenuLink
      asChild
      className="w-44 flex-col items-start justify-between gap-3 bg-accent p-4 text-surface hover:bg-accent-hover hover:text-surface focus-visible:bg-accent-hover focus-visible:text-surface"
    >
      <Link href="/download">
        <Image
          src="/branding/icon.png"
          alt=""
          width={48}
          height={48}
          unoptimized
          className="-m-1"
        />
        <span className="flex flex-col">
          <span className="font-medium">Blossom for macOS</span>
          <span className="inline-flex items-center gap-1 text-surface/75">
            Download
            <ArrowRight aria-hidden="true" className="size-3.5" />
          </span>
        </span>
      </Link>
    </NavigationMenuLink>
  );
}

function ContributeStrip() {
  return (
    <div className="col-span-2 mt-1 flex items-center justify-between gap-6 border-t border-line-soft px-3 pt-3 pb-1 text-ink-secondary">
      <span>Open source, MIT</span>
      <NavigationMenuLink asChild className="gap-1 p-0 font-medium text-ink hover:bg-transparent">
        <Link href={documentation("contributing.md")}>
          Contribute
          <ArrowRight aria-hidden="true" className="size-3.5" />
        </Link>
      </NavigationMenuLink>
    </div>
  );
}

const panelExtras: Record<string, { aside?: ReactNode; footer?: ReactNode }> = {
  Product: { aside: <DownloadCard /> },
  Developers: { footer: <ContributeStrip /> },
};

export function DesktopMenu() {
  return (
    <NavigationMenu aria-label="Main">
      <NavigationMenuList>
        {navigation.map((entry) =>
          entry.kind === "group" ? (
            <NavigationMenuItem key={entry.label}>
              <NavigationMenuTrigger>{entry.label}</NavigationMenuTrigger>
              <NavigationMenuContent>
                <div className="flex gap-3">
                  <ul className="grid grid-cols-[auto_auto] content-start gap-1.5 whitespace-nowrap">
                    {entry.links.map((link) => (
                      <li key={link.label}>
                        <PanelItem link={link} />
                      </li>
                    ))}
                    {panelExtras[entry.label]?.footer}
                  </ul>
                  {panelExtras[entry.label]?.aside}
                </div>
              </NavigationMenuContent>
            </NavigationMenuItem>
          ) : (
            <NavigationMenuItem key={entry.label}>
              <NavigationMenuLink asChild className={topLevel}>
                <Link href={entry.href}>{entry.label}</Link>
              </NavigationMenuLink>
            </NavigationMenuItem>
          ),
        )}
      </NavigationMenuList>
    </NavigationMenu>
  );
}
