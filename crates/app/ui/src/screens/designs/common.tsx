// Pieces shared by the three design directions (prototype: open /?design=a, b or c in `npm run dev`).
import { motion } from "motion/react";
import { useEffect, useState } from "react";
import type { Device, Level } from "../../bridge";
import { Switch } from "../../components/ui/switch";
import { Dot } from "../../components/device";
import { Video } from "../../components/icons";
import { useT } from "../../lib/i18n";
import { cn } from "../../lib/cn";
import { useApp } from "../../state";
import { modeName } from "../Page";

/** A round battery gauge: the ring fills with the charge. */
export function Ring({ label, level, size = 64 }: { label: string; level: Level; size?: number }) {
  const t = useT();
  const pct = level.percent ?? 0;
  const r = size / 2 - 5;
  const c = 2 * Math.PI * r;
  const color = level.charging ? "var(--warn)" : pct < 20 ? "var(--bad)" : "var(--accent)";
  return (
    <div role="img" aria-label={`${label} ${level.percent ?? "–"}%${level.charging ? `, ${t.charging}` : ""}`} className="flex flex-col items-center gap-1.5">
      <div className="relative" style={{ width: size, height: size }}>
        <svg width={size} height={size} className="-rotate-90">
          <circle cx={size / 2} cy={size / 2} r={r} fill="none" stroke="var(--line-2)" strokeWidth={4} />
          <motion.circle
            cx={size / 2} cy={size / 2} r={r} fill="none" stroke={color} strokeWidth={4} strokeLinecap="round"
            strokeDasharray={c}
            initial={{ strokeDashoffset: c }}
            animate={{ strokeDashoffset: c * (1 - pct / 100) }}
            transition={{ duration: 0.9, ease: "easeOut" }}
            style={{ filter: `drop-shadow(0 0 6px ${color})` }}
          />
        </svg>
        <span className="absolute inset-0 flex items-center justify-center font-display text-[15px] font-semibold tabular-nums">
          {level.percent ?? "–"}<span className="text-[10px] text-muted">%</span>
        </span>
      </div>
      <span className="flex items-center gap-1 text-[11px] font-medium tracking-wide text-muted uppercase">
        {level.charging && <span className="text-warn">⚡</span>}{label}
      </span>
    </div>
  );
}

export function batteries(t: ReturnType<typeof useT>, d: Device): [string, Level][] {
  const b = d.battery;
  return ([[t.headphones, b.single], [t.left, b.left], [t.right, b.right], [t.case, b.case]] as [string, Level | null][]).filter(
    (x): x is [string, Level] => x[1] !== null,
  );
}

/** The headphones on a lit stage, with a soft reflection on the floor. */
export function Stage({ device, size = 300, className }: { device: Device; size?: number; className?: string }) {
  return (
    <div className={cn("relative flex flex-col items-center", className)}>
      <div aria-hidden className="stage-light pointer-events-none absolute left-1/2 top-1/2 -translate-x-1/2 -translate-y-1/2" style={{ width: size * 1.6, height: size * 1.3 }} />
      <motion.img
        key={device.image}
        src={`/devices/${device.image}`}
        alt={device.name}
        draggable={false}
        initial={{ opacity: 0, y: 12, scale: 0.95 }}
        animate={{ opacity: 1, y: [0, -6, 0], scale: 1 }}
        transition={{ opacity: { duration: 0.5 }, scale: { duration: 0.5 }, y: { duration: 6, repeat: Infinity, ease: "easeInOut" } }}
        className="relative object-contain drop-shadow-[0_24px_40px_rgba(0,0,0,0.55)]"
        style={{ width: size, height: size }}
      />
      <div aria-hidden className="relative -mt-4 h-6 w-2/3 rounded-[50%] bg-accent/25 blur-xl" />
      <div aria-hidden className="relative -mt-3 h-px w-3/4 bg-gradient-to-r from-transparent via-accent/60 to-transparent" />
    </div>
  );
}

