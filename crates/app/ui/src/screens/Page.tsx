// The whole window on one page: the headphones at the top, then every control in cards below.
import * as R from "@radix-ui/react-radio-group";
import { AnimatePresence, motion } from "motion/react";
import { useEffect, useState, type ReactNode } from "react";
import type { Device, Level, Meeting, PowerOffId, Preferences, SoundMode } from "../bridge";
import { Card } from "../components/ui/card";
import { Switch } from "../components/ui/switch";
import { Slider } from "../components/ui/slider";
import { Select } from "../components/ui/select";
import { Segmented } from "../components/ui/segmented";
import { Button } from "../components/ui/button";
import { Dot } from "../components/device";
import { Chevron, Headphones, Refresh, Video } from "../components/icons";
import { useT } from "../lib/i18n";
import { cn } from "../lib/cn";
import { useApp } from "../state";
import { Equalizer } from "./Sound";

const reveal = { initial: { height: 0, opacity: 0 }, animate: { height: "auto", opacity: 1 }, exit: { height: 0, opacity: 0 } };

export function Section({ id, title, aside, children, className }: { id?: string; title: string; aside?: ReactNode; children: ReactNode; className?: string }) {
  return (
    <Card id={id} className={cn("flex scroll-mt-16 flex-col gap-3.5 rounded-[22px] px-5 py-[18px]", className)}>
      <div className="flex items-center justify-between gap-3">
        <h2 className="font-display text-[17px] font-semibold">{title}</h2>
        {aside}
      </div>
      {children}
    </Card>
  );
}

export function Row({ title, sub, children, last }: { title: ReactNode; sub?: string; children: ReactNode; last?: boolean }) {
  return (
    <div className={cn("flex items-center gap-4 py-3", !last && "border-b border-line")}>
      <div className="min-w-0 flex-1">
        <div className="font-medium leading-snug">{title}</div>
        {sub && <div className="mt-0.5 text-xs leading-snug text-muted">{sub}</div>}
      </div>
      {children}
    </div>
  );
}

// ---- Headphones ---------------------------------------------------------------------------

function Chip({ children, label }: { children: ReactNode; label?: string }) {
  return (
    <span
      role={label ? "img" : undefined}
      aria-label={label}
      className="inline-flex h-7 items-center gap-1.5 rounded-full border border-line-2 bg-card/60 px-3 text-xs font-medium text-sub backdrop-blur"
    >
      {children}
    </span>
  );
}

export function BatteryChip({ name, short, level }: { name: string; short: string; level: Level }) {
  const t = useT();
  const pct = level.percent ?? 0;
  const color = level.charging ? "var(--warn)" : pct < 20 ? "#e5484d" : "var(--accent)";
  return (
    <Chip label={`${name} ${level.percent ?? "–"}%${level.charging ? `, ${t.charging}` : ""}`}>
      <span aria-hidden className="relative h-[9px] w-[18px] rounded-[3px] border border-current p-px text-muted">
        <span className="block h-full rounded-[1px]" style={{ width: `${pct}%`, background: color }} />
      </span>
      <span aria-hidden>{short && <span className="text-muted">{short} </span>}{level.percent ?? "–"}%</span>
    </Chip>
  );
}

export function modeName(t: ReturnType<typeof useT>, mode: SoundMode | null) {
  if (!mode) return null;
  return mode.kind === "noiseCancelling" ? t.nc : mode.kind === "ambient" ? t.ambient : t.off;
}

