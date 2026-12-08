import * as R from "@radix-ui/react-radio-group";
import { AnimatePresence, motion } from "motion/react";
import { useState } from "react";
import type { Device, SoundMode } from "../bridge";
import { Card } from "../components/ui/card";
import { Switch } from "../components/ui/switch";
import { Slider } from "../components/ui/slider";
import { Battery, DevicePicture, Dot } from "../components/device";
import { Chevron, Video } from "../components/icons";
import { curve } from "../lib/eq";
import { useT } from "../lib/i18n";
import { cn } from "../lib/cn";
import { useApp } from "../state";
import { presetLabel } from "./Sound";

type ModeKind = SoundMode["kind"];

function DeviceCard({ device }: { device: Device }) {
  const t = useT();
  const { go } = useApp();
  return (
    <section aria-label={device.name} className="flex w-[300px] shrink-0 flex-col gap-4">
      <Card className="flex flex-col items-center gap-3 rounded-[20px] p-[22px]">
        <DevicePicture device={device} />
        <h1 className="mt-1.5 font-display text-[26px] font-semibold tracking-tight">{device.name}</h1>
        <div className="flex flex-wrap items-center justify-center gap-2">
          <span className="inline-flex items-center gap-1.5 rounded-full bg-ok-soft px-2.5 py-1 text-xs font-semibold text-ok">
            <Dot />{t.connected}
          </span>
          {device.codec && (
            <span className="rounded-full bg-card-2 px-2.5 py-1 text-xs text-sub">{device.codec}</span>
          )}
        </div>
        {!device.verified && <p className="text-center text-xs text-warn">{t.unverified}</p>}
        <div className="my-1.5 h-px w-full bg-line" />
        <Battery device={device} />
      </Card>
      <button
        onClick={() => go("devices")}
        className="flex items-center justify-between rounded-[14px] border border-line bg-card px-4 py-3 text-[13px] text-sub hover:border-line-2"
      >
        {t.switch_device}<Chevron />
      </button>
    </section>
  );
}

function SoundModes({ device }: { device: Device }) {
  const t = useT();
  const { act } = useApp();
  const mode = device.soundMode;
  const [draft, setDraft] = useState<number | null>(null);
  const modes: { kind: ModeKind; title: string; desc: string; tech: string }[] = [
    { kind: "noiseCancelling", title: t.nc, desc: t.nc_desc, tech: "Noise Cancelling" },
    { kind: "ambient", title: t.ambient, desc: t.ambient_desc, tech: "Ambient Sound" },
    { kind: "off", title: t.off, desc: t.off_desc, tech: t.off },
  ];
  const pick = (kind: string) => {
    const next: SoundMode =
      kind === "ambient"
        ? mode?.kind === "ambient" ? mode : { kind: "ambient", level: 10, voice: false }
        : { kind: kind as "noiseCancelling" | "off" };
    act({ type: "soundMode", mode: next });
  };
  return (
    <>
      <R.Root
        aria-label={t.how_listen}
        value={mode?.kind ?? ""}
        onValueChange={pick}
        orientation="horizontal"
        className="grid grid-cols-3 gap-3"
      >
        {modes.map((m) => {
          const on = mode?.kind === m.kind;
          return (
            <R.Item
              key={m.kind}
              value={m.kind}
              className={cn(
                "relative flex h-32 flex-col items-start gap-1.5 overflow-hidden rounded-2xl border border-line bg-card p-4 text-left transition-colors hover:border-line-2",
                on && "border-accent",
              )}
            >
              {on && (
                <motion.span layoutId="mode" className="absolute inset-0 bg-accent-soft" transition={{ type: "spring", bounce: 0.15, duration: 0.45 }} />
              )}
              <span className="relative flex w-full items-start justify-between gap-2">
                <span className="min-w-0 text-[15px] font-semibold">{m.title}</span>
                {on && <span className="mt-0.5 shrink-0 whitespace-nowrap text-[11px] font-semibold text-accent-text">{t.in_use}</span>}
              </span>
              <span className="relative text-[13px] leading-snug text-sub">{m.desc}</span>
              <span className="relative mt-auto text-[11px] text-muted">{m.tech}</span>
            </R.Item>
          );
        })}
      </R.Root>
      <AnimatePresence initial={false}>
        {mode?.kind === "ambient" && (
          <motion.div initial={{ height: 0, opacity: 0 }} animate={{ height: "auto", opacity: 1 }} exit={{ height: 0, opacity: 0 }} className="overflow-hidden">
            <Card className="flex items-center gap-4 rounded-[14px] px-[18px] py-3">
              <span className="text-xs text-muted">{t.less}</span>
              <Slider
                label={t.ambient}
                min={device.protocol === "v1" ? 0 : 1}
                max={20}
                step={1}
                value={[draft ?? mode.level]}
                onValueChange={([v]) => setDraft(v)}
                onValueCommit={([v]) => {
                  setDraft(null);
                  act({ type: "soundMode", mode: { ...mode, level: v } });
                }}
              />
              <span className="text-xs text-muted">{t.more_word}</span>
              <label className="flex items-center gap-2 whitespace-nowrap text-[13px] text-sub">
                <Switch
                  checked={mode.voice}
                  onCheckedChange={(voice) => act({ type: "soundMode", mode: { ...mode, voice } })}
                  className="h-6 w-10 [&>span]:h-[18px] [&>span]:w-[18px] [&>span[data-state=checked]]:translate-x-[19px]"
                />
                {t.voice_focus}
              </label>
            </Card>
          </motion.div>
        )}
      </AnimatePresence>
    </>
  );
}

