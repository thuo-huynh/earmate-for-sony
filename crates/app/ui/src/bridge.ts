// The shapes the Rust side sends (`bridge.rs`) and the actions it accepts.
// Keep in step with crates/app/src/bridge.rs.

export type Level = { percent: number | null; charging: boolean };
export type SoundMode =
  | { kind: "noiseCancelling" }
  | { kind: "ambient"; level: number; voice: boolean }
  | { kind: "off" };

export type EqPresetId =
  | "off" | "bright" | "excited" | "mellow" | "relaxed" | "vocal"
  | "trebleBoost" | "bassBoost" | "speech" | "manual" | "unknown";
export type PowerOffId = "never" | "5min" | "30min" | "1h" | "3h" | "takenOff";
export type Bands = [number, number, number, number, number, number];

export type Device = {
  name: string;
  image: string;
  verified: boolean;
  earbuds: boolean;
  battery: { single: Level | null; left: Level | null; right: Level | null; case: Level | null };
  soundMode: SoundMode | null;
  eq: { preset: EqPresetId | null; bands: Bands | null } | null;
  dsee: boolean | null;
  speakToChat: boolean | null;
  adaptiveVolume: boolean | null;
  autoPowerOff: PowerOffId | null;
  firmware: string | null;
  codec: string | null;
  protocol: "v1" | "v2";
};

export type Meeting = { enabled: boolean; automatic: boolean; keepVolume: boolean; meetingMic: string | null };

export type Preferences = {
  language: "vi" | "en";
  theme: "system" | "light" | "dark";
  startWithWindows: boolean;
  closeToTray: boolean;
  autoConnect: boolean;
  lowBatteryAlert: boolean;
  sendModelOnError: boolean;
};

export type Snapshot = {
  status: "searching" | "connecting" | "connected" | "notFound";
  connectingTo: string | null;
  device: Device | null;
  paired: { id: string; name: string; connected: boolean }[];
  mics: { id: string; name: string; isHeadset: boolean; suggested: boolean }[];
  /** Whether the headphones' own mic is allowed in Windows; null when there is none. */
  headsetMic: boolean | null;
  meetingActive: boolean;
  lastError: string | null;
  settings: Preferences & { welcomed: boolean; meeting: Meeting; holdToTalk: boolean };
};

export type Action =
  | { type: "soundMode"; mode: SoundMode }
  | { type: "eqPreset"; preset: EqPresetId }
  | { type: "eqBands"; bands: Bands }
  | { type: "dsee"; on: boolean }
  | { type: "speakToChat"; on: boolean }
  | { type: "adaptiveVolume"; on: boolean }
  | { type: "autoPowerOff"; value: PowerOffId }
  | { type: "connect"; id: string }
  | { type: "retry" }
  | { type: "headsetMic"; on: boolean }
  | { type: "holdToTalk"; on: boolean }
  | { type: "meeting"; meeting: Meeting }
  | ({ type: "preferences" } & Preferences)
  | { type: "finishWelcome"; meeting: boolean | null }
  | { type: "openWindowsSettings"; page: "bluetooth" | "sound" };

export type Strings = Record<string, string>;

/** Everything the UI needs from the app. The Tauri build and the tests provide one each. */
export interface Backend {
  state(): Promise<Snapshot>;
  act(action: Action): Promise<void>;
  /** Calls `listener` with every new snapshot; returns a function that stops listening. */
  subscribe(listener: (s: Snapshot) => void): () => void;
  window(command: "minimize" | "toggleMaximize" | "close"): void;
  openUrl(url: string): void;
  version(): Promise<string>;
}
