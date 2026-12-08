import * as R from "@radix-ui/react-radio-group";
import * as S from "@radix-ui/react-slider";
import { useState } from "react";
import type { Bands, Device, EqPresetId, PowerOffId } from "../bridge";
import { Card } from "../components/ui/card";
import { Switch } from "../components/ui/switch";
import { Select } from "../components/ui/select";
import { bandY, clampBand, curve } from "../lib/eq";
import { useT, type T } from "../lib/i18n";
import { cn } from "../lib/cn";
import { useApp } from "../state";

const PRESETS: [EqPresetId, keyof T][] = [
  ["off", "eq_off"], ["bright", "eq_bright"], ["bassBoost", "eq_bass"], ["vocal", "eq_vocal"],
  ["mellow", "eq_mellow"], ["relaxed", "eq_relaxed"], ["excited", "eq_excited"],
  ["trebleBoost", "eq_treble"], ["speech", "eq_speech"], ["manual", "eq_manual"],
];

export function presetLabel(t: T, id: EqPresetId | null) {
  const key = PRESETS.find(([p]) => p === id)?.[1];
  return key ? t[key] : "–";
}

const HEIGHT = 150;

function Equalizer({ device }: { device: Device }) {
  const t = useT();
  const { act } = useApp();
  const eq = device.eq!;
  const [draft, setDraft] = useState<Bands | null>(null);
  const bands = draft ?? eq.bands;
  const names = t.band_names.split("|");
  const c = bands ? curve(bands, 600, HEIGHT) : null;
  // As on the headphones' own app, the bands move only in your own curve ("Mine").
  const editable = eq.preset === "manual";

  return (
    <Card className="flex flex-col gap-3.5 rounded-[20px] px-[22px] py-5">
      <div className="flex items-baseline justify-between">
        <h2 id="eq" className="text-base font-semibold">
          {t.eq} <span className="ml-1.5 text-xs font-normal text-muted">{t.eq_tech}</span>
        </h2>
        <button className="py-1.5 text-[13px] text-accent-text hover:underline" onClick={() => act({ type: "eqPreset", preset: "off" })}>
          {t.reset}
        </button>
      </div>
      <R.Root
        aria-label={t.eq}
        value={eq.preset ?? ""}
        onValueChange={(v) => act({ type: "eqPreset", preset: v as EqPresetId })}
        orientation="horizontal"
        className="flex flex-wrap gap-2"
      >
        {PRESETS.map(([id, key]) => (
          <R.Item
            key={id}
            value={id}
            className={cn(
              "h-[34px] rounded-full border border-line-2 bg-card-2 px-3.5 text-[13px] text-sub transition-colors hover:border-muted",
              "data-[state=checked]:border-accent data-[state=checked]:bg-accent data-[state=checked]:font-semibold data-[state=checked]:text-on-accent",
            )}
          >
            {t[key]}
          </R.Item>
        ))}
      </R.Root>
      {c && bands && (
        <>
          <div className="relative mx-3 mt-1.5" style={{ height: HEIGHT }}>
            <svg width="100%" height={HEIGHT} viewBox={`0 0 600 ${HEIGHT}`} preserveAspectRatio="none" aria-hidden className="absolute inset-0">
              <line x1="0" x2="600" y1={HEIGHT / 2} y2={HEIGHT / 2} stroke="var(--line-2)" strokeDasharray="4 4" vectorEffect="non-scaling-stroke" />
              <path d={c.area} fill="var(--accent)" fillOpacity="0.16" />
              <path d={c.line} fill="none" stroke="var(--accent)" strokeWidth="2.5" vectorEffect="non-scaling-stroke" />
            </svg>
            {/* Each dot is a slider: drag it, or focus it and use the arrow keys. */}
            {bands.map((v, i) => (
              <S.Root
                disabled={!editable}
                key={i}
                orientation="vertical"
                min={-10}
                max={10}
                step={1}
                value={[v]}
                onValueChange={([nv]) => {
                  const next = [...bands] as Bands;
                  next[i] = clampBand(nv);
                  setDraft(next);
                }}
                onValueCommit={([nv]) => {
                  const next = [...bands] as Bands;
                  next[i] = clampBand(nv);
                  act({ type: "eqBands", bands: next });
                  setDraft(null);
                }}
                className="absolute top-0 flex w-6 -translate-x-1/2 touch-none select-none justify-center"
                style={{ left: `${((i + 0.5) / 6) * 100}%`, height: HEIGHT, paddingTop: bandY(10, HEIGHT) - 7, paddingBottom: HEIGHT - bandY(-10, HEIGHT) - 7 }}
              >
                <S.Track className="relative w-full grow"><S.Range className="absolute" /></S.Track>
                <S.Thumb
                  aria-label={names[i]}
                  className="block h-3.5 w-3.5 rounded-full border-[2.5px] border-accent-text bg-bg data-[disabled]:border-muted [&:not([data-disabled])]:cursor-grab"
                />
              </S.Root>
            ))}
          </div>
          <div className="grid grid-cols-6 text-center text-xs text-muted">
            {names.map((n) => <span key={n}>{n}</span>)}
          </div>
        </>
      )}
    </Card>
  );
}

