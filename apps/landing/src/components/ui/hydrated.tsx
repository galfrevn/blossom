"use client";

import { type ReactNode, useSyncExternalStore } from "react";

function subscribe() {
  return () => {};
}

export function Hydrated({ children }: { children: ReactNode }) {
  const isHydrated = useSyncExternalStore(
    subscribe,
    () => true,
    () => false,
  );
  return isHydrated ? children : null;
}
