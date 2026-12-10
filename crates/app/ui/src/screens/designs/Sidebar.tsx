// Direction A (and C, with variant="c"): a left sidebar, one section per page, Meeting Mode pinned
// at the foot of the sidebar. Prototype only.
import { AnimatePresence, motion } from "motion/react";
import { useState, type ReactNode } from "react";
import { Logo, Power } from "../../components/icons";
import { useT } from "../../lib/i18n";
import { cn } from "../../lib/cn";
import { useApp } from "../../state";
import { Equalizer } from "../Sound";
import { AppSettings, Devices, Extras, Footer, Listening, MeetingSection, NoHeadphones } from "../Page";
import { MoreMenu, round } from "../Shell";
import { MeetingDock, Ring, Stage, DeviceTags, batteries } from "./common";

type PageId = "home" | "sound" | "meeting" | "extras" | "devices" | "settings";

const icons: Record<PageId, ReactNode> = {
  home: <path d="M3 10.5 12 3l9 7.5V20a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1z" />,
  sound: <path d="M4 18V12M9 18V6M14 18v-8M19 18V9" />,
  meeting: <path d="M15 10l5-3v10l-5-3M3 7h12v10H3z" />,
  extras: <path d="M12 3v3M12 18v3M3 12h3M18 12h3M5.6 5.6l2.1 2.1M16.3 16.3l2.1 2.1M5.6 18.4l2.1-2.1M16.3 7.7l2.1-2.1M12 9a3 3 0 1 1 0 6 3 3 0 0 1 0-6z" />,
  devices: <path d="M4 14v-2a8 8 0 0 1 16 0v2M4 14h3v6H4zM17 14h3v6h-3z" />,
  settings: <path d="M4 6h10M18 6h2M4 12h4M12 12h8M4 18h12M20 18h0M14 4v4M8 10v4M16 16v4" />,
};

