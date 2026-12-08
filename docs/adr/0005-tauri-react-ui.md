# The window is a Tauri app with a React UI, not egui

The first version drew its window with egui because the app had to be light. Users found it plain next to apps like Blitz, and smooth motion, blur and rich cards are hard to build in an immediate-mode UI. The window is now a Tauri 2 app whose UI is React with Tailwind CSS, shadcn/ui and Motion. The Rust crates (`protocol`, `core`) and the Windows platform layer stay as they are and become Tauri commands and events; only the drawing moves to the web view.

We accept the cost: about 80–150 MB of memory instead of about 30 MB, a Node toolchain for building the UI, and a dependency on WebView2 (built into Windows 10 and 11). Keeping all device and Meeting Mode logic in Rust means the UI can be rebuilt again later without touching it.
