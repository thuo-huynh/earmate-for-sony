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

## App

**Essentials**:
The three things on the home screen: sound mode, battery and Meeting Mode.
_Avoid_: Basic mode, simple mode

**More Settings**:
Everything beyond Essentials (EQ, Capabilities, device info), one click away.
_Avoid_: Advanced mode, expert mode, pro

**Welcome**:
The skippable first-run flow that finds the Device and offers Meeting Mode.
_Avoid_: Onboarding wizard, setup
