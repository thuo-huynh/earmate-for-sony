import * as R from "@radix-ui/react-radio-group";
import { motion } from "motion/react";
import { useState, type ReactNode } from "react";
import { Button } from "../components/ui/button";
import { DevicePicture, Dot } from "../components/device";
import { useT } from "../lib/i18n";
import { cn } from "../lib/cn";
import { useApp } from "../state";
import { MinimizeButton, TitleBar } from "./Shell";

/** `aside`: the design prototypes put the headphones on a stage to the left of the steps. */
export function Welcome({ aside }: { aside?: ReactNode } = {}) {
  const t = useT();
  const { s, act } = useApp();
  const [step, setStep] = useState(1);
  const [meeting, setMeeting] = useState(s.settings.meeting.enabled ? "yes" : "no");
  const [widget, setWidget] = useState(s.settings.widget.enabled ? "yes" : "no");
  const last = 4;
  const choice = (value: string, title: string, sub: string) => (
    <R.Item
      value={value}
      className={cn(
        "flex flex-col gap-1.5 rounded-2xl border border-line bg-card p-[18px] text-left hover:border-line-2",
        "data-[state=checked]:border-accent data-[state=checked]:bg-accent-soft",
      )}
    >
      <span className="text-[15px] font-semibold">{title}</span>
      <span className="text-xs text-muted">{sub}</span>
    </R.Item>
  );

  const steps = (
    <div className="flex h-full min-w-0 flex-1 flex-col">
      <TitleBar><MinimizeButton /></TitleBar>
      <main className="flex flex-1 items-center justify-center p-6">
        <div className="flex w-full max-w-[620px] flex-col gap-[22px]">
          <div className="flex items-center gap-2.5">
            {[1, 2, 3, 4].map((i) => (
              <motion.span
                key={i}
                aria-hidden
                animate={{ width: i === step ? 28 : 6 }}
                className={cn("h-1.5 rounded-full", i <= step ? "bg-accent" : "bg-line-2")}
              />
            ))}
            <span className="ml-2 text-xs text-muted">{t.step} {step}/{last}</span>
          </div>
          <motion.div key={step} initial={{ opacity: 0, x: 16 }} animate={{ opacity: 1, x: 0 }} transition={{ duration: 0.25 }}>
            {step === 1 && (
              <div className="flex flex-col gap-3.5">
                <h1 className="font-display text-[32px] font-semibold leading-tight">{t.welcome1_title}</h1>
                <p className="text-[15px] leading-relaxed text-sub">{t.welcome1_body}</p>
                <button className="self-start text-sm text-accent-text hover:underline" onClick={() => act({ type: "openWindowsSettings", page: "bluetooth" })}>
                  {t.open_bluetooth}
                </button>
                <p className="mt-1.5 text-[13px] text-muted">{t.welcome1_hint}</p>
              </div>
            )}
            {step === 2 && (
              <div className="flex items-center gap-6 rounded-[20px] border border-line bg-card p-[22px]">
                {s.device ? (
                  <>
                    <DevicePicture device={s.device} size={140} />
                    <div className="flex flex-col gap-2">
                      <span className="inline-flex items-center gap-1.5 self-start rounded-full bg-ok-soft px-2.5 py-1 text-xs font-semibold text-ok"><Dot />{t.welcome2_found}</span>
                      <h1 className="font-display text-[28px] font-semibold">{s.device.name}</h1>
                      <p className="text-sm leading-relaxed text-sub">{t.welcome2_body}</p>
                    </div>
                  </>
                ) : (
                  <h1 aria-live="polite" className="flex items-center gap-2 font-display text-xl font-semibold">
                    <Dot className="animate-pulse text-warn" />{t.welcome2_searching}
                  </h1>
                )}
              </div>
            )}
            {step === 3 && (
              <div className="flex flex-col gap-3.5">
                <h1 className="font-display text-[32px] font-semibold">{t.welcome3_title}</h1>
                <p className="text-sm leading-relaxed text-sub">{t.meeting_long}</p>
                <R.Root aria-label={t.welcome3_title} value={meeting} onValueChange={setMeeting} className="grid grid-cols-2 gap-3">
                  {choice("yes", t.welcome3_yes, t.welcome3_yes_sub)}
                  {choice("no", t.welcome3_no, t.welcome3_no_sub)}
                </R.Root>
              </div>
            )}
            {step === 4 && (
              <div className="flex flex-col gap-3.5">
                <h1 className="font-display text-[32px] font-semibold">{t.welcome4_title}</h1>
                <p className="text-sm leading-relaxed text-sub">{t.welcome4_body}</p>
                <R.Root aria-label={t.welcome4_title} value={widget} onValueChange={setWidget} className="grid grid-cols-2 gap-3">
                  {choice("yes", t.welcome4_yes, t.welcome4_yes_sub)}
                  {choice("no", t.welcome4_no, t.welcome4_no_sub)}
                </R.Root>
              </div>
            )}
          </motion.div>
          <div className="mt-2.5 flex items-center justify-between">
            <button className="text-sm text-muted hover:text-text" onClick={() => act({ type: "finishWelcome", meeting: null, widget: null })}>
              {t.welcome_skip}
            </button>
            <div className="flex gap-2.5">
              {step > 1 && <Button onClick={() => setStep(step - 1)}>{t.back}</Button>}
              {step < last ? (
                <Button variant="primary" onClick={() => setStep(step + 1)}>{t.welcome_continue}</Button>
              ) : (
                <Button variant="primary" onClick={() => act({ type: "finishWelcome", meeting: meeting === "yes", widget: widget === "yes" })}>{t.welcome_start}</Button>
              )}
            </div>
          </div>
        </div>
      </main>
    </div>
  );
  return aside ? <div className="flex h-full">{aside}{steps}</div> : steps;
}
