// Direction B: the headphones fill a fixed stage on the left; every control scrolls in one
// column on the right. Meeting Mode sits under the headphones. Prototype only.
import { Logo, Power } from "../../components/icons";
import { useT } from "../../lib/i18n";
import { cn } from "../../lib/cn";
import { scrollToSection, useApp } from "../../state";
import { Equalizer } from "../Sound";
import { AppSettings, Devices, Extras, Footer, Listening, MeetingSection, NoHeadphones } from "../Page";
import { MoreMenu, round } from "../Shell";
import { DeviceTags, MeetingDock, Ring, Stage, batteries } from "./common";

export function HeroDesign({ onWelcome }: { onWelcome(): void }) {
  const t = useT();
  const { s, backend } = useApp();
  const d = s.device;
  return (
    <div className="relative flex h-full">
      {/* Stage */}
      <section className="hero-side relative flex w-[46%] min-w-[400px] flex-col overflow-hidden border-r border-line">
        <div aria-hidden className="hero-bg pointer-events-none absolute inset-0" />
        <div data-tauri-drag-region className="relative flex h-16 shrink-0 items-center gap-2 px-6">
          <span className="flex h-[24px] w-[24px] items-center justify-center rounded-[7px] bg-accent text-on-accent shadow-[0_0_16px_-2px_var(--accent)]"><Logo /></span>
          <span data-tauri-drag-region className="font-display text-[15px] font-semibold">Earmate</span>
        </div>
        {d ? (
          <div className="relative flex min-h-0 flex-1 flex-col px-8 pb-6">
            <div className="text-[11px] font-semibold tracking-[0.16em] text-accent-text uppercase">Sony</div>
            <h1 className="font-display text-[40px] font-bold leading-none tracking-tight">{d.name}</h1>
            <div className="mt-3"><DeviceTags device={d} /></div>
            <div className="flex min-h-0 flex-1 items-center justify-center">
              <Stage device={d} size={250} />
            </div>
            <div className="mb-4 flex justify-around">
              {batteries(t, d).map(([label, level]) => <Ring key={label} label={label} level={level} size={60} />)}
            </div>
            <MeetingDock onOpen={() => scrollToSection("meeting")} />
          </div>
        ) : (
          <div className="relative flex-1 overflow-y-auto px-8"><NoHeadphones /></div>
        )}
      </section>

      {/* Controls */}
      <div className="relative flex min-w-0 flex-1 flex-col">
        <header data-tauri-drag-region className="flex h-16 shrink-0 items-center justify-end gap-2 px-6">
          <MoreMenu onWelcome={onWelcome} />
          <button aria-label={t.close} className={cn(round, "hover:border-[#c42b1c] hover:bg-[#c42b1c] hover:text-white")} onClick={() => backend.window("close")}>
            <Power />
          </button>
        </header>
        <main className="min-h-0 flex-1 overflow-y-auto px-6 pb-8">
          <div className="mx-auto flex max-w-[560px] flex-col gap-3">
            {d && <Listening device={d} />}
            {d?.eq && <Equalizer device={d} />}
            <MeetingSection />
            {d && <Extras device={d} />}
            <Devices />
            <AppSettings />
            <Footer />
          </div>
        </main>
      </div>
    </div>
  );
}
