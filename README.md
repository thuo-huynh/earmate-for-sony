# Earmate for Sony

Set up Sony headphones on Windows, and keep your music loud and clear during online meetings.

Earmate talks to Sony headphones over Bluetooth the same way Sony's phone app does, so you can
change noise cancelling, ambient sound, the equalizer and more from your PC. **Meeting Mode**
stops Windows from turning your music down when Zoom, Teams or Meet opens the mic, and can move
the meeting mic to your laptop so the headphones stay in high-quality stereo.

Earmate is not made by, or connected with, Sony. Product images are Sony's.

## Features

- Sound mode: noise cancelling, ambient sound (level 0–20, focus on voice) or off
- Equalizer presets, plus your own Clear Bass and 5 bands
- DSEE, Speak-to-Chat, adaptive volume and auto power off, when your model has them
- Battery for each earbud and the case, with a low-battery alert
- Meeting Mode: no ducking during calls, optional separate meeting mic, everything put back after
- Tray icon, start with Windows, Vietnamese and English, light and dark themes

Tested on the WF-C710N. Other Sony models that use the same protocol should work and are marked
"not tested yet" in the app. Firmware updates are not supported.

## Build

```sh
cargo test --workspace          # protocol, core and app tests
cargo run -p earmate -- --demo  # runs with a simulated WF-C710N (works on Linux too)
```

The real Bluetooth, audio and tray code is Windows-only. On Windows, `cargo run -p earmate`
talks to your paired headphones. To type-check the Windows code from Linux:

```sh
rustup target add x86_64-pc-windows-gnu
cargo check -p earmate --target x86_64-pc-windows-gnu
```

## Package for the Microsoft Store

1. Put the Identity and Publisher from Partner Center into `packaging/AppxManifest.xml`.
2. Run `packaging/build-msix.ps1` on Windows. It writes `target/EarmateForSony.msix`.
3. Upload that file in Partner Center. The Store signs it.

To install the package locally first, sign it with a test certificate:

```powershell
New-SelfSignedCertificate -Type Custom -Subject "CN=<same as Publisher>" -KeyUsage DigitalSignature `
  -FriendlyName "Earmate test" -CertStoreLocation "Cert:\CurrentUser\My" `
  -TextExtension @("2.5.29.37={text}1.3.6.1.5.5.7.3.3", "2.5.29.19={text}")
signtool sign /fd SHA256 /a /n "<same as Publisher>" target\EarmateForSony.msix
```

## Layout

- `crates/protocol`: Sony's headphone protocol (frames, commands, replies). No I/O.
- `crates/core`: sessions, device state, Meeting Mode logic and settings, behind small traits.
- `crates/app`: the Windows app (egui window, tray, Bluetooth, audio settings).
- `CONTEXT.md` and `docs/adr/`: the words we use and the decisions behind the design.

The protocol details come from the open-source [SonyBridge](https://github.com/AmitRajput-Dev/SonyBridge)
project (MIT), which also provides the product images.

## License

GPL-3.0-or-later. See `LICENSE`.
