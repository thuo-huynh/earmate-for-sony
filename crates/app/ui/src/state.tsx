import { createContext, useContext } from "react";
import type { Action, Backend, Snapshot } from "./bridge";

export type Ctx = {
  s: Snapshot;
  act(a: Action): void;
  backend: Backend;
};

export const AppCtx = createContext<Ctx | null>(null);

export function useApp(): Ctx {
  const c = useContext(AppCtx);
  if (!c) throw new Error("useApp outside <App>");
  return c;
}

/** Scrolls the one page to a section, such as "devices" or "app". */
export function scrollToSection(id: string) {
  document.getElementById(id)?.scrollIntoView({ behavior: "smooth", block: "start" });
}
