import { Card } from "../components/ui/card";
import { Switch } from "../components/ui/switch";
import { Select } from "../components/ui/select";
import { Dot } from "../components/device";
import { useT } from "../lib/i18n";
import { cn } from "../lib/cn";
import { useApp } from "../state";
import type { Meeting } from "../bridge";

const NONE = "__windows";

export function MeetingPage() {
  const t = useT();
  const { s, act } = useApp();
  const m = s.settings.meeting;
  const set = (patch: Partial<Meeting>) => act({ type: "meeting", meeting: { ...m, ...patch } });
  const active = m.enabled && s.meetingActive;
  const mic = s.mics.find((x) => x.id === m.meetingMic);
  const status = !m.enabled ? t.meeting_off : active ? t.meeting_active : t.meeting_waiting;
  const options = [
    { value: NONE, label: t.mic_unchanged },
    ...s.mics.map((x) => ({
      value: x.id,
      label: x.isHeadset ? `${x.name} ${t.headset_mic_warn}` : x.suggested ? `${x.name} ★` : x.name,
    })),
  ];
  // A mic that has been unplugged still shows by its id until another is chosen.
  if (m.meetingMic && !mic) options.push({ value: m.meetingMic, label: m.meetingMic });

  return (
    <div className="flex flex-col gap-4">
      <section className="flex items-center gap-6 rounded-[22px] border border-meet-line bg-meet px-[26px] py-6">
        <div className="flex flex-1 flex-col gap-2">
          <h1 className="font-display text-[26px] font-semibold">{t.meeting}</h1>
          <p className="max-w-[560px] text-sm leading-relaxed text-sub">{t.meeting_long}</p>
        </div>
        <Switch big aria-label={t.meeting} checked={m.enabled} onCheckedChange={(enabled) => set({ enabled })} />
      </section>

      <div className="grid grid-cols-3 gap-3">
        <Card className="flex flex-col gap-1.5 rounded-2xl px-[18px] py-4">
          <span className="text-xs text-muted">{t.mic_label}</span>
          <span aria-live="polite" className={cn("flex items-start gap-1.5 text-[13px] font-semibold leading-snug", m.enabled ? "text-ok" : "text-muted")}>
            <Dot className={cn("mt-1.5 shrink-0", active && "animate-pulse")} />{status}
          </span>
        </Card>
        <Card className="flex flex-col gap-1.5 rounded-2xl px-[18px] py-4">
          <span className="text-xs text-muted">{t.music_label}</span>
          <span className="text-[15px] font-semibold">{active ? t.music_kept : t.music_normal}</span>
        </Card>
        <Card className="flex flex-col gap-1.5 rounded-2xl px-[18px] py-4">
          <span className="text-xs text-muted">{t.meeting_mic}</span>
          <span className="text-[15px] font-semibold">{mic?.name ?? t.mic_unchanged}</span>
        </Card>
      </div>

      <Card className="px-5 py-1">
        <div className="flex items-center gap-4 border-b border-line py-3.5">
          <div className="flex-1">
            <div className="font-semibold">{t.auto_on}</div>
            <div className="mt-1 text-xs text-muted">{t.auto_on_desc}</div>
          </div>
          <Switch aria-label={t.auto_on} checked={m.automatic} onCheckedChange={(automatic) => set({ automatic })} />
        </div>
        <div className="flex items-center gap-4 border-b border-line py-3.5">
          <div className="flex-1">
            <div className="font-semibold">{t.keep_volume}</div>
            <div className="mt-1 text-xs text-muted">{t.keep_volume_desc}</div>
          </div>
          <Switch aria-label={t.keep_volume} checked={m.keepVolume} onCheckedChange={(keepVolume) => set({ keepVolume })} />
        </div>
        <div className="flex items-center gap-4 py-3.5">
          <div className="flex-1">
            <label htmlFor="mic" className="font-semibold">{t.meeting_mic}</label>
            <div className="mt-1 text-xs text-muted">{t.meeting_mic_desc}</div>
          </div>
          <Select
            id="mic"
            label={t.meeting_mic}
            value={m.meetingMic ?? NONE}
            onChange={(v) => set({ meetingMic: v === NONE ? null : v })}
            options={options}
            className="w-[300px]"
          />
        </div>
      </Card>
      <div className="flex flex-wrap items-center justify-between gap-2 text-[13px]">
        <span className="text-muted">{t.meeting_apps}</span>
        <button className="text-accent-text hover:underline" onClick={() => act({ type: "openWindowsSettings", page: "sound" })}>
          {t.sound_settings_fallback}
        </button>
      </div>
    </div>
  );
}
