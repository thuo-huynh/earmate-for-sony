import { Card } from "../components/ui/card";
import { Button } from "../components/ui/button";
import { Dot } from "../components/device";
import { Headphones } from "../components/icons";
import { useT } from "../lib/i18n";
import { useApp } from "../state";

/** No headphones connected, or the user is picking another pair. */
export function NoDevice({ choosing }: { choosing?: boolean }) {
  const t = useT();
  const { s, act, go } = useApp();
  const busy = s.status === "connecting" || s.status === "searching";
  const steps = [t.no_device_1, t.no_device_2, t.no_device_3];
  return (
    <div className="flex min-h-full items-center justify-center">
      <div className="flex w-[640px] flex-col gap-5">
        <div className="flex items-center gap-4">
          <span className="flex h-16 w-16 shrink-0 items-center justify-center rounded-[20px] border border-line-2 bg-card-2 text-muted">
            <Headphones width={30} height={30} />
          </span>
          <div>
            <h1 className="font-display text-[28px] font-semibold">{choosing ? t.choose_device : t.no_device_title}</h1>
            {busy && (
              <span aria-live="polite" className="mt-1.5 inline-flex items-center gap-1.5 text-xs text-warn">
                <Dot className="animate-pulse" />
                {s.status === "connecting" && s.connectingTo ? `${t.connecting} ${s.connectingTo}` : t.welcome2_searching}
              </span>
            )}
          </div>
        </div>
        {s.lastError && <p role="status" className="text-[13px] text-warn">{s.lastError}</p>}
        {!choosing && (
          <ol className="flex flex-col gap-2.5">
            {steps.map((text, i) => (
              <li key={i} className="flex items-center gap-3.5 rounded-[14px] border border-line bg-card px-[18px] py-3.5">
                <span aria-hidden className="flex h-7 w-7 shrink-0 items-center justify-center rounded-full bg-accent-soft text-[13px] font-semibold text-accent-text">{i + 1}</span>
                <span>{text}</span>
              </li>
            ))}
          </ol>
        )}
        <div className="flex gap-2.5">
          <Button variant="primary" onClick={() => act({ type: "retry" })}>{t.retry}</Button>
          <Button onClick={() => act({ type: "openWindowsSettings", page: "bluetooth" })}>{t.open_bluetooth}</Button>
        </div>
        {s.paired.length > 0 && (
          <Card className="flex flex-col gap-2.5 rounded-2xl px-[18px] py-4">
            {!choosing && <span className="text-xs text-muted">{t.choose_device}</span>}
            <div className="flex flex-wrap gap-2.5">
              {s.paired.map((p) => (
                <Button
                  key={p.id}
                  size="sm"
                  aria-current={s.device?.name === p.name ? "true" : undefined}
                  onClick={() => {
                    act({ type: "connect", id: p.id });
                    go("home");
                  }}
                >
                  {p.connected && <Dot className="text-ok" />}{p.name}
                </Button>
              ))}
            </div>
          </Card>
        )}
        <p className="text-xs leading-relaxed text-muted">{t.no_device_note}</p>
      </div>
    </div>
  );
}