/** Meeting Mode, always on screen: switch, live status and a way into its options. */
export function MeetingDock({ onOpen, className, compact }: { onOpen?(): void; className?: string; compact?: boolean }) {
  if (compact) return <CompactDock onOpen={onOpen} />;
  const t = useT();
  const { s, act } = useApp();
  const m = s.settings.meeting;
  const active = m.enabled && s.meetingActive;
  const status = !m.enabled ? t.meeting_off : active ? t.meeting_active : t.meeting_waiting;
  return (
    <section
      aria-label={t.meeting}
      className={cn(
        "meeting-dock relative flex items-center gap-3 overflow-hidden rounded-2xl border px-4 py-3 transition-colors",
        m.enabled ? "border-accent/50 bg-accent-soft/60" : "border-line bg-card",
        className,
      )}
    >
      {m.enabled && <span aria-hidden className="pointer-events-none absolute -left-10 top-1/2 h-24 w-24 -translate-y-1/2 rounded-full bg-accent/30 blur-2xl" />}
      <span className={cn("relative flex h-10 w-10 shrink-0 items-center justify-center rounded-xl", m.enabled ? "bg-accent text-on-accent shadow-[0_0_20px_-2px_var(--accent)]" : "bg-card-2 text-muted")}>
        <Video width={20} height={20} />
      </span>
      <div className="relative min-w-0 flex-1">
        <div className="font-display text-[15px] font-semibold leading-tight">{t.meeting}</div>
        <div aria-live="polite" className={cn("mt-0.5 flex items-center gap-1.5 truncate text-xs", m.enabled ? "text-ok" : "text-muted")}>
          <Dot className={cn("shrink-0", active && "animate-pulse")} />
          {status}
          {!compact && <span className="text-muted">· {active ? t.music_kept : t.music_normal}</span>}
        </div>
      </div>
      {onOpen && (
        <button onClick={onOpen} className="relative shrink-0 rounded-lg px-2 py-1 text-[13px] font-medium text-accent-text hover:bg-accent-soft">
          {t.customize}
        </button>
      )}
      <Switch className="relative" aria-label={t.meeting} checked={m.enabled} onCheckedChange={(enabled) => act({ type: "meeting", meeting: { ...m, enabled } })} />
    </section>
  );
}

/** Name, listening mode and codec as small tags. */
export function DeviceTags({ device }: { device: Device }) {
  const t = useT();
  const mode = modeName(t, device.soundMode);
  const tag = "inline-flex h-6 items-center rounded-md border border-line-2 bg-card/60 px-2 text-[11px] font-medium tracking-wide text-sub uppercase";
  return (
    <div className="flex flex-wrap items-center gap-1.5">
      <span className={cn(tag, "border-ok/40 text-ok")}><Dot className="mr-1.5" />{t.connected}</span>
      {mode && <span className={tag}>{mode}</span>}
      {device.codec && <span className={tag}>{device.codec}</span>}
      {device.firmware && <span className={tag}>FW {device.firmware}</span>}
    </div>
  );
}

/** True while the window is narrow enough to fold back into today's single column. */
export function useNarrow(below = 760) {
  const [narrow, setNarrow] = useState(() => window.innerWidth < below);
  useEffect(() => {
    const on = () => setNarrow(window.innerWidth < below);
    window.addEventListener("resize", on);
    return () => window.removeEventListener("resize", on);
  }, [below]);
  return narrow;
}

/** The sidebar's Meeting Mode: switch on top, status and a link underneath. */
function CompactDock({ onOpen }: { onOpen?(): void }) {
  const t = useT();
  const { s, act } = useApp();
  const m = s.settings.meeting;
  const active = m.enabled && s.meetingActive;
  return (
    <section aria-label={t.meeting} className={cn("meeting-dock relative flex flex-col gap-2.5 overflow-hidden rounded-2xl border p-3.5", m.enabled ? "border-accent/50 bg-accent-soft/60" : "border-line bg-card")}>
      {m.enabled && <span aria-hidden className="pointer-events-none absolute -left-8 -top-8 h-24 w-24 rounded-full bg-accent/30 blur-2xl" />}
      <div className="relative flex items-center gap-2.5">
        <span className={cn("flex h-8 w-8 shrink-0 items-center justify-center rounded-lg", m.enabled ? "bg-accent text-on-accent shadow-[0_0_18px_-2px_var(--accent)]" : "bg-card-2 text-muted")}><Video width={17} height={17} /></span>
        <span className="flex-1 font-display text-[14px] font-semibold leading-tight">{t.meeting}</span>
        <Switch aria-label={t.meeting} checked={m.enabled} onCheckedChange={(enabled) => act({ type: "meeting", meeting: { ...m, enabled } })} />
      </div>
      <div aria-live="polite" className={cn("relative flex items-start gap-1.5 text-[11.5px] leading-snug", m.enabled ? "text-ok" : "text-muted")}>
        <Dot className={cn("mt-1 shrink-0", active && "animate-pulse")} />
        <span>{!m.enabled ? t.meeting_off : active ? t.meeting_active : t.meeting_waiting}</span>
      </div>
      {onOpen && <button onClick={onOpen} className="relative self-start text-[12px] font-medium text-accent-text hover:underline">{t.customize} →</button>}
    </section>
  );
}
