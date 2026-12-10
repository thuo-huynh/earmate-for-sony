<p align="center">
  <img src="docs/banner.svg" alt="Earmate for Sony" width="100%">
</p>

<h3 align="center">Your Sony headphones, set up from your PC.<br/>Your music, still loud when the meeting starts.</h3>

<p align="center">
  <a href="https://github.com/thuo-huynh/earmate-for-sony/releases"><b>Download for Windows</b></a> ·
  <a href="#-in-tiếng-việt">Tiếng Việt</a> ·
  <a href="#quick-start">Quick start</a> ·
  <a href="#questions">Questions</a>
</p>

<p align="center">
  <a href="https://github.com/thuo-huynh/earmate-for-sony/actions/workflows/release.yml"><img src="https://github.com/thuo-huynh/earmate-for-sony/actions/workflows/release.yml/badge.svg" alt="Build"></a>
  <a href="https://github.com/thuo-huynh/earmate-for-sony/releases"><img src="https://img.shields.io/github/v/release/thuo-huynh/earmate-for-sony?include_prereleases&label=version&color=7b74ff" alt="Version"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-7b74ff" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/free-open%20source-3ddc97" alt="Free and open source">
</p>

<p align="center">
  <img src="docs/screenshots/themes.png" width="70%" alt="Earmate in dark and light">
</p>

---

## The meeting problem

You put on your WF-C710N, start a playlist, and join a 9 AM call. The moment the meeting app opens
the mic, the music drops to a whisper and sounds like it is coming through a phone. When the call
ends, you still have to grab your phone to switch noise cancelling on or off.

Earmate started from that exact morning. It does two things:

<table>
<tr>
<td width="50%" valign="top">

### 🎧 Sets up your headphones

Everything you would normally do in Sony's phone app, on your PC: how you want to hear the world,
how your music sounds, battery, and the small extras your model supports.

</td>
<td width="50%" valign="top">

### 📞 Protects your music in meetings

**Meeting Mode** notices when Zoom, Teams, Meet or any app starts using a mic. It stops Windows
from turning your music down, and puts everything back when the call ends.

</td>
</tr>
</table>

## What you can do

| | |
|---|---|
| **Choose how you listen** | Block noise, hear your surroundings (20 levels, with focus on voices), or turn it all off. |
| **Shape the sound** | Pick a preset like *Bass boost* or *Vocal*, or draw your own with Clear Bass and 5 bands. |
| **See your battery** | Left, right and the case, with a reminder before they run out. |
| **Fine-tune** | DSEE, Speak-to-Chat, adaptive volume and auto power off, shown only if your model has them. |
| **Stay in the flow** | A tray icon for quick switches, a battery widget on the desktop or taskbar, start with Windows, auto-connect to your headphones. |
| **Feel at home** | English and Tiếng Việt, light and dark, words next to every switch, works with the keyboard and Narrator. |

<p align="center">
  <img src="docs/screenshots/meeting-mode.png" width="32%" alt="Meeting Mode settings">
  <img src="docs/screenshots/more-settings.png" width="32%" alt="Equalizer and more settings">
  <img src="docs/screenshots/home-vietnamese.png" width="32%" alt="Earmate in Vietnamese">
</p>

### How Meeting Mode works

