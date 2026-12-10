import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "./index.css";
import { App } from "./App";
import { insideTauri, tauriBackend } from "./tauri-backend";
import { demoSnapshot, fakeBackend } from "./fake-backend";

/** The browser preview of the Widget: /?widget, with &compact or &taskbar for those forms. */
function preview() {
  const s = demoSnapshot();
  const q = new URLSearchParams(window.location.search);
  if (q.has("widget")) {
    const form = q.has("taskbar") ? "taskbar" : q.has("compact") ? "compact" : "full";
    s.settings.widget = { enabled: true, placement: form === "taskbar" ? "taskbar" : "desktop", compact: form === "compact", onTop: true };
    s.widgetForm = form;
  }
  if (q.has("welcome")) s.settings.welcomed = false;
  if (q.has("design")) s.settings.theme = "dark";
  return s;
}

// In the app window the real backend answers; in a plain browser (`npm run dev`) a demo device does.
const backend = insideTauri() ? tauriBackend : fakeBackend(preview());

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <App backend={backend} />
  </StrictMode>,
);
