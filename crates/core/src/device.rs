//! The Device's state as the app knows it, and how to read and change it.

use earmate_protocol::{
    AutoPowerOff, Battery, BatteryKind, Codec, EqBands, EqPreset, Event, Level, ProtocolVersion, Request,
    SoundMode,
};

use crate::session::{Session, SessionError, Transport};

/// Battery levels. Fields stay `None` until the Device reports them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BatteryState {
    pub single: Option<Level>,
    pub left: Option<Level>,
    pub right: Option<Level>,
    pub case: Option<Level>,
}

impl BatteryState {
    pub fn is_earbuds(&self) -> bool {
        self.left.is_some() || self.right.is_some()
    }

    /// The lowest level among parts that are reporting (what a tray tooltip should show).
    pub fn lowest(&self) -> Option<u8> {
        [self.single, self.left, self.right]
            .into_iter()
            .flatten()
            .filter_map(|l| l.percent)
            .min()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Equalizer {
    pub preset: Option<EqPreset>,
    pub bands: Option<EqBands>,
}

/// Everything known about a connected Device. An `Option` that is `None` is a Capability the
/// Device has not reported, so the app hides its control.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceState {
    pub model: String,
    pub version: ProtocolVersion,
    pub battery: BatteryState,
    pub sound_mode: Option<SoundMode>,
    pub equalizer: Option<Equalizer>,
    pub dsee: Option<bool>,
    pub speak_to_chat: Option<bool>,
    pub adaptive_volume: Option<bool>,
    pub auto_power_off: Option<AutoPowerOff>,
    pub firmware: Option<String>,
    pub codec: Option<Codec>,
}

impl DeviceState {
    pub fn new(model: impl Into<String>, version: ProtocolVersion) -> Self {
        Self {
            model: model.into(),
            version,
            battery: BatteryState::default(),
            sound_mode: None,
            equalizer: None,
            dsee: None,
            speak_to_chat: None,
            adaptive_volume: None,
            auto_power_off: None,
            firmware: None,
            codec: None,
        }
    }

    /// Folds a reply or notification into the state.
    pub fn apply(&mut self, event: &Event) {
        match event {
            Event::Init { .. } => {}
            Event::Battery(Battery::Single(l)) => self.battery.single = Some(*l),
            Event::Battery(Battery::Earbuds { left, right }) => {
                self.battery.left = Some(*left);
                self.battery.right = Some(*right);
            }
            Event::Battery(Battery::Case(l)) => {
                // The case reports 0 while the earbuds are out of it; keep the last real value.
                if l.percent.is_some() || self.battery.case.is_none() {
                    self.battery.case = Some(*l);
                }
            }
            Event::SoundMode(m) => self.sound_mode = Some(*m),
            Event::Eq { preset, bands } => {
                let eq = self.equalizer.get_or_insert_with(Equalizer::default);
                eq.preset = Some(*preset);
                if bands.is_some() {
                    eq.bands = *bands;
                }
            }
            Event::Dsee(v) => self.dsee = Some(*v),
            Event::SpeakToChat(v) => self.speak_to_chat = Some(*v),
            Event::AdaptiveVolume(v) => self.adaptive_volume = Some(*v),
            Event::AutoPowerOff(v) => self.auto_power_off = Some(*v),
            Event::Firmware(v) => self.firmware = Some(v.clone()),
            Event::Codec(v) => self.codec = Some(*v),
        }
    }
}

/// A change the user asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    SoundMode(SoundMode),
    EqPreset(EqPreset),
    EqManual(EqBands),
    Dsee(bool),
    SpeakToChat(bool),
    AdaptiveVolume(bool),
    AutoPowerOff(AutoPowerOff),
}

impl Change {
    fn request(&self) -> Request {
        match self {
            Change::SoundMode(m) => Request::SetSoundMode(*m),
            Change::EqPreset(p) => Request::SetEqPreset(*p),
            Change::EqManual(b) => Request::SetEqManual(*b),
            Change::Dsee(v) => Request::SetDsee(*v),
            Change::SpeakToChat(v) => Request::SetSpeakToChat(*v),
            Change::AdaptiveVolume(v) => Request::SetAdaptiveVolume(*v),
            Change::AutoPowerOff(v) => Request::SetAutoPowerOff(*v),
        }
    }

