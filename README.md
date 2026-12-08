<div align="center">

<img src="docs/banner.svg" alt="Earmate for Sony" width="100%">

<br/>

**An unofficial, open-source Windows app for Sony headphones: noise cancelling, ambient sound, EQ, battery, and a Meeting Mode that keeps your music loud during calls.**

<br/>

[![Build](https://github.com/thuo-huynh/earmate-for-sony/actions/workflows/release.yml/badge.svg)](https://github.com/thuo-huynh/earmate-for-sony/actions/workflows/release.yml)
[![Release](https://img.shields.io/github/v/release/thuo-huynh/earmate-for-sony?include_prereleases&sort=semver)](https://github.com/thuo-huynh/earmate-for-sony/releases)
[![License](https://img.shields.io/badge/license-GPL--3.0-blue)](LICENSE)
![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6)
![Rust](https://img.shields.io/badge/made%20with-Rust-orange?logo=rust)

<br/>

[![Download for Windows](https://img.shields.io/badge/Download-Windows%20(test%20build)-0078D6?style=for-the-badge&logo=windows11&logoColor=white)](https://github.com/thuo-huynh/earmate-for-sony/releases)

<br/>

**[Features](#-features)** · **[Download](#-download)** · **[Meeting Mode](#-meeting-mode)** · **[Supported headphones](#-supported-headphones)** · **[How it works](#-how-it-works)** · **[Build](#-build-from-source)**

<br/>

<img src="docs/screenshots/themes.png" width="100%" alt="Earmate for Sony in dark and light themes">

<sub>Follows your Windows theme: <b>dark</b> and <b>light</b>, in <b>English</b> and <b>Tiếng Việt</b>.</sub>

</div>

---

## Why

Sony keeps headphone settings inside its phone-only *Sound Connect* app. If you spend your day on a
Windows laptop, you can't change noise cancelling or the EQ without picking up your phone.

There is a second annoyance too. When Zoom, Teams or Meet opens the mic, Windows turns your music
down and Bluetooth switches the headphones into a low-quality "call" mode. Music becomes quiet and
muffled until the meeting ends. Earmate fixes both.

## ✨ Features

- 🎚️ **Sound mode**: Noise Cancelling · Ambient Sound (20 levels) · Off
- 🗣️ **Focus on Voice** in Ambient Sound
- 🎛️ **Equalizer**: presets *and* your own **Clear Bass + 5 bands**, with a live curve
- ✨ **DSEE** to make compressed music richer
- 🔋 **Battery** for each earbud and the case, with a **low-battery alert**
- 🧩 **Extras only when your model has them**: Speak-to-Chat · Adaptive Volume · Auto Power Off
- 🎧 **Codec & firmware** readout
- 📞 **Meeting Mode**: music stays loud and clear during online meetings ([details](#-meeting-mode))
- 🖼️ **Your headphones' official Sony product image**
- 🔄 **Live sync**: changes made with the buttons on the headphones show up in the app
- 🔌 **Auto-connect** to the headphones you used last
- 🍫 **Tray icon** with quick sound mode and Meeting Mode toggles, and **start with Windows**
- 🧬 **Both protocol generations** (v1 and v2), detected automatically
- 🙂 **Easy for everyone**: plain-language labels, On/Off words next to every switch, a 3-step welcome, keyboard and Narrator support

<details>
<summary><b>📸 More screenshots</b></summary>
<br/>

| More settings | Meeting Mode |
| :---: | :---: |
| <img src="docs/screenshots/more-settings.png" width="420" alt="Equalizer and other settings"> | <img src="docs/screenshots/meeting-mode.png" width="420" alt="Meeting Mode settings"> |

| Welcome | Tiếng Việt |
| :---: | :---: |
| <img src="docs/screenshots/welcome.png" width="420" alt="First-run welcome"> | <img src="docs/screenshots/home-vietnamese.png" width="420" alt="Vietnamese interface"> |

<sub>Captured from the app's demo mode with a simulated WF-C710N.</sub>
</details>

## 📥 Download

<table>
<tr><th>Platform</th><th>Get it</th><th>Notes</th></tr>
<tr>
<td><b>Windows 10 / 11</b></td>
<td>

[**Download test build (.zip)**](https://github.com/thuo-huynh/earmate-for-sony/releases)

</td>
<td>🧪 Pre-release, testers wanted</td>
</tr>
<tr>
<td><b>Microsoft Store</b></td>
<td>Coming soon</td>
<td>Free</td>
</tr>
</table>

> 💡 **Pair your headphones in Windows Bluetooth settings first**, then open Earmate. It finds them by itself.

<details>
<summary><b>"Windows protected your PC" warning</b></summary>

Test builds are not signed yet, so SmartScreen may warn you the first time. Click **More info**,
then **Run anyway**. The Microsoft Store version will be signed by Microsoft.
</details>

## 📞 Meeting Mode

During online meetings Windows lowers other sounds by 80% ("ducking"), and using the headphones'
mic forces Bluetooth into a mono call profile. Meeting Mode:

1. **Turns on by itself** when any app starts using a mic (Zoom, Teams, Meet, Discord…).
2. **Stops Windows from lowering your music** while the meeting runs.
3. Can **use another mic** (for example your laptop's) for meetings, so the headphones stay in stereo.
4. **Puts everything back** the way it was when the meeting ends, even after a crash.

It only changes Windows settings, never the headphones.

## 🎧 Supported headphones

| Status | Devices |
|--------|---------|
| ✅ **Main target** | WF-C710N |
| 🟢 **Expected** (v2 protocol) | WF-C700N, WF-1000XM4, WF-1000XM5, LinkBuds S, WH-1000XM5, WH-1000XM6, WH-CH720N, WH-CH520, WH-XB910N |
| 🔵 **Legacy** (v1 protocol: sound mode and basics) | WH-1000XM4, WH-1000XM3, WH-1000XM2, WH-XB900N, MDR-XB950BT |

> Models other than the main target are shown as "not tested yet" in the app. Reports for other
> headphones are very welcome: open an issue with your model and what worked.

## 🔬 How it works

Sony headphones expose a vendor Bluetooth RFCOMM service. Commands are framed as:

```
<START 0x3e> ESCAPE( <TYPE> <SEQ> <4-byte BE length> <PAYLOAD> <checksum> ) <END 0x3c>
```

Two protocol generations exist, told apart by their service UUID:

- **v1**: `96CC203E-5068-46AD-B32D-E316F5E069BA` (WH-1000XM3 and older)
- **v2**: `956C7B26-D49A-4BA8-B03F-B17D393CB6E2` (newer over-ear models, WF series, LinkBuds)

The code is split into three Rust crates:

| Crate | What it does |
|-------|--------------|
| `crates/protocol` | Frames, commands and replies for both generations. No I/O, fully unit-tested. |
| `crates/core` | Sessions, device state, Meeting Mode logic and settings, behind small traits. |
| `crates/app` | The Windows app: egui window, tray, WinRT Bluetooth, Windows audio settings. |

`CONTEXT.md` explains the words used in the code, and `docs/adr/` records the main design decisions.

## 🚀 Build from source

Requires [Rust](https://rustup.rs) (stable).

```sh
git clone https://github.com/thuo-huynh/earmate-for-sony.git
cd earmate-for-sony
cargo test --workspace           # protocol, core and app tests
cargo run -p earmate -- --demo   # simulated WF-C710N, also runs on Linux
cargo run -p earmate --release   # on Windows: talks to your paired headphones
```

<details>
<summary><b>Package for the Microsoft Store (MSIX)</b></summary>

1. Put the Identity and Publisher from Partner Center into `packaging/AppxManifest.xml`.
2. Run `packaging/build-msix.ps1` on Windows with the Windows SDK installed.
3. Upload `target/EarmateForSony.msix` in Partner Center. The Store signs it.

To install a local test package, sign it with a self-signed certificate whose subject matches the
manifest's Publisher (`New-SelfSignedCertificate`, then `signtool sign /fd SHA256`).
</details>

## 🤝 Contributing

Bug reports, device reports and pull requests are welcome. Please run `cargo test --workspace` and
`cargo clippy --workspace` before opening a pull request.

## 🙏 Credits

- [SonyBridge](https://github.com/AmitRajput-Dev/SonyBridge) (MIT), whose protocol work and device
  images made this possible, and [SonyHeadphonesClient](https://github.com/Plutoberth/SonyHeadphonesClient)
  before it.
- Product images © Sony. Earmate is not made by, endorsed by, or connected with Sony.

## 📄 License

[GPL-3.0-or-later](LICENSE)