export function MeetingCard() {
  const t = useT();
  const { s, act, go } = useApp();
  const m = s.settings.meeting;
  const status = !m.enabled ? t.meeting_off : s.meetingActive ? t.meeting_active : t.meeting_waiting;
  return (
    <div className="flex items-center gap-[18px] rounded-[18px] border border-meet-line bg-meet px-5 py-[18px]">
      <span className="flex h-11 w-11 shrink-0 items-center justify-center rounded-xl bg-accent-soft text-accent-text"><Video /></span>
      <div className="flex min-w-0 flex-1 flex-col gap-1">
        <span className="text-[15px] font-semibold">{t.meeting}</span>
        <span className="text-[13px] leading-snug text-sub">{t.meeting_desc}</span>
        <span className={cn("mt-0.5 flex items-center gap-1.5 text-xs", m.enabled ? "text-ok" : "text-muted")} aria-live="polite">
          <Dot className={cn(s.meetingActive && "animate-pulse")} />{status}
        </span>
      </div>
      <Switch aria-label={t.meeting} checked={m.enabled} onCheckedChange={(enabled) => act({ type: "meeting", meeting: { ...m, enabled } })} />
      <button onClick={() => go("meeting")} className="whitespace-nowrap rounded-[10px] bg-accent-soft px-3.5 py-2 text-[13px] font-medium text-accent-text hover:brightness-110">
        {t.customize}
      </button>
    </div>
  );
}

function QuickTiles({ device }: { device: Device }) {
  const t = useT();
  const { act, go } = useApp();
  const tiles = [];
  if (device.eq) {
    const bands = device.eq.bands ?? [0, 0, 0, 0, 0, 0];
    const c = curve(bands, 160, 34);
    tiles.push(
      <button key="eq" onClick={() => go("sound")} className="flex flex-col gap-1.5 rounded-2xl border border-line bg-card px-4 py-3.5 text-left hover:border-line-2">
        <span className="text-xs text-muted">{t.eq}</span>
        <span className="text-[15px] font-semibold">{presetLabel(t, device.eq.preset)}</span>
        <svg width="100%" height="34" viewBox="0 0 160 34" preserveAspectRatio="none" aria-hidden>
          <path d={c.area} fill="var(--accent)" fillOpacity="0.15" />
          <path d={c.line} fill="none" stroke="var(--accent)" strokeWidth="2" vectorEffect="non-scaling-stroke" />
        </svg>
      </button>,
    );
  }
  const toggle = (key: string, value: boolean | null, title: string, tech: string, on: (v: boolean) => void) =>
    value !== null &&
    tiles.push(
      <div key={key} className="flex flex-col gap-1.5 rounded-2xl border border-line bg-card px-4 py-3.5">
        <span className="text-xs text-muted">{tech}</span>
        <span className="text-[15px] font-semibold leading-snug">{title}</span>
        <span className="mt-auto flex items-center justify-between">
          <span className={cn("text-xs", value ? "text-ok" : "text-muted")}>{value ? t.on_word : t.off_word}</span>
          <Switch aria-label={title} checked={value} onCheckedChange={on} />
        </span>
      </div>,
    );
  toggle("dsee", device.dsee, t.dsee, "DSEE", (on) => act({ type: "dsee", on }));
  toggle("stc", device.speakToChat, t.stc, "Speak-to-Chat", (on) => act({ type: "speakToChat", on }));
  if (!tiles.length) return null;
  return <div className="grid grid-cols-3 gap-3">{tiles.slice(0, 3)}</div>;
}

export function Home() {
  const t = useT();
  const { s, go } = useApp();
  const device = s.device!;
  return (
    <div className="flex gap-5">
      <DeviceCard device={device} />
      <section className="flex min-w-0 flex-1 flex-col gap-4">
        <h2 className="font-display text-xl font-semibold">{t.how_listen}</h2>
        <SoundModes device={device} />
        <MeetingCard />
        <QuickTiles device={device} />
        <button onClick={() => go("sound")} className="self-start text-[13px] text-accent-text hover:underline">
          {t.more_settings} · {t.more_settings_desc} ›
        </button>
      </section>
    </div>
  );
}
