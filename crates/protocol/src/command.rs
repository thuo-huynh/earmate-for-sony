//! Typed requests and replies for protocol v1 and v2.
//!
//! Byte layouts follow the community reverse engineering collected in SonyBridge (MIT),
//! GadgetBridge and mos9527/SonyHeadphonesClient.

/// Which generation of the protocol a device speaks. Chosen by the RFCOMM service it exposes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProtocolVersion {
    V1,
    V2,
}

impl ProtocolVersion {
    /// RFCOMM service UUID that identifies this protocol generation.
    pub fn service_uuid(self) -> &'static str {
        match self {
            ProtocolVersion::V1 => "96CC203E-5068-46AD-B32D-E316F5E069BA",
            ProtocolVersion::V2 => "956C7B26-D49A-4BA8-B03F-B17D393CB6E2",
        }
    }
}

/// Ambient Sound Control.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundMode {
    NoiseCancelling,
    /// `level` is 1..=20 (v2) or 0..=20 (v1); `voice` is Focus on Voice.
    Ambient { level: u8, voice: bool },
    Off,
}

pub const MAX_AMBIENT_LEVEL: u8 = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EqPreset {
    Off,
    Bright,
    Excited,
    Mellow,
    Relaxed,
    Vocal,
    TrebleBoost,
    BassBoost,
    Speech,
    Manual,
    Unknown(u8),
}

impl EqPreset {
    pub const ALL: [EqPreset; 10] = [
        EqPreset::Off,
        EqPreset::Bright,
        EqPreset::Excited,
        EqPreset::Mellow,
        EqPreset::Relaxed,
        EqPreset::Vocal,
        EqPreset::TrebleBoost,
        EqPreset::BassBoost,
        EqPreset::Speech,
        EqPreset::Manual,
    ];

    fn to_byte(self, v: ProtocolVersion) -> u8 {
        match self {
            EqPreset::Off => 0x00,
            EqPreset::Bright => 0x10,
            EqPreset::Excited => 0x11,
            EqPreset::Mellow => 0x12,
            EqPreset::Relaxed => 0x13,
            EqPreset::Vocal => 0x14,
            EqPreset::TrebleBoost => 0x15,
            EqPreset::BassBoost => 0x16,
            EqPreset::Speech => 0x17,
            EqPreset::Manual => match v {
                ProtocolVersion::V1 => 0xFF,
                ProtocolVersion::V2 => 0xA0,
            },
            EqPreset::Unknown(b) => b,
        }
    }

    fn from_byte(b: u8) -> Self {
        match b {
            0x00 => EqPreset::Off,
            0x10 => EqPreset::Bright,
            0x11 => EqPreset::Excited,
            0x12 => EqPreset::Mellow,
            0x13 => EqPreset::Relaxed,
            0x14 => EqPreset::Vocal,
            0x15 => EqPreset::TrebleBoost,
            0x16 => EqPreset::BassBoost,
            0x17 => EqPreset::Speech,
            0xA0 | 0xFF => EqPreset::Manual,
            other => EqPreset::Unknown(other),
        }
    }
}

/// Clear Bass plus five bands, each -10..=10.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EqBands {
    pub clear_bass: i8,
    pub bands: [i8; 5],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutoPowerOff {
    Never,
    After5Min,
    After30Min,
    After1Hour,
    After3Hours,
    WhenTakenOff,
}

impl AutoPowerOff {
    pub const ALL: [AutoPowerOff; 6] = [
        AutoPowerOff::Never,
        AutoPowerOff::After5Min,
        AutoPowerOff::After30Min,
        AutoPowerOff::After1Hour,
        AutoPowerOff::After3Hours,
        AutoPowerOff::WhenTakenOff,
    ];

    fn code(self) -> [u8; 2] {
        match self {
            AutoPowerOff::Never => [0x11, 0x00],
            AutoPowerOff::After5Min => [0x00, 0x00],
            AutoPowerOff::After30Min => [0x01, 0x01],
            AutoPowerOff::After1Hour => [0x02, 0x02],
            AutoPowerOff::After3Hours => [0x03, 0x03],
            AutoPowerOff::WhenTakenOff => [0x10, 0x00],
        }
    }

    fn from_code(c: [u8; 2]) -> Option<Self> {
        Self::ALL.into_iter().find(|a| a.code() == c)
    }
}