    /// The state the Device will be in once the change is acknowledged.
    fn expected(&self) -> Event {
        match self {
            Change::SoundMode(m) => Event::SoundMode(*m),
            Change::EqPreset(p) => Event::Eq { preset: *p, bands: None },
            Change::EqManual(b) => Event::Eq { preset: EqPreset::Manual, bands: Some(*b) },
            Change::Dsee(v) => Event::Dsee(*v),
            Change::SpeakToChat(v) => Event::SpeakToChat(*v),
            Change::AdaptiveVolume(v) => Event::AdaptiveVolume(*v),
            Change::AutoPowerOff(v) => Event::AutoPowerOff(*v),
        }
    }
}

/// Talks to one connected Device and keeps its [`DeviceState`] current.
pub struct Device<T: Transport> {
    session: Session<T>,
    state: DeviceState,
    battery_kinds: Vec<BatteryKind>,
}

impl<T: Transport> Device<T> {
    /// Opens the control link: handshake, then reads every Capability the Device answers to.
    pub fn connect(session: Session<T>, model: impl Into<String>) -> Result<Self, SessionError> {
        let state = DeviceState::new(model, session.version());
        let mut dev = Self { session, state, battery_kinds: Vec::new() };
        dev.session.request(&Request::Init)?;
        dev.probe_battery()?;
        for req in [
            Request::GetSoundMode,
            Request::GetEq,
            Request::GetDsee,
            Request::GetSpeakToChat,
            Request::GetAdaptiveVolume,
            Request::GetAutoPowerOff,
            Request::GetFirmware,
            Request::GetCodec,
        ] {
            dev.get(&req)?;
        }
        Ok(dev)
    }

    pub fn state(&self) -> &DeviceState {
        &self.state
    }

    /// Sends a change and updates the state once the Device acknowledges it.
    pub fn change(&mut self, change: &Change) -> Result<(), SessionError> {
        self.session.request(&change.request())?;
        self.state.apply(&change.expected());
        if matches!(change, Change::EqPreset(_)) {
            // The preset's curve lives on the Device; read it back so the bands are right.
            self.get(&Request::GetEq)?;
        }
        Ok(())
    }

    /// Re-reads the battery levels.
    pub fn refresh_battery(&mut self) -> Result<(), SessionError> {
        for kind in self.battery_kinds.clone() {
            self.get(&Request::GetBattery(kind))?;
        }
        Ok(())
    }

    /// Applies any Live Sync notifications that arrive within `timeout`. Returns whether anything changed.
    pub fn poll(&mut self, timeout: std::time::Duration) -> Result<bool, SessionError> {
        let events = self.session.poll(timeout)?;
        let before = self.state.clone();
        for e in &events {
            self.state.apply(e);
        }
        Ok(before != self.state)
    }

    /// A GET whose absence is fine (the Device lacks that Capability). Connection errors still fail.
    fn get(&mut self, req: &Request) -> Result<bool, SessionError> {
        match self.session.request(req) {
            Ok(Some(ev)) => {
                self.state.apply(&ev);
                Ok(true)
            }
            Ok(None) | Err(SessionError::Timeout) | Err(SessionError::Unsupported) => Ok(false),
            Err(e) => Err(e),
        }
    }

