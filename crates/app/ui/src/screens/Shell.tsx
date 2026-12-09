import { AnimatePresence, motion } from "motion/react";
import { useEffect, useRef, useState, type ReactNode } from "react";
import { Logo, More, Power } from "../components/icons";
import { useT } from "../lib/i18n";
import { cn } from "../lib/cn";
import { scrollToSection, useApp } from "../state";
import { Page } from "./Page";

const SOURCE = "https://github.com/thuo-huynh/earmate-for-sony";
const round =
  "flex h-10 w-10 items-center justify-center rounded-full border border-line bg-card/70 text-sub backdrop-blur transition-colors hover:border-line-2 hover:text-text";

/** The "⋯" button: the few things that do not belong on the page itself. */
function MoreMenu({ onWelcome }: { onWelcome(): void }) {
  const t = useT();
  const { backend } = useApp();
  const [open, setOpen] = useState(false);
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!open) return;
    const away = (e: PointerEvent) => !box.current?.contains(e.target as Node) && setOpen(false);
    const esc = (e: KeyboardEvent) => e.key === "Escape" && setOpen(false);
    document.addEventListener("pointerdown", away);
    document.addEventListener("keydown", esc);
    return () => {
      document.removeEventListener("pointerdown", away);
      document.removeEventListener("keydown", esc);
    };
  }, [open]);
  const item = (label: string, run: () => void) => (
    <button
      role="menuitem"
      key={label}
      onClick={() => {
        setOpen(false);
        run();
      }}
      className="w-full rounded-[10px] px-3 py-2 text-left text-[13px] text-sub hover:bg-card-2 hover:text-text"
    >
      {label}
    </button>
  );
  return (
    <div ref={box} className="relative">
      <button aria-label={t.more_menu} aria-haspopup="menu" aria-expanded={open} className={round} onClick={() => setOpen(!open)}>
        <More />
      </button>
      <AnimatePresence>
        {open && (
          <motion.div
            role="menu"
            aria-label={t.more_menu}
            initial={{ opacity: 0, scale: 0.95, y: -4 }}
            animate={{ opacity: 1, scale: 1, y: 0 }}
            exit={{ opacity: 0, scale: 0.95, y: -4 }}
            transition={{ duration: 0.14 }}
            className="absolute right-0 top-12 z-20 w-56 origin-top-right rounded-2xl border border-line-2 bg-card p-1.5 shadow-2xl"
          >
            {item(t.settings, () => scrollToSection("app"))}
            {item(t.switch_device, () => scrollToSection("devices"))}
            {item(t.minimize, () => backend.window("minimize"))}
            <div className="my-1 h-px bg-line" />
            {item(t.show_welcome, onWelcome)}
            {item(t.source_code, () => backend.openUrl(SOURCE))}
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  );
}

/** The top of the window: drag it to move the window. Earmate's mark left, round buttons right. */
export function TitleBar({ children }: { children?: ReactNode }) {
  const t = useT();
  const { s, backend } = useApp();
  return (
    <header data-tauri-drag-region className="flex h-16 shrink-0 items-center justify-between px-5">
      <div data-tauri-drag-region className="flex items-center gap-2">
        <span className="flex h-[22px] w-[22px] items-center justify-center rounded-[7px] bg-accent text-on-accent"><Logo /></span>
        <span data-tauri-drag-region className="font-display text-[15px] font-semibold">Earmate</span>
      </div>
      <div className="flex gap-2">
        {children}
        <button
          aria-label={s.settings.closeToTray ? t.hide_to_tray : t.close}
          title={s.settings.closeToTray ? t.hide_to_tray : t.close}
          className={cn(round, "hover:border-[#c42b1c] hover:bg-[#c42b1c] hover:text-white")}
          onClick={() => backend.window("close")}
        >
          <Power />
        </button>
      </div>
    </header>
  );
}

export function Shell({ onWelcome }: { onWelcome(): void }) {
  return (
    <div className="relative flex h-full flex-col">
      <div aria-hidden className="glow pointer-events-none absolute inset-x-0 top-0 h-[420px]" />
      <div className="relative z-10">
        <TitleBar><MoreMenu onWelcome={onWelcome} /></TitleBar>
      </div>
      <main className="relative min-h-0 flex-1 overflow-y-auto px-5 pb-8">
        <Page />
      </main>
    </div>
  );
}
