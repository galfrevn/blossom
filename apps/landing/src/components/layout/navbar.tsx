import Link from "next/link";
import { Mark } from "@/components/ui/mark";
import { NavbarActions } from "./actions";
import { DesktopMenu } from "./menu";
import { MobileMenu } from "./mobile";

export function Navbar() {
  return (
    <header className="sticky top-0 z-50 w-full bg-surface px-5">
      <div className="mx-auto grid h-14 animate-rise-first w-full max-w-site grid-cols-[1fr_auto_auto] items-center lg:grid-cols-[auto_1fr_auto]">
        <Link href="/" className="inline-flex items-center gap-2 text-ink">
          <Mark className="size-4.5" />
          <span className="font-display text-body font-semibold tracking-tight">Blossom</span>
        </Link>
        <div className="hidden justify-center lg:flex">
          <DesktopMenu />
        </div>
        <div className="flex items-center gap-2 justify-self-end">
          <NavbarActions isInDocumentation={false} />
          <MobileMenu />
        </div>
      </div>
    </header>
  );
}
