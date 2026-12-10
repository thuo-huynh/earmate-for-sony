// The Widget: battery, sound mode and Meeting Mode in a small window of its own, on the desktop
// or on the taskbar. The app sizes and places the window; this draws what goes in it.
import { useRef, type MouseEvent, type ReactNode } from "react";
import type { Device, Level, SoundMode, WidgetForm } from "../bridge";
import { Headphones } from "../components/icons";
import { useT, type T } from "../lib/i18n";
import { cn } from "../lib/cn";
import { useApp } from "../state";

/** Bar colour, at the Tray Battery's thresholds: orange below 50%, red below 20%. */
export function tone(percent: number): "ok" | "warn" | "bad" {
  return percent < 20 ? "bad" : percent < 50 ? "warn" : "ok";
}

const fill = { ok: "bg-ok", warn: "bg-warn", bad: "bg-bad" } as const;

function Bar({ percent, small }: { percent: number; small?: boolean }) {
  const on = Math.round(percent / 10);
  return (
    <span aria-hidden className={cn("flex flex-1", small ? "gap-px" : "gap-[3px]")}>
      {Array.from({ length: 10 }, (_, i) => (
        <span key={i} className={cn("flex-1 rounded-[2px]", small ? "h-2" : "h-2.5", i < on ? fill[tone(percent)] : "bg-line-2")} />
      ))}
    </span>
  );
}

type Row = { label: string; name: string; level: Level };

/** One row per earbud (or one for headband headphones), then the case when asked for. */
function rows(d: Device, t: T, short: boolean, withCase: boolean): Row[] {
  const b = d.battery;
  const out: Row[] = [];
  const add = (level: Level | null, label: string, name: string) => level?.percent != null && out.push({ label, name, level });
  if (b.left || b.right) {
    add(b.left, short ? t.left_short : t.left, t.left);
    add(b.right, short ? t.right_short : t.right, t.right);
  } else {
    add(b.single, t.battery, t.battery);
  }
  if (withCase) add(b.case, t.case, t.case);
  return out;
}

function Battery({ rows, small, label }: { rows: Row[]; small?: boolean; label: string }) {
  return (
    <div role="img" aria-label={label} className={cn("flex flex-col", small ? "gap-1" : "gap-2")}>
      {rows.map((r) => (
        <div key={r.name} className={cn("flex items-center", small ? "gap-1.5 text-[11px]" : "gap-2.5 text-[13px]")}>
          <span className={cn("shrink-0 text-sub", small ? "w-3" : "w-12")}>{r.label}</span>
          <Bar percent={r.level.percent!} small={small} />
          <span className={cn("shrink-0 text-right tabular-nums", small ? "w-8" : "w-10")}>{r.level.percent}%</span>
        </div>
      ))}
    </div>
  );
}

const summary = (rows: Row[], t: T) =>
  rows.map((r) => `${r.name} ${r.level.percent}%${r.level.charging ? ` (${t.charging})` : ""}`).join(" · ");

function modeName(m: SoundMode | null, t: T) {
  return m?.kind === "noiseCancelling" ? t.nc : m?.kind === "ambient" ? t.ambient : m?.kind === "off" ? t.off : null;
}

/** Noise cancelling, then surroundings, then off, then back: like the Hotkey. */
function nextMode(m: SoundMode | null): SoundMode {
  if (m?.kind === "noiseCancelling") return { kind: "ambient", level: 10, voice: false };
  if (m?.kind === "ambient") return { kind: "off" };
  return { kind: "noiseCancelling" };
}

function Pill({ children, onClick, active, label }: { children: ReactNode; onClick(): void; active?: boolean; label?: string }) {
  return (
    <button
      aria-label={label}
      onClick={onClick}
      onDoubleClick={(e) => e.stopPropagation()}
      className={cn(
        "h-7 rounded-full px-3 text-xs font-medium transition-colors",
        active ? "bg-accent text-on-accent" : "border border-line-2 text-sub hover:text-text",
      )}
    >
      {children}
    </button>
  );
}

