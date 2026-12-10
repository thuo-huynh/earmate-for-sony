import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { getVersion } from "@tauri-apps/api/app";
import type { Backend } from "./bridge";

export const tauriBackend: Backend = {
  state: () => invoke("state"),
  act: (action) => invoke("act", { action }),
  subscribe(listener) {
    const stop = listen("state", (e) => listener(e.payload as never));
    return () => void stop.then((f) => f());
  },
  window(command) {
    const w = getCurrentWindow();
    if (command === "minimize") void w.minimize();
    else if (command === "toggleMaximize") void w.toggleMaximize();
    else void w.close();
  },
  openUrl: (url) => void invoke("open_url", { url }),
  version: getVersion,
  view: () => (getCurrentWindow().label === "widget" ? "widget" : "main"),
  dragWindow: () => void getCurrentWindow().startDragging(),
  widgetMenu: () => void invoke("widget_menu"),
};

export const insideTauri = () => "__TAURI_INTERNALS__" in window;
