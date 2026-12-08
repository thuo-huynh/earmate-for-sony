import { useEffect, useMemo, useState } from "react";
import { MotionConfig } from "motion/react";
import type { Action, Backend, Snapshot } from "./bridge";
import { I18n, table } from "./lib/i18n";
import { AppCtx, type View } from "./state";
import { Shell } from "./screens/Shell";
import { Welcome } from "./screens/Welcome";

function useDark(theme: Snapshot["settings"]["theme"]) {
  const query = useMemo(
    () => (typeof window.matchMedia === "function" ? window.matchMedia("(prefers-color-scheme: dark)") : null),
    [],
  );
  const [system, setSystem] = useState(query?.matches ?? true);
  useEffect(() => {
    if (!query) return;
    const on = (e: MediaQueryListEvent) => setSystem(e.matches);
    query.addEventListener("change", on);
    return () => query.removeEventListener("change", on);
  }, [query]);
  return theme === "dark" || (theme === "system" && system);
}

export function App({ backend }: { backend: Backend }) {
  const [s, setS] = useState<Snapshot | null>(null);
  const [view, setView] = useState<View>("home");
  const [welcomeAgain, setWelcomeAgain] = useState(false);

  useEffect(() => {
    const stop = backend.subscribe(setS);
    // The app may still be starting its workers: ask again until it answers.
    let timer: ReturnType<typeof setTimeout>;
    const load = () => backend.state().then(setS, () => (timer = setTimeout(load, 200)));
    load();
    return () => {
      stop();
      clearTimeout(timer);
    };
  }, [backend]);

  const lang = s?.settings.language ?? "vi";
  const t = useMemo(() => table(lang), [lang]);
  const dark = useDark(s?.settings.theme ?? "system");
  useEffect(() => {
    document.documentElement.lang = lang;
    document.documentElement.classList.toggle("dark", dark);
  }, [lang, dark]);

  if (!s) return null;
  const act = (a: Action) => {
    if (a.type === "finishWelcome") setWelcomeAgain(false);
    void backend.act(a);
  };
  const ctx = { s, act, go: setView, backend };
  const welcoming = !s.settings.welcomed || welcomeAgain;

  return (
    <MotionConfig reducedMotion="user">
      <I18n.Provider value={t}>
        <AppCtx.Provider value={ctx}>
          {welcoming ? <Welcome /> : <Shell view={view} onWelcome={() => setWelcomeAgain(true)} />}
        </AppCtx.Provider>
      </I18n.Provider>
    </MotionConfig>
  );
}