1. **It waits.** Nothing changes until an app starts using a mic.
2. **It keeps your music loud.** Windows normally lowers other sounds by 80% during calls; Meeting Mode switches that off.
3. **It can keep your music in stereo.** Choose another mic (your laptop's, for example) for meetings, so your headphones don't drop into the low-quality call mode.
4. **It cleans up.** When the call ends, every setting goes back exactly as it was, even if the app was closed in the middle.

Meeting Mode only changes Windows settings. It never touches your headphones.

## Quick start

1. **Pair** your headphones in Windows: *Settings → Bluetooth & devices → Add device*.
2. **Download** the latest `Earmate-for-Sony-…-windows-x64.exe` from [Releases](https://github.com/thuo-huynh/earmate-for-sony/releases) and open it. There is nothing to unzip or install. (Up to v0.3.0 it came as a zip: unzip it and open `Earmate.exe`.) It uses Microsoft Edge WebView2, which comes with Windows 10 and 11.
3. **Follow the 3-step welcome.** Earmate finds your headphones and asks if you want Meeting Mode.

> Test builds are not signed yet. If Windows shows "Windows protected your PC", click **More info → Run anyway**. A signed Microsoft Store version is on the way.

## Which headphones?

Earmate is built and tuned on the **WF-C710N**. Other Sony headphones that speak the same language
should work too, and the app labels them *not tested yet* until someone confirms:

- **Earbuds**: WF-C700N, WF-1000XM4, WF-1000XM5, LinkBuds S
- **Over-ear**: WH-1000XM2 to XM6, WH-CH520, WH-CH720N, WH-XB900N, WH-XB910N, MDR-XB950BT

Tried it with yours? [Open an issue](https://github.com/thuo-huynh/earmate-for-sony/issues) and tell us what worked.

## Questions

<details>
<summary><b>Does it update my headphones' firmware?</b></summary>
<br/>
No. Earmate never changes firmware, so it can't break your headphones.
</details>

<details>
<summary><b>Does it send my data anywhere?</b></summary>
<br/>
No. Earmate talks only to your headphones and Windows. There are no accounts, ads or tracking.
</details>

<details>
<summary><b>My music still gets quieter in meetings.</b></summary>
<br/>
Check that Meeting Mode is on. If it still happens, open <i>Sound settings</i> from the Meeting Mode
screen and set "When Windows detects communications activity" to <b>Do nothing</b>.
</details>

<details>
<summary><b>Mac or Linux?</b></summary>
<br/>
Earmate is Windows-only for now.
</details>

## 🇻🇳 Tiếng Việt

**Earmate for Sony** là app miễn phí giúp bạn chỉnh tai nghe Sony ngay trên máy tính Windows, không
cần mở điện thoại: chọn chống ồn hay nghe xung quanh, chỉnh EQ, xem pin từng bên tai và hộp sạc.

Điểm đặc biệt là **Chế độ họp**: khi vào Zoom, Teams hay Meet, Windows thường làm nhạc nhỏ và rè đi.
Earmate tự nhận ra cuộc họp, giữ nhạc to và rõ, rồi trả mọi thứ về như cũ khi họp xong.

Tải bản mới nhất ở [Releases](https://github.com/thuo-huynh/earmate-for-sony/releases). App có sẵn giao diện tiếng Việt.

## For developers

Earmate is written in Rust. The window is a [Tauri 2](https://tauri.app) web view whose UI is
React, Tailwind CSS, shadcn/ui and Motion, in `crates/app/ui` (needs Node.js 22).

```sh
cargo test --workspace                     # run the Rust tests
cd crates/app/ui && npm ci && npm test     # install and test the UI
npm run dev                                # preview the UI in a browser with a pretend device
npm run tauri dev -- -- -- --demo          # the real app with simulated headphones (works on Linux too)
npm run build && cargo build --release -p earmate --features custom-protocol   # on Windows
```

| Folder | Inside |
|--------|--------|
| `crates/protocol` | How Earmate talks to the headphones. Pure logic, fully tested. |
| `crates/core` | Headphone state, Meeting Mode rules and settings. |
| `crates/app` | The Windows app: Tauri window, tray, Bluetooth and sound settings. |
| `crates/app/ui` | The window's React UI. |
| `packaging/` | Microsoft Store (MSIX) package and build script. |

`CONTEXT.md` explains the words used in the code, and `docs/adr/` explains the big decisions.
Pull requests are welcome. Run `git config core.hooksPath .githooks` once, and every commit checks formatting, clippy and tests for you.
Planned work lives in [Issues](https://github.com/thuo-huynh/earmate-for-sony/issues).

## Thanks

The headphone protocol and product images come from
[**SonyBridge**](https://github.com/AmitRajput-Dev/SonyBridge) by AmitRajput-Dev (MIT). Thank you for
the groundwork.

---

<sub>Earmate is free software under <a href="LICENSE">GPL-3.0</a>. It is an independent project, not
made by or affiliated with Sony. Sony and product names are trademarks of their owners.</sub>