function Hero({ device }: { device: Device }) {
  const t = useT();
  const b = device.battery;
  const levels: [string, string, Level | null][] = [
    [t.headphones, "", b.single], [t.left, t.left_short, b.left], [t.right, t.right_short, b.right], [t.case, t.case, b.case],
  ];
  const mode = modeName(t, device.soundMode);
  return (
    <section aria-label={device.name} className="flex flex-col items-center gap-3 pt-1 pb-2 text-center">
      <motion.img
        key={device.image}
        src={`/devices/${device.image}`}
        alt={device.name}
        draggable={false}
        initial={{ opacity: 0, scale: 0.94 }}
        animate={{ opacity: 1, scale: 1 }}
        transition={{ duration: 0.4, ease: "easeOut" }}
        className="h-[190px] w-[190px] object-contain drop-shadow-[0_18px_30px_rgba(0,0,0,0.35)]"
      />
      <h1 className="font-display text-[28px] font-bold tracking-tight">{device.name}</h1>
      <div className="flex flex-wrap items-center justify-center gap-1.5">
        {levels.map(([label, short, level]) => level && <BatteryChip key={label} name={label} short={short} level={level} />)}
        {device.codec && <Chip>{device.codec}</Chip>}
        {mode && <Chip>{mode}</Chip>}
      </div>
      {!device.verified && <p className="text-xs text-warn">{t.unverified}</p>}
    </section>
  );
}

/** Searching or connecting right now, and the last thing that went wrong. */
export function Connection() {
  const t = useT();
  const { s } = useApp();
  const busy = s.status === "connecting" || s.status === "searching";
  return (
    <>
      {busy && (
        <span aria-live="polite" className="inline-flex items-center gap-1.5 text-xs text-warn">
          <Dot className="animate-pulse" />
          {s.status === "connecting" && s.connectingTo ? `${t.connecting} ${s.connectingTo}` : t.welcome2_searching}
        </span>
      )}
      {s.lastError && <p role="status" className="text-[13px] text-warn">{s.lastError}</p>}
    </>
  );
}

export function NoHeadphones() {
  const t = useT();
  const { act } = useApp();
  const steps = [t.no_device_1, t.no_device_2, t.no_device_3];
  return (
    <section className="flex flex-col items-center gap-3 pt-2 pb-2 text-center">
      <span className="flex h-[150px] w-[150px] items-center justify-center rounded-full border border-line-2 bg-card/60 text-muted">
        <Headphones width={64} height={64} strokeWidth={1.2} />
      </span>
      <h1 className="font-display text-[24px] font-bold tracking-tight">{t.no_device_title}</h1>
      <Connection />
      <ol className="mt-1 flex w-full flex-col gap-2 text-left">
        {steps.map((text, i) => (
          <li key={i} className="flex items-center gap-3 rounded-[14px] border border-line bg-card px-4 py-3 text-[13px]">
            <span aria-hidden className="flex h-6 w-6 shrink-0 items-center justify-center rounded-full bg-accent-soft text-xs font-semibold text-accent-text">{i + 1}</span>
            <span>{text}</span>
          </li>
        ))}
      </ol>
      <p className="px-1 text-xs leading-relaxed text-muted">{t.no_device_note}</p>
      <div className="flex w-full gap-2">
        <Button variant="primary" className="flex-1" onClick={() => act({ type: "retry" })}>{t.retry}</Button>
        <Button className="flex-1" onClick={() => act({ type: "openWindowsSettings", page: "bluetooth" })}>{t.open_bluetooth}</Button>
      </div>
    </section>
  );
}

// ---- Listening --------------------------------------------------------------------------

