import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { App } from "./App";
import { demoSnapshot, fakeBackend } from "./fake-backend";
import type { Snapshot } from "./bridge";
import { tone } from "./screens/Widget";

const start = (s: Snapshot = demoSnapshot()) => {
  const backend = fakeBackend(s);
  render(<App backend={backend} />);
  return backend;
};

test("the page shows the headphones, battery and sound modes", async () => {
  const backend = start();
  expect(await screen.findByRole("heading", { name: "WF-C710N" })).toBeInTheDocument();
  expect(screen.getByRole("img", { name: /Left 80%/ })).toBeInTheDocument();
  const modes = screen.getByRole("radiogroup", { name: "How do you want to listen?" });
  expect(within(modes).getByRole("radio", { name: /Block noise/ })).toHaveAttribute("aria-checked", "true");

  await userEvent.click(within(modes).getByRole("radio", { name: /Hear surroundings/ }));
  expect(backend.actions).toContainEqual({ type: "soundMode", mode: { kind: "ambient", level: 10, voice: false } });
  expect(await screen.findByRole("slider", { name: "Surroundings level" })).toBeInTheDocument();
});

test("the Meeting Mode switch turns it off", async () => {
  const backend = start();
  await userEvent.click(await screen.findByRole("switch", { name: "Meeting Mode" }));
  expect(backend.actions).toContainEqual({
    type: "meeting",
    meeting: { enabled: false, automatic: true, keepVolume: true, meetingMic: null },
  });
});

test("the same page changes the equalizer preset", async () => {
  const backend = start();
  const presets = await screen.findByRole("radiogroup", { name: "Sound tone" });
  expect(within(presets).getByRole("radio", { name: "Bright" })).toHaveAttribute("aria-checked", "true");
  expect(screen.getByRole("slider", { name: "Low" })).toHaveAttribute("data-disabled");
  await userEvent.click(within(presets).getByRole("radio", { name: "Bass boost" }));
  expect(backend.actions).toContainEqual({ type: "eqPreset", preset: "bassBoost" });
  // Your own curve ("Mine") can be shaped band by band with the keyboard.
  await userEvent.click(within(presets).getByRole("radio", { name: "Mine" }));
  screen.getByRole("slider", { name: "Low" }).focus();
  await userEvent.keyboard("{ArrowUp}");
  expect(backend.actions.at(-1)).toEqual({ type: "eqBands", bands: [-1, 1, 1, 2, 4, 5] });
});

test("without headphones it explains what to do, shows the last error and can retry", async () => {
  const s = { ...demoSnapshot(), status: "notFound" as const, device: null, lastError: "Bluetooth is off" };
  const backend = start(s);
  expect(await screen.findByRole("heading", { name: "Can't find your headphones" })).toBeInTheDocument();
  expect(screen.getByRole("status")).toHaveTextContent("Bluetooth is off");
  expect(screen.getByText(/not on the list still work/)).toBeInTheDocument();
  await userEvent.click(screen.getByRole("button", { name: "Try again" }));
  expect(backend.actions).toContainEqual({ type: "retry" });
});

test("first run walks through Welcome and records the Meeting Mode answer", async () => {
  const s = demoSnapshot();
  s.settings.welcomed = false;
  const backend = start(s);
  expect(await screen.findByRole("heading", { name: "Hi! Let's pair your headphones with this PC" })).toBeInTheDocument();
  await userEvent.click(screen.getByRole("button", { name: "Continue" }));
  await userEvent.click(screen.getByRole("button", { name: "Continue" }));
  await userEvent.click(screen.getByRole("radio", { name: /No, maybe later/ }));
  await userEvent.click(screen.getByRole("button", { name: "Continue" }));
  // The last step offers the Widget.
  expect(screen.getByRole("heading", { name: "Show headphone battery on the desktop?" })).toBeInTheDocument();
  await userEvent.click(screen.getByRole("radio", { name: /Yes, show the widget/ }));
  await userEvent.click(screen.getByRole("button", { name: "Start" }));
  expect(backend.actions).toContainEqual({ type: "finishWelcome", meeting: false, widget: true });
  expect(await screen.findByRole("heading", { name: "WF-C710N" })).toBeInTheDocument();
});

test("the window speaks Vietnamese when the setting says so", async () => {
  const s = demoSnapshot();
  s.settings.language = "vi";
  start(s);
  expect(await screen.findByRole("radiogroup", { name: "Bạn muốn nghe thế nào?" })).toBeInTheDocument();
  expect(document.documentElement.lang).toBe("vi");
});

