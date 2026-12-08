import { useEffect, useState } from "react";
import type { Preferences } from "../bridge";
import { Card } from "../components/ui/card";
import { Switch } from "../components/ui/switch";
import { Segmented } from "../components/ui/segmented";
import { Chevron, Logo } from "../components/icons";
import { useT } from "../lib/i18n";
import { useApp } from "../state";

const SOURCE = "https://github.com/thuo-huynh/earmate-for-sony";

export function SettingsPage({ onWelcome }: { onWelcome(): void }) {
  const t = useT();
  const { s, act, backend } = useApp();
  const [version, setVersion] = useState("");
  useEffect(() => void backend.version().then(setVersion, () => {}), [backend]);

  const { welcomed: _w, meeting: _m, ...prefs } = s.settings;
  const set = (patch: Partial<Preferences>) => act({ type: "preferences", ...prefs, ...patch });
  const switches: [keyof Preferences, string, string?][] = [
    ["startWithWindows", t.start_with_windows],
    ["closeToTray", t.close_to_tray],
    ["autoConnect", t.auto_connect],
    ["lowBatteryAlert", t.low_battery],
    ["sendModelOnError", t.send_model],
  ];

  return (
    <div className="flex flex-col gap-4">
      <h1 className="font-display text-[22px] font-semibold">{t.settings}</h1>
      <div className="flex gap-4">
        <div className="flex min-w-0 flex-1 flex-col gap-4">
          <Card className="px-5 py-1.5">
            <div className="flex items-center justify-between gap-4 border-b border-line py-3">
              <span className="font-medium">{t.language}</span>
              <Segmented
                label={t.language}
                value={prefs.language}
                onChange={(language) => set({ language })}
                options={[{ value: "vi", label: "Tiếng Việt" }, { value: "en", label: "English" }]}
              />
            </div>
            <div className="flex items-center justify-between gap-4 py-3">
              <span className="font-medium">{t.appearance}</span>
              <Segmented
                label={t.appearance}
                value={prefs.theme}
                onChange={(theme) => set({ theme })}
                options={[
                  { value: "system", label: t.follow_windows },
                  { value: "light", label: t.light },
                  { value: "dark", label: t.dark },
                ]}
              />
            </div>
          </Card>
          <Card className="px-5 py-1">
            {switches.map(([key, label], i) => (
              <div key={key} className={i < switches.length - 1 ? "flex items-center gap-4 border-b border-line py-3" : "flex items-center gap-4 py-3"}>
                <span className="flex-1 font-medium">{label}</span>
                <Switch aria-label={label} checked={prefs[key] as boolean} onCheckedChange={(v) => set({ [key]: v })} />
              </div>
            ))}
          </Card>
        </div>
        <aside className="flex w-[280px] shrink-0 flex-col gap-3">
          <Card className="flex flex-col gap-2.5 p-5">
            <div className="flex items-center gap-2.5">
              <span className="flex h-9 w-9 items-center justify-center rounded-[11px] bg-accent text-on-accent"><Logo width={20} height={20} /></span>
              <div>
                <div className="font-display text-base font-semibold">Earmate for Sony</div>
                {version && <div className="text-xs text-muted">{t.version} {version}</div>}
              </div>
            </div>
            <p className="text-[13px] leading-relaxed text-sub">{t.about}</p>
            <button className="self-start text-[13px] text-accent-text hover:underline" onClick={() => backend.openUrl(SOURCE)}>
              {t.source_code}
            </button>
          </Card>
          <button
            onClick={onWelcome}
            className="flex items-center justify-between rounded-[14px] border border-line bg-card px-4 py-3 text-[13px] text-sub hover:border-line-2"
          >
            {t.show_welcome}<Chevron />
          </button>
        </aside>
      </div>
    </div>
  );
}