export function Listening({ device }: { device: Device }) {
  const t = useT();
  const { act } = useApp();
  const mode = device.soundMode;
  const [draft, setDraft] = useState<number | null>(null);
  const modes: { kind: SoundMode["kind"]; title: string; desc: string }[] = [
    { kind: "noiseCancelling", title: t.nc, desc: t.nc_desc },
    { kind: "ambient", title: t.ambient, desc: t.ambient_desc },
    { kind: "off", title: t.off, desc: t.off_desc },
  ];
  const pick = (kind: string) => {
    const next: SoundMode =
      kind === "ambient"
        ? mode?.kind === "ambient" ? mode : { kind: "ambient", level: 10, voice: false }
        : { kind: kind as "noiseCancelling" | "off" };
    act({ type: "soundMode", mode: next });
  };
  const desc = modes.find((m) => m.kind === mode?.kind)?.desc;
  const min = device.protocol === "v1" ? 0 : 1;
  return (
    <>
      <Section title={t.listening}>
        <R.Root
          aria-label={t.how_listen}
          value={mode?.kind ?? ""}
          onValueChange={pick}
          orientation="horizontal"
          className="grid grid-cols-3 rounded-2xl border border-line bg-bg p-1"
        >
          {modes.map((m) => {
            const on = mode?.kind === m.kind;
            return (
              <R.Item
                key={m.kind}
                value={m.kind}
                className={cn(
                  "relative flex min-h-10 items-center justify-center rounded-xl px-1.5 py-2 text-[13px] leading-tight font-medium text-sub transition-colors hover:text-text",
                  on && "font-semibold text-on-accent hover:text-on-accent",
                )}
              >
                {on && (
                  <motion.span
                    layoutId="mode"
                    className="absolute inset-0 rounded-xl bg-accent shadow-[0_4px_18px_-4px_var(--accent)]"
                    transition={{ type: "spring", bounce: 0.18, duration: 0.45 }}
                  />
                )}
                <span className="relative">{m.title}</span>
              </R.Item>
            );
          })}
        </R.Root>
        {desc && <p className="-mt-1 px-1 text-xs text-muted">{desc}</p>}
      </Section>
      <AnimatePresence initial={false}>
        {mode?.kind === "ambient" && (
          <motion.div {...reveal} className="overflow-hidden">
            <Card className="flex flex-col gap-3 rounded-[22px] px-5 py-[18px]">
              <div className="flex items-baseline justify-between">
                <span className="text-sub">{t.ambient_level}</span>
                <span className="font-display text-[26px] font-semibold leading-none text-accent-text tabular-nums">{draft ?? mode.level}</span>
              </div>
              <div>
                <Slider
                  label={t.ambient_level}
                  min={min}
                  max={20}
                  step={1}
                  value={[draft ?? mode.level]}
                  onValueChange={([v]) => setDraft(v)}
                  onValueCommit={([v]) => {
                    setDraft(null);
                    act({ type: "soundMode", mode: { ...mode, level: v } });
                  }}
                />
                <div aria-hidden className="mt-1.5 flex justify-between px-2">
                  {Array.from({ length: 11 }, (_, i) => <span key={i} className="h-[3px] w-[3px] rounded-full bg-line-2" />)}
                </div>
              </div>
              <div className="flex items-center justify-between gap-4 pt-1">
                <span className="font-medium">{t.voice_focus}</span>
                <Switch aria-label={t.voice_focus} checked={mode.voice} onCheckedChange={(voice) => act({ type: "soundMode", mode: { ...mode, voice } })} />
              </div>
            </Card>
          </motion.div>
        )}
      </AnimatePresence>
    </>
  );
}

// ---- Meeting Mode -------------------------------------------------------------------------

const NONE = "__windows";