test("settings change the language", async () => {
  const backend = start();
  await userEvent.click(await screen.findByRole("radio", { name: "Tiếng Việt" }));
  expect(backend.actions.at(-1)).toMatchObject({ type: "preferences", language: "vi" });
  expect(await screen.findByRole("heading", { name: "Cài đặt" })).toBeInTheDocument();
});

test("one page, no tabs: the round buttons open the menu and close the window", async () => {
  const backend = start();
  expect(await screen.findByRole("heading", { name: "Devices" })).toBeInTheDocument();
  expect(screen.queryByRole("link")).toBeNull();
  await userEvent.click(screen.getByRole("button", { name: "More options" }));
  expect(screen.getByRole("menuitem", { name: "Settings" })).toBeInTheDocument();
  await userEvent.keyboard("{Escape}");
  await waitFor(() => expect(screen.queryByRole("menu")).toBeNull());
  const closed: string[] = [];
  backend.window = (c) => void closed.push(c);
  await userEvent.click(screen.getByRole("button", { name: "Hide to tray" }));
  expect(closed).toEqual(["close"]);
});

test("Meeting Mode options open in place", async () => {
  const backend = start();
  await userEvent.click(await screen.findByRole("button", { name: "Customize" }));
  await userEvent.click(screen.getByRole("switch", { name: "Don't lower music volume" }));
  expect(backend.actions.at(-1)).toMatchObject({ type: "meeting", meeting: { keepVolume: false } });
});

test("the headphones' own mic can be turned off from Meeting Mode", async () => {
  const backend = start();
  await userEvent.click(await screen.findByRole("button", { name: "Customize" }));
  await userEvent.click(screen.getByRole("switch", { name: "Use the headphones' mic" }));
  expect(backend.actions.at(-1)).toEqual({ type: "headsetMic", on: false });
});

test("other paired headphones can be connected from the Devices card", async () => {
  const s = demoSnapshot();
  s.paired.push({ id: "xm5", name: "WH-1000XM5", connected: false });
  const backend = start(s);
  await userEvent.click(await screen.findByRole("button", { name: "Connect WH-1000XM5" }));
  expect(backend.actions).toContainEqual({ type: "connect", id: "xm5" });
});

test("a second pair of the same model still shows in the Devices card", async () => {
  const s = demoSnapshot();
  s.paired.push({ id: "other", name: "WF-C710N", connected: false });
  const backend = start(s);
  await userEvent.click(await screen.findByRole("button", { name: "Connect WF-C710N" }));
  expect(backend.actions).toContainEqual({ type: "connect", id: "other" });
});

test("while headphones are connected, the Devices card shows switching progress and errors", async () => {
  const s = { ...demoSnapshot(), status: "connecting" as const, connectingTo: "WH-1000XM5", lastError: "Couldn't connect" };
  start(s);
  const devices = (await screen.findByRole("heading", { name: "Devices" })).closest("[id=devices]") as HTMLElement;
  expect(within(devices).getByText(/Connecting.*WH-1000XM5/)).toBeInTheDocument();
  expect(within(devices).getByRole("status")).toHaveTextContent("Couldn't connect");
});

test("the ⋯ menu can be used with the keyboard alone", async () => {
  const backend = start();
  const minimized: string[] = [];
  backend.window = (c) => void minimized.push(c);
  const more = await screen.findByRole("button", { name: "More options" });
  more.focus();
  await userEvent.keyboard("{Enter}");
  expect(screen.getByRole("menuitem", { name: "Settings" })).toHaveFocus();
  await userEvent.keyboard("{ArrowDown}");
  expect(screen.getByRole("menuitem", { name: "Switch headphones" })).toHaveFocus();
  await userEvent.keyboard("{ArrowUp}{ArrowUp}");
  expect(screen.getByRole("menuitem", { name: "Source code on GitHub" })).toHaveFocus();
  await userEvent.keyboard("{ArrowDown}");
  expect(screen.getByRole("menuitem", { name: "Settings" })).toHaveFocus();
  await userEvent.keyboard("{End}");
  expect(screen.getByRole("menuitem", { name: "Source code on GitHub" })).toHaveFocus();
  await userEvent.keyboard("{Home}{ArrowDown}{ArrowDown}{Enter}");
  expect(minimized).toEqual(["minimize"]);
  await waitFor(() => expect(screen.queryByRole("menu")).toBeNull());
  expect(more).toHaveFocus();
  // Escape closes the menu and gives focus back to the ⋯ button.
  await userEvent.keyboard("{ArrowDown}");
  expect(screen.getByRole("menuitem", { name: "Settings" })).toHaveFocus();
  await userEvent.keyboard("{Escape}");
  await waitFor(() => expect(screen.queryByRole("menu")).toBeNull());
  expect(more).toHaveFocus();
});