/// Which battery a battery request asks about (v2 sub-types).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatteryKind {
    Single,
    /// Earbuds on the WF-C500 / C510 / C700N line.
    Dual2,
    /// Earbuds on the WF-1000XM4 / XM5 / LinkBuds line.
    Dual,
    Case,
}

impl BatteryKind {
    fn sub(self, v: ProtocolVersion) -> u8 {
        match (v, self) {
            (_, BatteryKind::Single) => 0x00,
            (ProtocolVersion::V1, BatteryKind::Dual | BatteryKind::Dual2) => 0x01,
            (ProtocolVersion::V1, BatteryKind::Case) => 0x02,
            (ProtocolVersion::V2, BatteryKind::Dual2) => 0x01,
            (ProtocolVersion::V2, BatteryKind::Dual) => 0x09,
            (ProtocolVersion::V2, BatteryKind::Case) => 0x0A,
        }
    }
}

/// One battery reading. `None` means that part is not reporting (for example an earbud in the case).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Level {
    pub percent: Option<u8>,
    pub charging: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Battery {
    Single(Level),
    Earbuds { left: Level, right: Level },
    Case(Level),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Codec {
    Sbc,
    Aac,
    Ldac,
    AptX,
    AptXHd,
    Unknown(u8),
}

impl Codec {
    fn from_byte(b: u8) -> Self {
        match b {
            0x01 => Codec::Sbc,
            0x02 => Codec::Aac,
            0x10 => Codec::Ldac,
            0x20 => Codec::AptX,
            0x21 => Codec::AptXHd,
            other => Codec::Unknown(other),
        }
    }

    pub fn name(self) -> String {
        match self {
            Codec::Sbc => "SBC".into(),
            Codec::Aac => "AAC".into(),
            Codec::Ldac => "LDAC".into(),
            Codec::AptX => "aptX".into(),
            Codec::AptXHd => "aptX HD".into(),
            Codec::Unknown(b) => format!("0x{b:02x}"),
        }
    }
}

/// Something the app asks the device for or tells it to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    Init,
    GetBattery(BatteryKind),
    GetSoundMode,
    SetSoundMode(SoundMode),
    GetEq,
    SetEqPreset(EqPreset),
    SetEqManual(EqBands),
    GetDsee,
    SetDsee(bool),
    GetFirmware,
    GetCodec,
    GetAutoPowerOff,
    SetAutoPowerOff(AutoPowerOff),
    GetSpeakToChat,
    SetSpeakToChat(bool),
    GetAdaptiveVolume,
    SetAdaptiveVolume(bool),
}

/// The reply a request waits for: the first two payload bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReplyKey {
    pub command: u8,
    pub sub: Option<u8>,
}

impl ReplyKey {
    pub fn matches(&self, payload: &[u8]) -> bool {
        payload.first() == Some(&self.command)
            && self.sub.map_or(true, |s| payload.get(1) == Some(&s))
    }
}

const V2_NCASM: u8 = 0x17;
const V1_NCASM: u8 = 0x02;

fn clamp_band(v: i8) -> u8 {
    (v.clamp(-10, 10) + 10) as u8
}