export function MeetingSection() {
  const t = useT();
  const { s, act } = useApp();
  const [open, setOpen] = useState(false);
  const m = s.settings.meeting;
  const set = (patch: Partial<Meeting>) => act({ type: "meeting", meeting: { ...m, ...patch } });
  const active = m.enabled && s.meetingActive;
  const status = !m.enabled ? t.meeting_off : active ? t.meeting_active : t.meeting_waiting;
  const options = [
    { value: NONE, label: t.mic_unchanged },
    ...s.mics.map((x) => ({
      value: x.id,
      label: x.isHeadset ? `${x.name} ${t.headset_mic_warn}` : x.suggested ? `${x.name} ★` : x.name,
    })),
  ];
  // A mic that has been unplugged still shows by its id until another is chosen.
  if (m.meetingMic && !s.mics.some((x) => x.id === m.meetingMic)) options.push({ value: m.meetingMic, label: m.meetingMic });

  return (
    <section id="meeting" className="flex scroll-mt-16 flex-col rounded-[22px] border border-meet-line bg-meet px-5 py-[18px]">
      <div className="flex items-start gap-3.5">
        <span className="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-accent-soft text-accent-text"><Video width={20} height={20} /></span>
        <div className="flex min-w-0 flex-1 flex-col gap-1">
          <h2 className="font-display text-[17px] font-semibold">{t.meeting}</h2>
          <p className="text-[13px] leading-snug text-sub">{t.meeting_desc}</p>
        </div>
        <Switch aria-label={t.meeting} checked={m.enabled} onCheckedChange={(enabled) => set({ enabled })} />
      </div>
      <div className="mt-3 flex items-center justify-between gap-3 pl-[54px]">
        <div aria-live="polite" className="flex min-w-0 flex-col gap-1 text-xs">
          <span className={cn("flex items-center gap-1.5", m.enabled ? "text-ok" : "text-muted")}>
            <Dot className={cn("shrink-0", active && "animate-pulse")} />{status}
          </span>
          <span className="text-muted">{`${t.music_label}: ${active ? t.music_kept : t.music_normal}`}</span>
        </div>
        <button
          aria-expanded={open}
          onClick={() => setOpen(!open)}
          className="flex shrink-0 items-center gap-1 rounded-lg px-2 py-1 text-[13px] font-medium text-accent-text hover:bg-accent-soft"
        >
          {t.customize}
          <Chevron className={cn("transition-transform", open ? "-rotate-90" : "rotate-90")} />
        </button>
      </div>
      <AnimatePresence initial={false}>
        {open && (
          <motion.div {...reveal} className="overflow-hidden">
            <div className="mt-3 rounded-2xl border border-line bg-card px-4">
              <Row title={t.auto_on} sub={t.auto_on_desc}>
                <Switch aria-label={t.auto_on} checked={m.automatic} onCheckedChange={(automatic) => set({ automatic })} />
              </Row>
              <Row title={t.keep_volume} sub={t.keep_volume_desc}>
                <Switch aria-label={t.keep_volume} checked={m.keepVolume} onCheckedChange={(keepVolume) => set({ keepVolume })} />
              </Row>
              {s.headsetMic !== null && (
                <Row title={t.headset_mic_on} sub={t.headset_mic_on_desc}>
                  <Switch aria-label={t.headset_mic_on} checked={s.headsetMic} onCheckedChange={(on) => act({ type: "headsetMic", on })} />
                </Row>
              )}
              <div className="flex flex-col gap-2 py-3">
                <div>
                  <label htmlFor="mic" className="font-medium">{t.meeting_mic}</label>
                  <div className="mt-0.5 text-xs text-muted">{t.meeting_mic_desc}</div>
                </div>
                <Select
                  id="mic"
                  label={t.meeting_mic}
                  value={m.meetingMic ?? NONE}
                  onChange={(v) => set({ meetingMic: v === NONE ? null : v })}
                  options={options}
                  className="w-full"
                />
              </div>
            </div>
            <p className="mt-3 text-xs leading-relaxed text-muted">
              {t.meeting_apps}{" "}
              <button className="text-accent-text hover:underline" onClick={() => act({ type: "openWindowsSettings", page: "sound" })}>
                {t.sound_settings_fallback}
              </button>
            </p>
          </motion.div>
        )}
      </AnimatePresence>
    </section>
  );
}

// ---- More features ------------------------------------------------------------------------