test("the Welcome screen can be minimized", async () => {
  const s = demoSnapshot();
  s.settings.welcomed = false;
  const backend = start(s);
  const commands: string[] = [];
  backend.window = (c) => void commands.push(c);
  await userEvent.click(await screen.findByRole("button", { name: "Minimize" }));
  expect(commands).toEqual(["minimize"]);
});

test("Meeting Mode says what happens to music", async () => {
  const s = demoSnapshot();
  start(s);
  expect(await screen.findByText("Music: Windows handles it as usual")).toBeInTheDocument();
});

test("while a meeting is on, Meeting Mode says music stays stereo at full volume", async () => {
  const s = { ...demoSnapshot(), meetingActive: true };
  start(s);
  expect(await screen.findByText("Music: Stereo, full volume")).toBeInTheDocument();
});

// ---- The Widget ---------------------------------------------------------------------------

const widgetWindow = (form: "full" | "compact" | "taskbar" | null, patch: Partial<Snapshot> = {}) => {
  const s: Snapshot = { ...demoSnapshot(), widgetForm: form, ...patch };
  s.settings.widget = { enabled: true, placement: form === "taskbar" ? "taskbar" : "desktop", compact: form === "compact", onTop: true };
  const backend = fakeBackend(s);
  const menu = vi.fn();
  render(<App backend={{ ...backend, view: () => "widget", widgetMenu: menu }} />);
  return { backend, menu };
};

test("the desktop Widget shows battery and changes sound mode and Meeting Mode", async () => {
  const { backend } = widgetWindow("full");
  expect(await screen.findByRole("img", { name: "Left 80% · Right 75% · Case 40% (charging)" })).toBeInTheDocument();
  await userEvent.click(screen.getByRole("button", { name: "Change listening mode: Block noise" }));
  expect(backend.actions).toContainEqual({ type: "soundMode", mode: { kind: "ambient", level: 10, voice: false } });
  await userEvent.click(screen.getByRole("button", { name: "Meeting: ready" }));
  expect(backend.actions).toContainEqual({
    type: "meeting",
    meeting: { enabled: false, automatic: true, keepVolume: true, meetingMic: null },
  });
});

test("double-clicking the Widget makes it compact, and right-clicking opens its menu", async () => {
  const { backend, menu } = widgetWindow("full");
  await userEvent.dblClick(await screen.findByText("WF-C710N"));
  expect(backend.actions.at(-1)).toEqual({
    type: "widget",
    widget: { enabled: true, placement: "desktop", compact: true, onTop: true },
  });
  // The compact Widget keeps only the earbuds.
  expect(await screen.findByRole("img", { name: "Left 80% · Right 75%" })).toBeInTheDocument();
  await userEvent.pointer({ keys: "[MouseRight]", target: screen.getByRole("img", { name: "Left 80% · Right 75%" }) });
  expect(menu).toHaveBeenCalled();
});

test("the taskbar Widget shows two rows and opens the window", async () => {
  const { backend } = widgetWindow("taskbar");
  const button = await screen.findByRole("button", { name: /Open Earmate/ });
  expect(within(button).getByRole("img", { name: "Left 80% · Right 75%" })).toBeInTheDocument();
  expect(button).toHaveAttribute("title", expect.stringContaining("Case 40% (charging)"));
  await userEvent.click(button);
  expect(backend.actions).toContainEqual({ type: "openWindow" });
});

test("the Widget draws nothing while it is hidden", async () => {
  widgetWindow(null);
  await waitFor(() => expect(document.documentElement).toHaveClass("widget-view"));
  expect(screen.queryByRole("img")).not.toBeInTheDocument();
});

test("bars turn orange below 50% and red below 20%", () => {
  expect([tone(50), tone(49), tone(20), tone(19)]).toEqual(["ok", "warn", "warn", "bad"]);
});

test("settings turn the Widget on and move it to the taskbar", async () => {
  const backend = start();
  await userEvent.click(await screen.findByRole("switch", { name: "Battery widget" }));
  expect(backend.actions.at(-1)).toEqual({
    type: "widget",
    widget: { enabled: true, placement: "desktop", compact: false, onTop: false },
  });
  await userEvent.click(await screen.findByRole("radio", { name: "Taskbar" }));
  expect(backend.actions.at(-1)).toEqual({
    type: "widget",
    widget: { enabled: true, placement: "taskbar", compact: false, onTop: false },
  });
});

test("settings say when the taskbar can't hold the Widget", async () => {
  const s = demoSnapshot();
  s.settings.widget = { enabled: true, placement: "taskbar", compact: false, onTop: true };
  s.widgetForm = "full";
  start(s);
  expect(await screen.findByText(/the widget is on the desktop/)).toBeInTheDocument();
});
