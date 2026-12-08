"use client";

import * as NavigationMenuPrimitive from "@radix-ui/react-navigation-menu";
import { ChevronDown } from "lucide-react";
import type { ComponentProps } from "react";
import { cn } from "@/lib/classes";

export function NavigationMenu({
  className,
  children,
  ...properties
}: ComponentProps<typeof NavigationMenuPrimitive.Root>) {
  return (
    <NavigationMenuPrimitive.Root
      data-slot="navigation-menu"
      delayDuration={40}
      skipDelayDuration={200}
      className={cn("relative flex items-center", className)}
      {...properties}
    >
      {children}
      <div className="absolute top-full left-1/2 z-50 flex -translate-x-1/2 justify-center">
        <NavigationMenuPrimitive.Viewport
          data-slot="navigation-menu-viewport"
          className="relative mt-2 h-(--radix-navigation-menu-viewport-height) w-(--radix-navigation-menu-viewport-width) origin-top overflow-hidden rounded-window border border-line bg-surface"
        />
      </div>
    </NavigationMenuPrimitive.Root>
  );
}

export function NavigationMenuList({
  className,
  ...properties
}: ComponentProps<typeof NavigationMenuPrimitive.List>) {
  return (
    <NavigationMenuPrimitive.List
      data-slot="navigation-menu-list"
      className={cn("flex items-center gap-1", className)}
      {...properties}
    />
  );
}

export function NavigationMenuItem({
  className,
  ...properties
}: ComponentProps<typeof NavigationMenuPrimitive.Item>) {
  return (
    <NavigationMenuPrimitive.Item
      data-slot="navigation-menu-item"
      className={cn("relative", className)}
      {...properties}
    />
  );
}

const triggerStyle =
  "inline-flex items-center gap-1 rounded-card px-3 py-1.5 text-small font-medium text-ink-secondary hover:text-ink focus-visible:text-ink data-[state=open]:text-ink";

export function NavigationMenuTrigger({
  className,
  children,
  ...properties
}: ComponentProps<typeof NavigationMenuPrimitive.Trigger>) {
  return (
    <NavigationMenuPrimitive.Trigger
      data-slot="navigation-menu-trigger"
      className={cn(triggerStyle, "group", className)}
      {...properties}
    >
      {children}
      <ChevronDown
        aria-hidden="true"
        className="size-3 transition-transform group-data-[state=open]:rotate-180"
      />
    </NavigationMenuPrimitive.Trigger>
  );
}

export function NavigationMenuContent({
  className,
  ...properties
}: ComponentProps<typeof NavigationMenuPrimitive.Content>) {
  return (
    <NavigationMenuPrimitive.Content
      data-slot="navigation-menu-content"
      className={cn("absolute top-0 left-0 p-3 text-small", className)}
      {...properties}
    />
  );
}

export function NavigationMenuLink({
  className,
  ...properties
}: ComponentProps<typeof NavigationMenuPrimitive.Link>) {
  return (
    <NavigationMenuPrimitive.Link
      data-slot="navigation-menu-link"
      className={cn(
        "flex items-center rounded-card px-2.5 py-1.5 text-small text-ink-secondary hover:bg-card hover:text-ink focus-visible:bg-card focus-visible:text-ink",
        className,
      )}
      {...properties}
    />
  );
}