    fn probe_battery(&mut self) -> Result<(), SessionError> {
        let candidates: &[BatteryKind] = match self.session.version() {
            ProtocolVersion::V2 => &[BatteryKind::Dual, BatteryKind::Dual2],
            ProtocolVersion::V1 => &[BatteryKind::Dual2],
        };
        for &kind in candidates {
            if self.get(&Request::GetBattery(kind))? {
                self.battery_kinds = vec![kind, BatteryKind::Case];
                self.get(&Request::GetBattery(BatteryKind::Case))?;
                return Ok(());
            }
        }
        if self.get(&Request::GetBattery(BatteryKind::Single))? {
            self.battery_kinds = vec![BatteryKind::Single];
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::fake::FakeDevice;
    use std::time::Duration;

    fn wf_c710n() -> FakeDevice {
        let dev = FakeDevice::new();
        dev.on(&[0x00, 0x00], &[&[0x01, 0x00, 0, 0, 0, 2, 0x00, 0x00]])
            .on(&[0x22, 0x01], &[&[0x23, 0x01, 80, 0, 75, 0]])
            .on(&[0x22, 0x0A], &[&[0x23, 0x0A, 40, 1]])
            .on(&[0x66, 0x17], &[&[0x67, 0x17, 0x01, 0x01, 0x00, 0x00, 0x01]])
            .on(&[0x56, 0x00], &[&[0x57, 0x00, 0x10, 0x06, 9, 10, 11, 12, 14, 15]])
            .on(&[0xE6, 0x01], &[&[0xE7, 0x01, 0x01]])
            .on(&[0x12, 0x02], &[&[0x13, 0x02, 0x02]]);
        dev
    }

    fn connect(dev: &FakeDevice) -> Device<FakeDevice> {
        let s = Session::new(dev.clone(), ProtocolVersion::V2).with_timeout(Duration::from_millis(30));
        Device::connect(s, "WF-C710N").unwrap()
    }

    #[test]
    fn connect_reads_reported_capabilities_and_skips_the_rest() {
        let d = connect(&wf_c710n());
        let s = d.state();
        assert_eq!(s.sound_mode, Some(SoundMode::NoiseCancelling));
        assert_eq!(s.battery.left.unwrap().percent, Some(80));
        assert_eq!(s.battery.case.unwrap().percent, Some(40));
        assert_eq!(s.battery.lowest(), Some(75));
        assert_eq!(s.dsee, Some(true));
        assert_eq!(s.codec, Some(Codec::Aac));
        assert_eq!(s.equalizer.as_ref().unwrap().preset, Some(EqPreset::Bright));
        assert_eq!(s.speak_to_chat, None, "not answered, so the control stays hidden");
        assert_eq!(s.adaptive_volume, None);
    }

    #[test]
    fn battery_probe_remembers_the_layout_that_answered() {
        let dev = wf_c710n();
        let mut d = connect(&dev);
        let before = dev.sent_payloads().len();
        d.refresh_battery().unwrap();
        let after: Vec<_> = dev.sent_payloads()[before..].to_vec();
        assert_eq!(after, vec![vec![0x22, 0x01], vec![0x22, 0x0A]]);
    }

    #[test]
    fn change_updates_state_after_ack() {
        let dev = wf_c710n();
        let mut d = connect(&dev);
        let m = SoundMode::Ambient { level: 12, voice: true };
        d.change(&Change::SoundMode(m)).unwrap();
        assert_eq!(d.state().sound_mode, Some(m));
        assert_eq!(dev.sent_payloads().last().unwrap(), &vec![0x68, 0x17, 0x01, 0x01, 0x01, 0x01, 12]);
    }

    #[test]
    fn choosing_a_preset_reads_back_its_curve() {
        let dev = wf_c710n();
        let mut d = connect(&dev);
        d.change(&Change::EqPreset(EqPreset::Bright)).unwrap();
        assert_eq!(dev.sent_payloads().last().unwrap(), &vec![0x56, 0x00]);
        assert!(d.state().equalizer.as_ref().unwrap().bands.is_some());
    }

    #[test]
    fn live_sync_applies_notifications() {
        let dev = wf_c710n();
        let mut d = connect(&dev);
        dev.notify(&[0x69, 0x17, 0x01, 0x00, 0x00, 0x00, 0x01]);
        assert!(d.poll(Duration::from_millis(10)).unwrap());
        assert_eq!(d.state().sound_mode, Some(SoundMode::Off));
        assert!(!d.poll(Duration::from_millis(1)).unwrap());
    }

    #[test]
    fn docked_case_reading_keeps_the_last_value() {
        let mut s = DeviceState::new("x", ProtocolVersion::V2);
        s.apply(&Event::Battery(Battery::Case(Level { percent: Some(40), charging: false })));
        s.apply(&Event::Battery(Battery::Case(Level { percent: None, charging: false })));
        assert_eq!(s.battery.case.unwrap().percent, Some(40));
    }
}