export function Widget() {
  const t = useT();
  const { s, act, backend } = useApp();
  const form: WidgetForm | null = s.widgetForm;
  const d = s.device;
  const press = useRef<{ x: number; y: number } | null>(null);
  const dragged = useRef(false);
  if (!form || !d) return null;

  const onTaskbar = form === "taskbar";
  const all = rows(d, t, false, true);
  const meeting = s.settings.meeting;
  const meetingText = !meeting.enabled ? t.widget_meeting_off : s.meetingActive ? t.widget_meeting_active : t.widget_meeting_on;
  const mode = modeName(d.soundMode, t);
  const details = [d.name, summary(all, t), mode, meetingText].filter(Boolean).join("\n");

  // A drag starts once the mouse has moved a little, so a click or double-click still reaches the
  // Widget. On the taskbar the app keeps only the sideways part of the drag.
  const down = (e: MouseEvent) => {
    dragged.current = false;
    const onButton = !onTaskbar && (e.target as HTMLElement).closest("button");
    if (e.button === 0 && !onButton) press.current = { x: e.clientX, y: e.clientY };
  };
  const move = (e: MouseEvent) => {
    const p = press.current;
    if (p && e.buttons === 1 && Math.hypot(e.clientX - p.x, e.clientY - p.y) > 3) {
      press.current = null;
      dragged.current = true;
      backend.dragWindow();
    }
  };
  const handlers = {
    onMouseDown: down,
    onMouseMove: move,
    onMouseUp: () => (press.current = null),
    onContextMenu: (e: MouseEvent) => {
      e.preventDefault();
      backend.widgetMenu();
    },
  };
  const widget = s.settings.widget;

  if (onTaskbar) {
    const two = rows(d, t, true, false);
    return (
      <button
        {...handlers}
        title={details}
        aria-label={`${t.tray_open}. ${details}`}
        onClick={() => !dragged.current && act({ type: "openWindow" })}
        className="flex h-full w-full items-center gap-2 border-l border-line-2 px-2 text-left text-text hover:bg-card/40"
      >
        <Headphones width={14} height={14} className="shrink-0 text-accent-text" />
        <span className="min-w-0 flex-1"><Battery rows={two} small label={summary(two, t)} /></span>
      </button>
    );
  }

  if (form === "compact") {
    const two = rows(d, t, true, false);
    return (
      <div
        {...handlers}
        title={`${details}\n\n${t.widget_hint}`}
        onDoubleClick={() => act({ type: "widget", widget: { ...widget, compact: false } })}
        className="h-full rounded-xl border border-line bg-card/90 px-3 py-2.5 text-text backdrop-blur"
      >
        <Battery rows={two} small label={summary(two, t)} />
      </div>
    );
  }

  return (
    <div
      {...handlers}
      title={t.widget_hint}
      onDoubleClick={() => act({ type: "widget", widget: { ...widget, compact: true } })}
      className="flex h-full flex-col gap-3 rounded-2xl border border-line bg-card/90 p-4 text-text backdrop-blur"
    >
      <div className="flex items-center gap-2.5">
        <span className="flex h-7 w-7 items-center justify-center rounded-lg bg-accent text-on-accent"><Headphones width={16} height={16} /></span>
        <div className="min-w-0 flex-1 leading-tight">
          <div className="truncate text-[15px] font-semibold">{d.name}</div>
          <div className="text-xs text-ok">{t.connected}</div>
        </div>
      </div>
      <Battery rows={all} label={summary(all, t)} />
      <div className="flex gap-2">
        {mode && (
          <Pill active label={`${t.widget_change_mode}: ${mode}`} onClick={() => act({ type: "soundMode", mode: nextMode(d.soundMode) })}>
            {mode}
          </Pill>
        )}
        <Pill onClick={() => act({ type: "meeting", meeting: { ...meeting, enabled: !meeting.enabled } })}>{meetingText}</Pill>
      </div>
    </div>
  );
}