export function Extras({ device: d }: { device: Device }) {
  const t = useT();
  const { act } = useApp();
  const powerOff: [PowerOffId, string][] = [
    ["never", t.apo_never], ["5min", t.apo_5], ["30min", t.apo_30], ["1h", t.apo_60], ["3h", t.apo_180], ["takenOff", t.apo_off_ear],
  ];
  const rows: ReactNode[] = [];
  const toggle = (key: string, value: boolean | null, title: string, tech: string, on: (v: boolean) => void) =>
    value !== null && rows.push(
      <Row key={key} title={title} sub={tech}>
        <Switch aria-label={title} checked={value} onCheckedChange={on} />
      </Row>,
    );
  toggle("dsee", d.dsee, t.dsee, "DSEE", (on) => act({ type: "dsee", on }));
  toggle("stc", d.speakToChat, t.stc, "Speak-to-Chat", (on) => act({ type: "speakToChat", on }));
  toggle("adaptive", d.adaptiveVolume, t.adaptive, "Adaptive Volume", (on) => act({ type: "adaptiveVolume", on }));
  if (d.autoPowerOff !== null)
    rows.push(
      <Row key="apo" title={<label htmlFor="apo">{t.apo}</label>}>
        <Select
          id="apo"
          label={t.apo}
          value={d.autoPowerOff}
          onChange={(v) => act({ type: "autoPowerOff", value: v as PowerOffId })}
          options={powerOff.map(([value, label]) => ({ value, label }))}
          className="w-40"
        />
      </Row>,
    );
  if (!rows.length) return null;
  return (
    <Section title={t.extras} aside={<span className="text-xs text-muted">{t.sound_saved_on_device}</span>} className="gap-0 pb-1.5">
      <div className="[&>div:last-child]:border-b-0">{rows}</div>
    </Section>
  );
}

// ---- Devices ------------------------------------------------------------------------------

export function Devices() {
  const t = useT();
  const { s, act } = useApp();
  const d = s.device;
  const others = s.paired.filter((p) => !p.connected);
  const info = d
    ? ([d.firmware && [t.firmware, d.firmware], d.codec && [t.codec, d.codec], [t.protocol, d.protocol]].filter(Boolean) as [string, string][])
    : [];
  const label = "px-0.5 pt-1 text-[11px] font-semibold tracking-[0.08em] text-muted uppercase";
  return (
    <Section
      id="devices"
      title={t.devices}
      aside={
        <button aria-label={t.search_again} title={t.search_again} onClick={() => act({ type: "retry" })} className="flex h-8 w-8 items-center justify-center rounded-full text-muted hover:bg-card-2 hover:text-text">
          <Refresh />
        </button>
      }
    >
      {d && <Connection />}
      {d && (
        <>
          <div className={label}>{t.connected}</div>
          <div className="flex items-center gap-3">
            <span className="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-accent-soft text-accent-text"><Headphones width={20} height={20} /></span>
            <div className="min-w-0 flex-1">
              <div className="font-medium">{d.name}</div>
              <div className="flex items-center gap-1.5 text-xs text-ok"><Dot />{t.connected}</div>
            </div>
          </div>
          {info.length > 0 && (
            <div className="flex flex-wrap gap-x-5 gap-y-1 pl-[52px] text-xs text-muted">
              {info.map(([k, v]) => <span key={k}>{k} <b className="font-medium text-sub">{v}</b></span>)}
            </div>
          )}
        </>
      )}
      {others.length > 0 && (
        <>
          <div className={label}>{t.paired}</div>
          {others.map((p) => (
            <div key={p.id} className="flex items-center gap-3">
              <span className="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-card-2 text-muted"><Headphones width={20} height={20} /></span>
              <span className="min-w-0 flex-1 font-medium">{p.name}</span>
              <Button size="sm" aria-label={`${t.connect} ${p.name}`} onClick={() => act({ type: "connect", id: p.id })}>{t.connect}</Button>
            </div>
          ))}
        </>
      )}
      <button
        onClick={() => act({ type: "openWindowsSettings", page: "bluetooth" })}
        className="mt-1 flex items-center justify-between rounded-[14px] border border-line px-4 py-2.5 text-[13px] text-sub hover:border-line-2 hover:text-text"
      >
        {t.open_bluetooth}<Chevron />
      </button>
    </Section>
  );
}

// ---- The app itself -----------------------------------------------------------------------

