// An in-memory backend: the browser preview (`npm run dev`) and the tests use it.
// It behaves like the app's demo mode: a connected WF-C710N.
import type { Action, Backend, Snapshot } from "./bridge";

export function demoSnapshot(): Snapshot {
  return {
    status: "connected",
    connectingTo: null,
    device: {
      name: "WF-C710N",
      image: "wf-c700n.png",
      verified: true,
      earbuds: true,
      battery: {
        single: null,
        left: { percent: 80, charging: false },
        right: { percent: 75, charging: false },
        case: { percent: 40, charging: true },
      },
      soundMode: { kind: "noiseCancelling" },
      eq: { preset: "bright", bands: [-1, 0, 1, 2, 4, 5] },
      dsee: true,
      speakToChat: false,
      adaptiveVolume: null,
      autoPowerOff: "30min",
      firmware: "1.0.2",
      codec: "AAC",
      protocol: "v2",
    },
    paired: [{ id: "demo", name: "WF-C710N", connected: true }],
    mics: [
      { id: "laptop", name: "Laptop microphone", isHeadset: false, suggested: true },
      { id: "bt", name: "WF-C710N Hands-Free", isHeadset: true, suggested: false },
    ],
    headsetMic: true,
    meetingActive: false,
    lastError: null,
    widgetForm: null,
    settings: {
      language: "en",
      theme: "system",
      startWithWindows: true,
      closeToTray: true,
      autoConnect: true,
      lowBatteryAlert: true,
      sendModelOnError: false,
      welcomed: true,
      meeting: { enabled: true, automatic: true, keepVolume: true, meetingMic: null },
      widget: { enabled: false, placement: "desktop", compact: false, onTop: false },
    },
  };
}

/** Works out how the Widget shows, as the app does (`widget::form` in Rust); the preview has a taskbar. */
function withWidget(s: Snapshot): Snapshot {
  const w = s.settings.widget;
  const widgetForm = !w.enabled || !s.device ? null : w.placement === "taskbar" ? "taskbar" : w.compact ? "compact" : "full";
  return { ...s, widgetForm };
}

/** Applies an action to a snapshot the way the app would, so the preview feels real. */
export function reduce(s: Snapshot, a: Action): Snapshot {
  const d = s.device;
  const withDevice = (patch: Partial<NonNullable<Snapshot["device"]>>): Snapshot =>
    d ? { ...s, device: { ...d, ...patch } } : s;
  switch (a.type) {
    case "soundMode": return withDevice({ soundMode: a.mode });
    case "eqPreset": return withDevice({ eq: { preset: a.preset, bands: d?.eq?.bands ?? null } });
    case "eqBands": return withDevice({ eq: { preset: "manual", bands: a.bands } });
    case "dsee": return withDevice({ dsee: a.on });
    case "speakToChat": return withDevice({ speakToChat: a.on });
    case "adaptiveVolume": return withDevice({ adaptiveVolume: a.on });
    case "autoPowerOff": return withDevice({ autoPowerOff: a.value });
    case "headsetMic": return { ...s, headsetMic: a.on };
    case "meeting": return { ...s, settings: { ...s.settings, meeting: a.meeting } };
    case "preferences": {
      const { type: _type, ...prefs } = a;
      return { ...s, settings: { ...s.settings, ...prefs } };
    }
    case "finishWelcome":
      return withWidget({
        ...s,
        settings: {
          ...s.settings,
          welcomed: true,
          meeting: { ...s.settings.meeting, enabled: a.meeting ?? s.settings.meeting.enabled },
          widget: { ...s.settings.widget, enabled: a.widget ?? s.settings.widget.enabled },
        },
      });
    case "widget": return withWidget({ ...s, settings: { ...s.settings, widget: a.widget } });
    default: return s;
  }
}

export type FakeBackend = Backend & { actions: Action[]; push(s: Snapshot): void };

export function fakeBackend(initial: Snapshot = demoSnapshot()): FakeBackend {
  let current = initial;
  const listeners = new Set<(s: Snapshot) => void>();
  const push = (s: Snapshot) => {
    current = s;
    listeners.forEach((l) => l(s));
  };
  const actions: Action[] = [];
  return {
    actions,
    push,
    state: async () => current,
    act: async (a) => {
      actions.push(a);
      push(reduce(current, a));
    },
    subscribe(l) {
      listeners.add(l);
      return () => listeners.delete(l);
    },
    window: () => {},
    openUrl: (url) => void window.open(url, "_blank"),
    version: async () => "preview",
    // `npm run dev` shows the Widget at /?widget (add &taskbar or &compact for those forms).
    view: () => (new URLSearchParams(window.location.search).has("widget") ? "widget" : "main"),
    dragWindow: () => {},
    widgetMenu: () => {},
  };
}