impl Request {
    /// The payload for this request, or `None` when the protocol version has no such command.
    pub fn encode(&self, v: ProtocolVersion) -> Option<Vec<u8>> {
        use ProtocolVersion::*;
        Some(match (self, v) {
            (Request::Init, _) => vec![0x00, 0x00],
            (Request::GetBattery(k), V1) => vec![0x10, k.sub(v)],
            (Request::GetBattery(k), V2) => vec![0x22, k.sub(v)],
            (Request::GetSoundMode, V1) => vec![0x66, V1_NCASM],
            (Request::GetSoundMode, V2) => vec![0x66, V2_NCASM],
            (Request::SetSoundMode(m), V2) => {
                let (on, ambient, voice, level) = match *m {
                    SoundMode::NoiseCancelling => (1, 0, 0, 1),
                    SoundMode::Ambient { level, voice } => {
                        (1, 1, voice as u8, level.clamp(1, MAX_AMBIENT_LEVEL))
                    }
                    SoundMode::Off => (0, 0, 0, 1),
                };
                vec![0x68, V2_NCASM, 0x01, on, ambient, voice, level]
            }
            (Request::SetSoundMode(m), V1) => {
                // 68 02 <effect> <setting type 02=dual/single/off> <nc value> <asm type 01=level> <voice> <level>
                let (effect, nc, voice, level) = match *m {
                    SoundMode::NoiseCancelling => (0x11, 0x02, 0, 0),
                    SoundMode::Ambient { level, voice } => {
                        (0x11, 0x00, voice as u8, level.min(MAX_AMBIENT_LEVEL))
                    }
                    SoundMode::Off => (0x00, 0x00, 0, 0),
                };
                vec![0x68, V1_NCASM, effect, 0x02, nc, 0x01, voice, level]
            }
            (Request::GetEq, V1) => vec![0x56, 0x01],
            (Request::GetEq, V2) => vec![0x56, 0x00],
            (Request::SetEqPreset(p), V1) => vec![0x58, 0x01, p.to_byte(v), 0x00],
            (Request::SetEqPreset(p), V2) => vec![0x58, 0x00, p.to_byte(v), 0x00],
            (Request::SetEqManual(b), _) => {
                let sub = if v == V1 { 0x01 } else { 0x00 };
                let mut out = vec![0x58, sub, EqPreset::Manual.to_byte(v), 0x06, clamp_band(b.clear_bass)];
                out.extend(b.bands.iter().map(|x| clamp_band(*x)));
                out
            }
            (Request::GetDsee, V1) => vec![0xE6, 0x02],
            (Request::GetDsee, V2) => vec![0xE6, 0x01],
            (Request::SetDsee(on), V1) => vec![0xE8, 0x02, 0x00, *on as u8],
            (Request::SetDsee(on), V2) => vec![0xE8, 0x01, *on as u8],
            (Request::GetFirmware, _) => vec![0x04, 0x02],
            (Request::GetCodec, V1) => vec![0x18, 0x00],
            (Request::GetCodec, V2) => vec![0x12, 0x02],
            (Request::GetAutoPowerOff, V1) => vec![0xF6, 0x04],
            (Request::GetAutoPowerOff, V2) => vec![0x26, 0x05],
            (Request::SetAutoPowerOff(a), V1) => {
                let c = a.code();
                vec![0xF8, 0x04, 0x01, c[0], c[1]]
            }
            (Request::SetAutoPowerOff(a), V2) => {
                let c = a.code();
                vec![0x28, 0x05, c[0], c[1]]
            }
            (Request::GetSpeakToChat, V1) => vec![0xF6, 0x05],
            (Request::GetSpeakToChat, V2) => vec![0xF6, 0x0C],
            (Request::SetSpeakToChat(on), V1) => vec![0xF8, 0x05, 0x01, *on as u8],
            (Request::SetSpeakToChat(on), V2) => vec![0xF8, 0x0C, if *on { 0x00 } else { 0x01 }, 0x01],
            (Request::GetAdaptiveVolume, V2) => vec![0xF6, 0x0A],
            (Request::SetAdaptiveVolume(on), V2) => vec![0xF8, 0x0A, if *on { 0x00 } else { 0x01 }],
            (Request::GetAdaptiveVolume | Request::SetAdaptiveVolume(_), V1) => return None,
        })
    }

    /// For a GET, the reply to wait for. SETs are confirmed by the frame-level ACK only.
    pub fn reply_key(&self, v: ProtocolVersion) -> Option<ReplyKey> {
        let payload = self.encode(v)?;
        let (cmd, sub) = (payload[0], payload[1]);
        let key = |command: u8, sub: Option<u8>| Some(ReplyKey { command, sub });
        match self {
            Request::Init => key(0x01, None),
            Request::GetFirmware | Request::GetCodec => key(cmd + 1, None),
            Request::GetBattery(_)
            | Request::GetSoundMode
            | Request::GetEq
            | Request::GetDsee
            | Request::GetAutoPowerOff
            | Request::GetSpeakToChat
            | Request::GetAdaptiveVolume => key(cmd + 1, Some(sub)),
            _ => None,
        }
    }
}

/// What the device told us, either as a reply or as an unprompted notification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// Reply to [`Request::Init`]. `table2` is whether command table 2 is supported.
    Init { table2: bool },
    Battery(Battery),
    SoundMode(SoundMode),
    Eq { preset: EqPreset, bands: Option<EqBands> },
    Dsee(bool),
    Firmware(String),
    Codec(Codec),
    AutoPowerOff(AutoPowerOff),
    SpeakToChat(bool),
    AdaptiveVolume(bool),
}

