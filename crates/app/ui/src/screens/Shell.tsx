import { motion } from "motion/react";
import type { ReactNode } from "react";
import { Close, Gear, Headphones, Logo, Maximize, Minimize, Sliders, Video } from "../components/icons";
import { useT } from "../lib/i18n";
import { cn } from "../lib/cn";
import { useApp, type View } from "../state";
import { Home } from "./Home";
import { Sound } from "./Sound";
import { MeetingPage } from "./Meeting";
import { SettingsPage } from "./Settings";
import { NoDevice } from "./NoDevice";

export function TitleBar() {
  const t = useT();
  const { backend } = useApp();
  const btn = "flex h-11 w-12 items-center justify-center text-muted hover:bg-card-2 hover:text-text";
  return (
    <header data-tauri-drag-region className="flex h-11 shrink-0 items-center justify-between border-b border-line pl-4">
      <div data-tauri-drag-region className="flex items-center gap-2.5">
        <span className="flex h-[22px] w-[22px] items-center justify-center rounded-[7px] bg-accent text-on-accent"><Logo /></span>
        <span className="font-display text-[15px] font-semibold">Earmate</span>
        <span className="text-[13px] text-muted">for Sony</span>
      </div>
      <div className="flex">
        <button aria-label={t.minimize} className={btn} onClick={() => backend.window("minimize")}><Minimize /></button>
        <button aria-label={t.maximize} className={btn} onClick={() => backend.window("toggleMaximize")}><Maximize /></button>
        <button aria-label={t.close} className={cn(btn, "hover:bg-[#c42b1c] hover:text-white")} onClick={() => backend.window("close")}><Close /></button>
      </div>
    </header>
  );
}

function NavLink({ to, view, label, icon }: { to: View; view: View; label: string; icon: ReactNode }) {
  const { go } = useApp();
  const here = to === view || (to === "home" && view === "devices");
  return (
    <a
      href={`#${to}`}
      aria-current={here ? "page" : undefined}
      onClick={(e) => {
        e.preventDefault();
        go(to);
      }}
      className={cn(
        "relative flex w-14 flex-col items-center gap-1 rounded-xl py-2 text-center text-[11px] leading-tight font-medium text-muted hover:bg-card-2 hover:text-text",
        here && "text-text",
      )}
    >
      {here && <motion.span layoutId="nav" className="absolute inset-0 rounded-xl bg-card-2" transition={{ type: "spring", bounce: 0.2, duration: 0.4 }} />}
      <span className={cn("relative", here && "text-accent-text")}>{icon}</span>
      <span className="relative">{label}</span>
    </a>
  );
}

export function Shell({ view, onWelcome }: { view: View; onWelcome(): void }) {
  const t = useT();
  const { s } = useApp();
  const needsDevice = view === "home" || view === "sound" || view === "devices";
  let page: ReactNode;
  if (view === "devices" || (needsDevice && !s.device)) page = <NoDevice choosing={view === "devices"} />;
  else if (view === "home") page = <Home />;
  else if (view === "sound") page = <Sound />;
  else if (view === "meeting") page = <MeetingPage />;
  else page = <SettingsPage onWelcome={onWelcome} />;

  return (
    <div className="flex h-full flex-col">
      <TitleBar />
      <div className="flex min-h-0 flex-1">
        <nav aria-label="Earmate" className="flex w-[76px] shrink-0 flex-col items-center gap-1.5 border-r border-line bg-rail py-4">
          <NavLink to="home" view={view} label={t.nav_home} icon={<Headphones />} />
          <NavLink to="sound" view={view} label={t.nav_sound} icon={<Sliders />} />
          <NavLink to="meeting" view={view} label={t.meeting} icon={<Video />} />
          <div className="flex-1" />
          <NavLink to="settings" view={view} label={t.settings} icon={<Gear />} />
        </nav>
        <motion.main
          key={view + (s.device ? "" : "-none")}
          initial={{ opacity: 0, y: 8 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.22, ease: "easeOut" }}
          className="min-w-0 flex-1 overflow-y-auto px-7 py-6"
        >
          {page}
        </motion.main>
      </div>
    </div>
  );
}
