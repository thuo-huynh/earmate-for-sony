import { createContext, useContext } from "react";
import type { Action, Backend, Snapshot } from "./bridge";

export type View = "home" | "sound" | "meeting" | "settings" | "devices";

export type Ctx = {
  s: Snapshot;
  act(a: Action): void;
  go(v: View): void;
  backend: Backend;
};

export const AppCtx = createContext<Ctx | null>(null);

export function useApp(): Ctx {
  const c = useContext(AppCtx);
  if (!c) throw new Error("useApp outside <App>");
  return c;
}
