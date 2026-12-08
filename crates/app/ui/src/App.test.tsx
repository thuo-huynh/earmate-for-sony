import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { App } from "./App";
import { demoSnapshot, fakeBackend } from "./fake-backend";
import type { Snapshot } from "./bridge";

const start = (s: Snapshot = demoSnapshot()) => {
  const backend = fakeBackend(s);
  render(<App backend={backend} />);
  return backend;
};

test("home shows the headphones, battery and sound modes", async () => {
  const backend = start();
  expect(await screen.findByRole("heading", { name: "WF-C710N" })).toBeInTheDocument();
  expect(screen.getByRole("img", { name: /Left 80%/ })).toBeInTheDocument();
  const modes = screen.getByRole("radiogroup", { name: "How do you want to listen?" });
  expect(within(modes).getByRole("radio", { name: /Block noise/ })).toHaveAttribute("aria-checked", "true");

  await userEvent.click(within(modes).getByRole("radio", { name: /Hear surroundings/ }));
  expect(backend.actions).toContainEqual({ type: "soundMode", mode: { kind: "ambient", level: 10, voice: false } });
  expect(await screen.findByRole("slider")).toBeInTheDocument();
});

test("the Meeting Mode switch on home turns it off", async () => {
  const backend = start();
  await userEvent.click(await screen.findByRole("switch", { name: "Meeting Mode" }));
  expect(backend.actions).toContainEqual({
    type: "meeting",
    meeting: { enabled: false, automatic: true, keepVolume: true, meetingMic: null },
  });
});

test("the Sound page changes the equalizer preset", async () => {
  const backend = start();
  await userEvent.click(await screen.findByRole("link", { name: "Sound" }));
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
  await userEvent.click(screen.getByRole("button", { name: "Start" }));
  expect(backend.actions).toContainEqual({ type: "finishWelcome", meeting: false });
  expect(await screen.findByRole("heading", { name: "WF-C710N" })).toBeInTheDocument();
});

test("the window speaks Vietnamese when the setting says so", async () => {
  const s = demoSnapshot();
  s.settings.language = "vi";
  start(s);
  expect(await screen.findByText("Bạn muốn nghe thế nào?")).toBeInTheDocument();
  expect(document.documentElement.lang).toBe("vi");
});

test("settings change the language", async () => {
  const backend = start();
  await userEvent.click(await screen.findByRole("link", { name: "Settings" }));
  await userEvent.click(screen.getByRole("radio", { name: "Tiếng Việt" }));
  expect(backend.actions.at(-1)).toMatchObject({ type: "preferences", language: "vi" });
  expect(await screen.findByRole("heading", { name: "Cài đặt" })).toBeInTheDocument();
});