export function SidebarDesign({ variant = "a", onWelcome }: { variant?: "a" | "c"; onWelcome(): void }) {
  const t = useT();
  const { s, backend } = useApp();
  const d = s.device;
  const [page, setPage] = useState<PageId>("home");
  const nav: [PageId, string][] = [
    ["home", variant === "c" ? "Overview" : "Overview"],
    ["sound", t.eq],
    ["meeting", t.meeting],
    ["extras", t.extras],
    ["devices", t.devices],
    ["settings", t.settings],
  ];
  const c = variant === "c";

  return (
    <div className={cn("relative flex h-full", c ? "theme-c" : "theme-a")}>
      {c && <div aria-hidden className="grid-bg pointer-events-none absolute inset-0" />}
      {/* Sidebar */}
      <aside className="relative z-10 flex w-[236px] shrink-0 flex-col border-r border-line bg-card/40 backdrop-blur-xl">
        <div data-tauri-drag-region className="flex h-16 items-center gap-2 px-5">
          <span className="flex h-[24px] w-[24px] items-center justify-center rounded-[7px] bg-accent text-on-accent shadow-[0_0_16px_-2px_var(--accent)]"><Logo /></span>
          <span data-tauri-drag-region className={cn("font-display text-[15px] font-semibold", c && "tracking-[0.18em] uppercase")}>Earmate</span>
        </div>
        {d && (
          <button onClick={() => setPage("home")} className="mx-3 mb-3 flex items-center gap-3 rounded-xl border border-line bg-card/70 p-2.5 text-left hover:border-line-2">
            <img src={`/devices/${d.image}`} alt="" className="h-10 w-10 object-contain" />
            <div className="min-w-0">
              <div className={cn("truncate text-[13px] font-semibold", c && "tracking-wider uppercase")}>{d.name}</div>
              <div className="text-[11px] text-ok">● {t.connected}</div>
            </div>
          </button>
        )}
        <nav aria-label="Sections" className="flex flex-col gap-0.5 px-3">
          {nav.map(([id, label]) => {
            const on = page === id;
            return (
              <button
                key={id}
                onClick={() => setPage(id)}
                aria-current={on ? "page" : undefined}
                className={cn(
                  "nav-item relative flex h-10 items-center gap-3 rounded-xl px-3 text-[13px] font-medium transition-colors",
                  on ? "text-text" : "text-muted hover:text-text",
                )}
              >
                {on && (
                  <motion.span layoutId="nav" className="nav-on absolute inset-0 rounded-xl bg-accent-soft" transition={{ type: "spring", bounce: 0.15, duration: 0.4 }}>
                    <span className="absolute left-0 top-2 bottom-2 w-[3px] rounded-full bg-accent shadow-[0_0_10px_var(--accent)]" />
                  </motion.span>
                )}
                <svg aria-hidden className={cn("relative", on && "text-accent-text")} width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.7" strokeLinecap="round" strokeLinejoin="round">{icons[id]}</svg>
                <span className={cn("relative", c && "tracking-[0.12em] uppercase text-[12px]")}>{label}</span>
              </button>
            );
          })}
        </nav>
        <div className="flex-1" />
        <div className="p-3">
          <MeetingDock compact onOpen={() => setPage("meeting")} />
        </div>
      </aside>

      {/* Page */}
      <div className="relative z-10 flex min-w-0 flex-1 flex-col">
        <div aria-hidden className="glow pointer-events-none absolute inset-x-0 top-0 h-[460px]" />
        <header data-tauri-drag-region className="relative flex h-16 shrink-0 items-center justify-between px-7">
          <h1 data-tauri-drag-region className={cn("font-display text-[13px] font-semibold text-muted", c ? "tracking-[0.25em] uppercase" : "tracking-wide uppercase")}>
            {nav.find(([id]) => id === page)?.[1]}
          </h1>
          <div className="flex gap-2">
            <MoreMenu onWelcome={onWelcome} />
            <button aria-label={t.close} className={cn(round, "hover:border-[#c42b1c] hover:bg-[#c42b1c] hover:text-white")} onClick={() => backend.window("close")}>
              <Power />
            </button>
          </div>
        </header>
        <main className="relative min-h-0 flex-1 overflow-y-auto px-7 pb-8">
          <AnimatePresence mode="wait">
            <motion.div key={page} initial={{ opacity: 0, y: 8 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0, y: -8 }} transition={{ duration: 0.2 }}>
              {page === "home" && (d ? <Home c={c} /> : <div className="mx-auto max-w-[460px]"><NoHeadphones /></div>)}
              {page === "sound" && d?.eq && <Narrow><Equalizer device={d} /></Narrow>}
              {page === "meeting" && <Narrow><MeetingSection /></Narrow>}
              {page === "extras" && d && <Narrow><Extras device={d} /></Narrow>}
              {page === "devices" && <Narrow><Devices /></Narrow>}
              {page === "settings" && <Narrow><AppSettings /><Footer /></Narrow>}
            </motion.div>
          </AnimatePresence>
        </main>
      </div>
    </div>
  );
}

function Narrow({ children }: { children: ReactNode }) {
  return <div className="mx-auto flex max-w-[640px] flex-col gap-3">{children}</div>;
}

function Home({ c }: { c: boolean }) {
  const t = useT();
  const { s } = useApp();
  const d = s.device!;
  return (
    <div className="grid min-h-[calc(100vh-120px)] grid-cols-[minmax(0,1.1fr)_minmax(320px,1fr)] items-center gap-6">
      <div className="flex flex-col items-center">
        <Stage device={d} size={290} />
      </div>
      <div className="flex flex-col gap-4">
        <div>
          <div className={cn("text-[11px] font-semibold text-accent-text", c ? "tracking-[0.3em]" : "tracking-[0.16em]", "uppercase")}>Sony</div>
          <h2 className={cn("font-display font-bold leading-none tracking-tight", c ? "text-[46px] tracking-wider" : "text-[42px]")}>{d.name}</h2>
          <div className="mt-3"><DeviceTags device={d} /></div>
          {!d.verified && <p className="mt-2 text-xs text-warn">{t.unverified}</p>}
        </div>
        <div className="battery-panel flex justify-between gap-2 rounded-2xl border border-line bg-card/60 px-5 py-4 backdrop-blur">
          {batteries(t, d).map(([label, level]) => <Ring key={label} label={label} level={level} />)}
        </div>
        <Listening device={d} />
      </div>
    </div>
  );
}
