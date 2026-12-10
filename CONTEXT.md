# Earmate for Sony

A Windows desktop app, published on the Microsoft Store, that configures Sony Bluetooth headphones and keeps music at full quality during online meetings. It is not affiliated with Sony.

## Device

**Device**:
A pair of Sony headphones or earbuds the app is paired with, identified by its model name (e.g. WF-C710N).
_Avoid_: Headset, tai nghe (in code), product

**Device Profile**:
What the app knows about one model: its protocol version and which features it supports.
_Avoid_: Model config, device type

**Protocol Version**:
The generation of Sony's control protocol a Device speaks, either v1 (older models) or v2 (newer models such as WF-C710N).
_Avoid_: Firmware version, API version

**Unverified Model**:
A model with a Device Profile built from community data that has never been tested on real hardware.
_Avoid_: Beta device, unsupported device

## Sound

**Ambient Sound Control**:
The Device setting that picks one of three modes: Noise Cancelling, Ambient Sound or Off.
_Avoid_: ANC mode (for the whole setting), noise mode

**Ambient Level**:
How much outside sound passes through in Ambient Sound mode, from 1 to 20 (0 to 20 on older models).
_Avoid_: Transparency level

**Equalizer Preset**:
A named EQ curve stored on the Device (e.g. Bright, Bass, Custom).
_Avoid_: Sound profile, EQ mode

## Meetings

**Meeting Mode**:
The app state that protects music volume and quality while another app uses a microphone. It changes Windows settings only, never the Device.
_Avoid_: Call mode, chế độ gọi

**Meeting Mic**:
The microphone Windows uses for calls while Meeting Mode is on, usually not the Device's own mic.
_Avoid_: Default mic, input device

**Call Profile**:
The Bluetooth link the Device falls back to when its own mic is used: mono and low quality.
_Avoid_: HFP (in user-facing text), headset mode

**Stereo Profile**:
The normal Bluetooth link for music: stereo and high quality.
_Avoid_: A2DP (in user-facing text), music mode

**Ducking**:
Windows lowering other apps' volume when it detects a call.
_Avoid_: Auto volume, attenuation

## Behaviour

**Capability**:
A feature the Device reports it supports (e.g. Speak-to-Chat, Adaptive Volume). The app shows a control only for Capabilities the Device reports.
_Avoid_: Feature flag, support level

**Live Sync**:
Changes made on the Device itself (touch, buttons) showing up in the app without a refresh.
_Avoid_: Polling, refresh

**Auto-connect**:
The app opening a control link to an already-paired Device as soon as Windows connects it.
_Avoid_: Auto-pair (pairing stays in Windows)

## Scenes

**Scene**:
A saved sound mode and Equalizer Preset that the app applies to the Device by itself when its Trigger is active, then undoes when the Trigger ends. A change the user makes by hand during a Scene always wins and is not undone.
_Avoid_: Profile (taken by Device Profile and Call Profile), rule, preset

**Trigger**:
The condition that starts a Scene: a meeting is in progress, or a chosen app is in the foreground. A meeting Trigger beats an app Trigger.
_Avoid_: Event, condition, automation

**Hotkey**:
A system-wide key combination that works while the app is hidden: one cycles the sound mode, one toggles Meeting Mode. The user can change them.
_Avoid_: Shortcut (in code), keybinding

## App

**App Icon**:
Earmate's mark: a violet rounded square with dark outlined headphones, the same on the exe, taskbar, tray, Start tiles, banner and title bar.
_Avoid_: Logo (in code, except the title bar's `Logo`), favicon

**Tray Battery**:
The battery number drawn on the tray icon: the lower of the two earbuds (or the single level), never the case.
_Avoid_: Battery badge, tray percent

**Widget**:
A small always-visible view of the Device's battery, sound mode and Meeting Mode, outside the main window. It sits either on the desktop (the default) or on the taskbar, hides while no Device is connected, and is offered at the end of Welcome.
_Avoid_: Overlay, mini window, gadget

**Desktop Widget**:
The Widget as a borderless box the user drags anywhere on the desktop. It has a full size (left, right and case battery, sound mode, Meeting Mode) and a compact size (left and right only), and sits below other windows, on the desktop, unless the user keeps it on top.
_Avoid_: Floating window, HUD

**Taskbar Widget**:
The Widget as two rows (left and right battery) drawn on the taskbar next to the tray, the way monitoring tools do. The user can drag it sideways to make room for other meters. Hovering shows the case battery and modes; clicking opens the window.
_Avoid_: Deskband, tray widget

**Essentials**:
The three things at the top of the page: sound mode, battery and Meeting Mode.
_Avoid_: Basic mode, simple mode

**More Settings**:
Everything beyond Essentials (EQ, Capabilities, device info), further down the same page. The window has one scrolling page, no tabs.
_Avoid_: Advanced mode, expert mode, pro

**Welcome**:
The skippable first-run flow that finds the Device and offers Meeting Mode.
_Avoid_: Onboarding wizard, setup