fn level(b: u8, charging: u8) -> Level {
    Level { percent: (b > 0).then_some(b.min(100)), charging: charging == 1 }
}

fn bands_from(bytes: &[u8]) -> Option<EqBands> {
    if bytes.len() < 6 {
        return None;
    }
    let v = |b: u8| (b as i16 - 10).clamp(-10, 10) as i8;
    Some(EqBands {
        clear_bass: v(bytes[0]),
        bands: [v(bytes[1]), v(bytes[2]), v(bytes[3]), v(bytes[4]), v(bytes[5])],
    })
}

/// Parses a payload from the device. Unknown or malformed payloads give `None`.
pub fn parse(payload: &[u8], v: ProtocolVersion) -> Option<Event> {
    use ProtocolVersion::*;
    let (&cmd, rest) = payload.split_first()?;
    let sub = *rest.first()?;
    let p = payload;
    match (v, cmd) {
        (_, 0x01) => Some(Event::Init { table2: v == V2 && p.get(7) == Some(&0x00) }),

        // Battery: RET / NOTIFY
        (V2, 0x23 | 0x25) | (V1, 0x11 | 0x13) => {
            let is_dual = match v {
                V2 => sub == 0x01 || sub == 0x09,
                V1 => sub == 0x01,
            };
            let is_case = match v {
                V2 => sub == 0x0A,
                V1 => sub == 0x02,
            };
            if is_dual {
                (p.len() >= 6).then(|| {
                    Event::Battery(Battery::Earbuds { left: level(p[2], p[3]), right: level(p[4], p[5]) })
                })
            } else if p.len() >= 4 {
                let l = level(p[2], p[3]);
                Some(Event::Battery(if is_case { Battery::Case(l) } else { Battery::Single(l) }))
            } else {
                None
            }
        }

        // Ambient Sound Control: RET / NOTIFY
        (V2, 0x67 | 0x69) if sub == V2_NCASM => {
            if p.len() < 7 || p[2] != 0x01 {
                return None;
            }
            let mode = if p[3] == 0 {
                SoundMode::Off
            } else if p[4] == 0 {
                SoundMode::NoiseCancelling
            } else {
                SoundMode::Ambient { level: p[6].clamp(1, MAX_AMBIENT_LEVEL), voice: p[5] != 0 }
            };
            Some(Event::SoundMode(mode))
        }
        (V1, 0x67 | 0x69) if sub == V1_NCASM => {
            if p.len() < 8 {
                return None;
            }
            let enabled = p[2] != 0;
            let nc = p[4] != 0;
            let level_v = p[7].min(MAX_AMBIENT_LEVEL);
            let mode = if !enabled {
                SoundMode::Off
            } else if nc || level_v == 0 {
                SoundMode::NoiseCancelling
            } else {
                SoundMode::Ambient { level: level_v, voice: p[6] != 0 }
            };
            Some(Event::SoundMode(mode))
        }

        // Equalizer: RET / NOTIFY  57 <sub> <preset> [06 <bass> b1..b5]
        (_, 0x57 | 0x59) => {
            let preset = EqPreset::from_byte(*p.get(2)?);
            let bands = if p.len() >= 10 && p[3] == 0x06 { bands_from(&p[4..10]) } else { None };
            Some(Event::Eq { preset, bands })
        }

        (V2, 0xE7 | 0xE9) if sub == 0x01 => Some(Event::Dsee(*p.get(2)? != 0)),
        (V1, 0xE7 | 0xE9) if sub == 0x02 => Some(Event::Dsee(*p.get(3)? != 0)),

        (_, 0x05) => {
            // 05 02 <len> <ascii...>
            let text = p.get(3..)?;
            let s = String::from_utf8_lossy(text).trim_matches(char::from(0)).trim().to_string();
            (!s.is_empty()).then_some(Event::Firmware(s))
        }

        (V2, 0x13) => Some(Event::Codec(Codec::from_byte(*p.get(2)?))),
        (V1, 0x19) => Some(Event::Codec(Codec::from_byte(*p.get(2)?))),

        (V2, 0x27 | 0x29) if sub == 0x05 => {
            AutoPowerOff::from_code([*p.get(2)?, *p.get(3)?]).map(Event::AutoPowerOff)
        }
        (V1, 0xF7 | 0xF9) if sub == 0x04 => {
            AutoPowerOff::from_code([*p.get(3)?, *p.get(4)?]).map(Event::AutoPowerOff)
        }

        (V2, 0xF7 | 0xF9) if sub == 0x0C => Some(Event::SpeakToChat(*p.get(2)? == 0x00)),
        (V1, 0xF7 | 0xF9) if sub == 0x05 => {
            (p.get(2) == Some(&0x01)).then(|| Event::SpeakToChat(p.get(3).is_some_and(|b| *b != 0)))
        }
        (V2, 0xF7 | 0xF9) if sub == 0x0A => Some(Event::AdaptiveVolume(*p.get(2)? == 0x00)),

        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ProtocolVersion::*;

    #[test]
    fn v2_sound_mode_commands_match_captured_layout() {
        assert_eq!(
            Request::SetSoundMode(SoundMode::NoiseCancelling).encode(V2).unwrap(),
            vec![0x68, 0x17, 0x01, 0x01, 0x00, 0x00, 0x01]
        );
        assert_eq!(
            Request::SetSoundMode(SoundMode::Ambient { level: 12, voice: true }).encode(V2).unwrap(),
            vec![0x68, 0x17, 0x01, 0x01, 0x01, 0x01, 12]
        );
        assert_eq!(Request::SetSoundMode(SoundMode::Off).encode(V2).unwrap()[3], 0x00);
        // v2 has no level 0
        assert_eq!(
            Request::SetSoundMode(SoundMode::Ambient { level: 0, voice: false }).encode(V2).unwrap()[6],
            1
        );
    }

    #[test]
    fn v2_sound_mode_replies_parse_back() {
        let ambient = [0x67, 0x17, 0x01, 0x01, 0x01, 0x00, 0x0F];
        assert_eq!(parse(&ambient, V2), Some(Event::SoundMode(SoundMode::Ambient { level: 15, voice: false })));
        let nc = [0x69, 0x17, 0x01, 0x01, 0x00, 0x00, 0x01];
        assert_eq!(parse(&nc, V2), Some(Event::SoundMode(SoundMode::NoiseCancelling)));
        let off = [0x67, 0x17, 0x01, 0x00, 0x00, 0x00, 0x01];
        assert_eq!(parse(&off, V2), Some(Event::SoundMode(SoundMode::Off)));
        // A zeroed answer (as the WH-1000XM6 gives) is not state.
        assert_eq!(parse(&[0x67, 0x17, 0, 0, 0, 0, 0], V2), None);
    }

    #[test]
    fn v1_sound_mode_round_trip() {
        let set = Request::SetSoundMode(SoundMode::Ambient { level: 8, voice: true }).encode(V1).unwrap();
        assert_eq!(set, vec![0x68, 0x02, 0x11, 0x02, 0x00, 0x01, 0x01, 8]);
        let mut reply = set.clone();
        reply[0] = 0x67;
        assert_eq!(parse(&reply, V1), Some(Event::SoundMode(SoundMode::Ambient { level: 8, voice: true })));
        let mut nc = Request::SetSoundMode(SoundMode::NoiseCancelling).encode(V1).unwrap();
        nc[0] = 0x67;
        assert_eq!(parse(&nc, V1), Some(Event::SoundMode(SoundMode::NoiseCancelling)));
    }

    #[test]
    fn earbud_battery_reads_levels_and_treats_zero_as_not_reporting() {
        // Captured from a WF-1000XM5: longer than the documented layout.
        let r = [0x23, 0x09, 0x64, 0x00, 0x00, 0x00, 0x64, 0x64];
        assert_eq!(
            parse(&r, V2),
            Some(Event::Battery(Battery::Earbuds {
                left: Level { percent: Some(100), charging: false },
                right: Level { percent: None, charging: false },
            }))
        );
        let case = [0x23, 0x0A, 0x1E, 0x01, 0x1E];
        assert_eq!(parse(&case, V2), Some(Event::Battery(Battery::Case(Level { percent: Some(30), charging: true }))));
        let dual2 = [0x25, 0x01, 50, 1, 40, 0];
        assert!(matches!(parse(&dual2, V2), Some(Event::Battery(Battery::Earbuds { .. }))));
    }

    #[test]
    fn battery_request_sub_types() {
        assert_eq!(Request::GetBattery(BatteryKind::Dual2).encode(V2).unwrap(), vec![0x22, 0x01]);
        assert_eq!(Request::GetBattery(BatteryKind::Case).encode(V2).unwrap(), vec![0x22, 0x0A]);
        assert_eq!(Request::GetBattery(BatteryKind::Single).encode(V1).unwrap(), vec![0x10, 0x00]);
        assert_eq!(
            Request::GetBattery(BatteryKind::Dual).reply_key(V2),
            Some(ReplyKey { command: 0x23, sub: Some(0x09) })
        );
    }

    #[test]
    fn equalizer_encodes_offsets_and_parses_bands() {
        let bands = EqBands { clear_bass: -3, bands: [0, 2, 4, -10, 15] };
        assert_eq!(
            Request::SetEqManual(bands).encode(V2).unwrap(),
            vec![0x58, 0x00, 0xA0, 0x06, 7, 10, 12, 14, 0, 20]
        );
        assert_eq!(Request::SetEqPreset(EqPreset::Bright).encode(V2).unwrap(), vec![0x58, 0x00, 0x10, 0x00]);
        assert_eq!(Request::SetEqPreset(EqPreset::Manual).encode(V1).unwrap()[2], 0xFF);
        let reply = [0x57, 0x00, 0xA0, 0x06, 7, 10, 12, 14, 0, 20];
        assert_eq!(
            parse(&reply, V2),
            Some(Event::Eq { preset: EqPreset::Manual, bands: Some(EqBands { clear_bass: -3, bands: [0, 2, 4, -10, 10] }) })
        );
        assert_eq!(parse(&[0x57, 0x00, 0x16], V2), Some(Event::Eq { preset: EqPreset::BassBoost, bands: None }));
    }

    #[test]
    fn feature_toggles_use_inverted_bytes_on_v2() {
        assert_eq!(Request::SetSpeakToChat(true).encode(V2).unwrap(), vec![0xF8, 0x0C, 0x00, 0x01]);
        assert_eq!(parse(&[0xF7, 0x0C, 0x00], V2), Some(Event::SpeakToChat(true)));
        assert_eq!(Request::SetAdaptiveVolume(false).encode(V2).unwrap(), vec![0xF8, 0x0A, 0x01]);
        assert_eq!(parse(&[0xF7, 0x0A, 0x01], V2), Some(Event::AdaptiveVolume(false)));
        assert_eq!(Request::GetAdaptiveVolume.encode(V1), None);
        assert_eq!(Request::SetDsee(true).encode(V2).unwrap(), vec![0xE8, 0x01, 0x01]);
        assert_eq!(parse(&[0xE7, 0x01, 0x01], V2), Some(Event::Dsee(true)));
    }

    #[test]
    fn auto_power_off_codes() {
        assert_eq!(Request::SetAutoPowerOff(AutoPowerOff::Never).encode(V2).unwrap(), vec![0x28, 0x05, 0x11, 0x00]);
        assert_eq!(parse(&[0x27, 0x05, 0x02, 0x02], V2), Some(Event::AutoPowerOff(AutoPowerOff::After1Hour)));
        assert_eq!(parse(&[0x27, 0x05, 0x99, 0x99], V2), None);
    }

    #[test]
    fn firmware_codec_and_init() {
        let mut fw = vec![0x05, 0x02, 0x05];
        fw.extend(b"1.2.0");
        assert_eq!(parse(&fw, V2), Some(Event::Firmware("1.2.0".into())));
        assert_eq!(parse(&[0x13, 0x02, 0x02], V2), Some(Event::Codec(Codec::Aac)));
        assert_eq!(parse(&[0x01, 0x00, 0, 0, 0, 2, 0x00, 0x00], V2), Some(Event::Init { table2: true }));
        assert_eq!(Request::GetCodec.reply_key(V2), Some(ReplyKey { command: 0x13, sub: None }));
    }

    #[test]
    fn sets_have_no_reply_key_and_keys_match_payloads() {
        assert_eq!(Request::SetDsee(true).reply_key(V2), None);
        let k = Request::GetSoundMode.reply_key(V2).unwrap();
        assert!(k.matches(&[0x67, 0x17, 1]));
        assert!(!k.matches(&[0x67, 0x19, 1]));
    }

    #[test]
    fn garbage_never_panics() {
        for len in 0..12 {
            for cmd in 0..=255u8 {
                let mut p = vec![cmd];
                p.extend(std::iter::repeat(0xFF).take(len));
                let _ = parse(&p, V1);
                let _ = parse(&p, V2);
            }
        }
    }
}
