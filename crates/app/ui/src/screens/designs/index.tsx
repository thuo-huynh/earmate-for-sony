// The design prototypes: /?design=a, b or c (add &welcome for Welcome). Below 760px wide every
// direction folds back into today's single column.
import { motion } from "motion/react";
import { Headphones } from "../../components/icons";
import { useT } from "../../lib/i18n";
import { cn } from "../../lib/cn";
import { useApp } from "../../state";
import { Shell } from "../Shell";
import { Welcome } from "../Welcome";
import { HeroDesign } from "./Hero";
import { SidebarDesign } from "./Sidebar";
import { Stage, useNarrow } from "./common";

export type Design = "a" | "b" | "c";

export function designFromUrl(): Design | null {
  const d = new URLSearchParams(window.location.search).get("design");
  return d === "a" || d === "b" || d === "c" ? d : null;
}

export function DesignShell({ design, onWelcome }: { design: Design; onWelcome(): void }) {
  const narrow = useNarrow();
  if (narrow) return <Shell onWelcome={onWelcome} />;
  if (design === "b") return <HeroDesign onWelcome={onWelcome} />;
  return <SidebarDesign variant={design} onWelcome={onWelcome} />;
}

export function DesignWelcome({ design }: { design: Design }) {
  const narrow = useNarrow();
  const { s } = useApp();
  const t = useT();
  if (narrow) return <Welcome />;
  const aside = (
    <section className={cn("relative flex w-[44%] shrink-0 flex-col items-center justify-center overflow-hidden border-r border-line", design === "c" && "theme-c")}>
      <div aria-hidden className="hero-bg pointer-events-none absolute inset-0" />
      {design === "c" && <div aria-hidden className="grid-bg pointer-events-none absolute inset-0" />}
      {s.device ? (
        <>
          <Stage device={s.device} size={260} />
          <div className="relative mt-2 text-[11px] font-semibold tracking-[0.2em] text-accent-text uppercase">{t.welcome2_found}</div>
          <div className="relative font-display text-[30px] font-bold">{s.device.name}</div>
        </>
      ) : (
        <motion.span
          animate={{ scale: [1, 1.06, 1], opacity: [0.7, 1, 0.7] }}
          transition={{ duration: 2.4, repeat: Infinity }}
          className="relative flex h-[180px] w-[180px] items-center justify-center rounded-full border border-accent/40 text-accent-text shadow-[0_0_80px_-10px_var(--accent)]"
        >
          <Headphones width={72} height={72} strokeWidth={1.2} />
        </motion.span>
      )}
    </section>
  );
  return <div className={cn("h-full", design === "c" && "theme-c")}><Welcome aside={aside} /></div>;
}