function ToggleRow({ title, tech, value, onChange }: { title: string; tech: string; value: boolean; onChange(v: boolean): void }) {
  return (
    <Card className="flex items-center gap-3.5 rounded-2xl px-[18px] py-3.5">
      <div className="flex-1">
        <div className="font-semibold">{title}</div>
        <div className="mt-0.5 text-xs text-muted">{tech}</div>
      </div>
      <Switch aria-label={title} checked={value} onCheckedChange={onChange} />
    </Card>
  );
}

export function Sound() {
  const t = useT();
  const { s, act } = useApp();
  const d = s.device!;
  const powerOff: [PowerOffId, string][] = [
    ["never", t.apo_never], ["5min", t.apo_5], ["30min", t.apo_30], ["1h", t.apo_60], ["3h", t.apo_180], ["takenOff", t.apo_off_ear],
  ];
  const info = [
    d.firmware && [t.firmware, d.firmware],
    d.codec && [t.codec, d.codec],
    [t.protocol, d.protocol],
  ].filter(Boolean) as [string, string][];

  return (
    <div className="flex flex-col gap-4">
      <div className="flex items-baseline justify-between">
        <h1 className="font-display text-[22px] font-semibold">{t.nav_sound}</h1>
        <span className="text-xs text-muted">{d.name} · {t.sound_saved_on_device}</span>
      </div>
      {d.eq && <Equalizer device={d} />}
      <div className="grid grid-cols-2 gap-3">
        {d.dsee !== null && <ToggleRow title={t.dsee} tech="DSEE" value={d.dsee} onChange={(on) => act({ type: "dsee", on })} />}
        {d.speakToChat !== null && <ToggleRow title={t.stc} tech="Speak-to-Chat" value={d.speakToChat} onChange={(on) => act({ type: "speakToChat", on })} />}
        {d.adaptiveVolume !== null && <ToggleRow title={t.adaptive} tech="Adaptive Volume" value={d.adaptiveVolume} onChange={(on) => act({ type: "adaptiveVolume", on })} />}
        {d.autoPowerOff !== null && (
          <Card className="flex items-center gap-3.5 rounded-2xl px-[18px] py-3.5">
            <label htmlFor="apo" className="flex-1 font-semibold">{t.apo}</label>
            <Select
              id="apo"
              label={t.apo}
              value={d.autoPowerOff}
              onChange={(v) => act({ type: "autoPowerOff", value: v as PowerOffId })}
              options={powerOff.map(([value, label]) => ({ value, label }))}
              className="w-48"
            />
          </Card>
        )}
      </div>
      <div className="flex flex-wrap gap-7 rounded-[14px] border border-line px-[18px] py-3 text-xs text-muted">
        <span>{t.device_info}</span>
        {info.map(([k, v]) => <span key={k}>{k} <b className="font-medium text-sub">{v}</b></span>)}
      </div>
    </div>
  );
}