export function AppSettings() {
  const t = useT();
  const { s, act } = useApp();
  const { welcomed: _w, meeting: _m, widget: _wd, ...prefs } = s.settings;
  const set = (patch: Partial<Preferences>) => act({ type: "preferences", ...prefs, ...patch });
  const switches: [keyof Preferences, string][] = [
    ["startWithWindows", t.start_with_windows],
    ["closeToTray", t.close_to_tray],
    ["autoConnect", t.auto_connect],
    ["lowBatteryAlert", t.low_battery],
  ];
  return (
    <Section id="app" title={t.settings} className="gap-0">
      <div className="flex flex-col gap-2 border-b border-line py-3">
        <span className="font-medium">{t.language}</span>
        <Segmented label={t.language} value={prefs.language} onChange={(language) => set({ language })}
          options={[{ value: "vi", label: "Tiếng Việt" }, { value: "en", label: "English" }]} />
      </div>
      <div className="flex flex-col gap-2 border-b border-line py-3">
        <span className="font-medium">{t.appearance}</span>
        <Segmented label={t.appearance} value={prefs.theme} onChange={(theme) => set({ theme })}
          options={[{ value: "system", label: t.follow_windows }, { value: "light", label: t.light }, { value: "dark", label: t.dark }]} />
      </div>
      <WidgetSettings />
      {switches.map(([key, label], i) => (
        <Row key={key} title={label} last={i === switches.length - 1}>
          <Switch aria-label={label} checked={prefs[key] as boolean} onCheckedChange={(v) => set({ [key]: v })} />
        </Row>
      ))}
    </Section>
  );
}

function WidgetSettings() {
  const t = useT();
  const { s, act } = useApp();
  const w = s.settings.widget;
  const set = (patch: Partial<typeof w>) => act({ type: "widget", widget: { ...w, ...patch } });
  const fellBack = w.enabled && w.placement === "taskbar" && s.widgetForm !== null && s.widgetForm !== "taskbar";
  return (
    <div className="flex flex-col gap-2 border-b border-line py-3">
      <div className="flex items-center gap-4">
        <div className="min-w-0 flex-1">
          <div className="font-medium leading-snug">{t.widget}</div>
          <div className="mt-0.5 text-xs leading-snug text-muted">{t.widget_desc}</div>
        </div>
        <Switch aria-label={t.widget} checked={w.enabled} onCheckedChange={(enabled) => set({ enabled })} />
      </div>
      <AnimatePresence initial={false}>
        {w.enabled && (
          <motion.div {...reveal} className="flex flex-col gap-2 overflow-hidden">
            <span className="text-[13px] text-sub">{t.widget_where}</span>
            <Segmented label={t.widget_where} value={w.placement} onChange={(placement) => set({ placement })}
              options={[{ value: "desktop", label: t.widget_desktop }, { value: "taskbar", label: t.widget_taskbar }]} />
            {fellBack && <p role="status" className="text-xs leading-snug text-warn">{t.widget_taskbar_fallback}</p>}
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  );
}

export function Footer() {
  const t = useT();
  const { backend } = useApp();
  const [version, setVersion] = useState("");
  useEffect(() => void backend.version().then(setVersion, () => {}), [backend]);
  return (
    <footer className="flex flex-col items-center gap-1 pt-2 text-center text-xs text-muted">
      <span>Earmate for Sony{version && ` · ${t.version} ${version}`}</span>
      <span className="max-w-[340px] leading-relaxed">{t.about}</span>
    </footer>
  );
}

export function Page() {
  const { s } = useApp();
  const d = s.device;
  return (
    <div className="mx-auto flex w-full max-w-[460px] flex-col gap-3">
      {d ? <Hero device={d} /> : <NoHeadphones />}
      {d && <Listening device={d} />}
      <MeetingSection />
      {d?.eq && <Equalizer device={d} />}
      {d && <Extras device={d} />}
      <Devices />
      <AppSettings />
      <Footer />
    </div>
  );
}
