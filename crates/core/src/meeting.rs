//! Meeting Mode: protects music volume and quality while another app uses a microphone.
//! It changes Windows settings only, and puts them back when the meeting ends.

use serde::{Deserialize, Serialize};

/// Windows' "when Windows detects communications activity" setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ducking {
    MuteOthers,
    /// Reduce others by 80%, the Windows default.
    Reduce80,
    Reduce50,
    DoNothing,
}

impl Ducking {
    pub fn to_registry(self) -> u32 {
        match self {
            Ducking::MuteOthers => 0,
            Ducking::Reduce80 => 1,
            Ducking::Reduce50 => 2,
            Ducking::DoNothing => 3,
        }
    }

    /// Unknown or missing values mean the Windows default.
    pub fn from_registry(v: Option<u32>) -> Self {
        match v {
            Some(0) => Ducking::MuteOthers,
            Some(2) => Ducking::Reduce50,
            Some(3) => Ducking::DoNothing,
            _ => Ducking::Reduce80,
        }
    }
}

/// A capture endpoint Windows can use as the Meeting Mic.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mic {
    pub id: String,
    pub name: String,
    /// The mic is the Device's own (Bluetooth hands-free), which forces the Call Profile.
    pub is_headset: bool,
}

/// The parts of Windows that Meeting Mode changes.
pub trait AudioSystem {
    fn ducking(&self) -> std::io::Result<Ducking>;
    fn set_ducking(&mut self, value: Ducking) -> std::io::Result<()>;
    fn microphones(&self) -> std::io::Result<Vec<Mic>>;
    /// The default communications capture device.
    fn call_mic(&self) -> std::io::Result<Option<String>>;
    fn set_call_mic(&mut self, id: &str) -> std::io::Result<()>;
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MeetingSettings {
    /// The home-screen switch.
    pub enabled: bool,
    /// Turn on only while another app uses a mic. When off, Meeting Mode is on whenever enabled.
    pub automatic: bool,
    /// Turn Windows Ducking off during meetings.
    pub keep_volume: bool,
    /// The Meeting Mic, by endpoint id. `None` leaves Windows' choice alone.
    pub meeting_mic: Option<String>,
}

impl Default for MeetingSettings {
    fn default() -> Self {
        Self { enabled: true, automatic: true, keep_volume: true, meeting_mic: None }
    }
}

/// Windows settings as they were before Meeting Mode changed them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Saved {
    pub ducking: Option<Ducking>,
    pub call_mic: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transition {
    Started,
    Ended,
}

#[derive(Debug, Default)]
pub struct MeetingMode {
    saved: Option<Saved>,
}

impl MeetingMode {
    /// Resumes after a restart: `saved` is what was stored the last time Meeting Mode started.
    pub fn resume(saved: Option<Saved>) -> Self {
        Self { saved }
    }

    pub fn is_active(&self) -> bool {
        self.saved.is_some()
    }

    /// What must be persisted so a crash during a meeting can still restore Windows.
    pub fn saved(&self) -> Option<&Saved> {
        self.saved.as_ref()
    }

    pub fn should_be_active(settings: &MeetingSettings, mic_in_use: bool) -> bool {
        settings.enabled && (!settings.automatic || mic_in_use)
    }

    /// Brings Windows in line with the settings. Call whenever settings change or mic use changes.
    pub fn update(
        &mut self,
        settings: &MeetingSettings,
        mic_in_use: bool,
        audio: &mut dyn AudioSystem,
    ) -> std::io::Result<Option<Transition>> {
        let want = Self::should_be_active(settings, mic_in_use);
        match (want, self.is_active()) {
            (true, false) => {
                self.start(settings, audio)?;
                Ok(Some(Transition::Started))
            }
            (false, true) => {
                self.end(audio)?;
                Ok(Some(Transition::Ended))
            }
            _ => Ok(None),
        }
    }

    fn start(&mut self, settings: &MeetingSettings, audio: &mut dyn AudioSystem) -> std::io::Result<()> {
        // Record each change as soon as it is made, so a later failure still restores it.
        let saved = self.saved.insert(Saved { ducking: None, call_mic: None });
        if settings.keep_volume {
            let current = audio.ducking()?;
            if current != Ducking::DoNothing {
                audio.set_ducking(Ducking::DoNothing)?;
                saved.ducking = Some(current);
            }
        }
        if let Some(target) = &settings.meeting_mic {
            let exists = audio.microphones()?.iter().any(|m| &m.id == target);
            let current = audio.call_mic()?;
            if exists && current.as_ref() != Some(target) {
                audio.set_call_mic(target)?;
                saved.call_mic = current;
            }
        }
        Ok(())
    }

    /// Puts back exactly what Meeting Mode changed, and nothing else.
    pub fn end(&mut self, audio: &mut dyn AudioSystem) -> std::io::Result<()> {
        let Some(saved) = self.saved.take() else { return Ok(()) };
        if let Some(d) = saved.ducking {
            audio.set_ducking(d)?;
        }
        if let Some(id) = saved.call_mic {
            audio.set_call_mic(&id)?;
        }
        Ok(())
    }
}

/// Picks the mic to suggest as the Meeting Mic: the first one that is not a headset.
pub fn suggest_meeting_mic(mics: &[Mic]) -> Option<&Mic> {
    mics.iter().find(|m| !m.is_headset)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeAudio {
        ducking: Ducking,
        call_mic: Option<String>,
        mics: Vec<Mic>,
        writes: usize,
        fail_mic_switch: bool,
    }

    impl FakeAudio {
        fn new() -> Self {
            Self {
                ducking: Ducking::Reduce80,
                call_mic: Some("headset".into()),
                mics: vec![
                    Mic { id: "headset".into(), name: "Headset (WF-C710N)".into(), is_headset: true },
                    Mic { id: "laptop".into(), name: "Microphone Array".into(), is_headset: false },
                ],
                writes: 0,
                fail_mic_switch: false,
            }
        }
    }

    impl AudioSystem for FakeAudio {
        fn ducking(&self) -> std::io::Result<Ducking> {
            Ok(self.ducking)
        }
        fn set_ducking(&mut self, value: Ducking) -> std::io::Result<()> {
            self.ducking = value;
            self.writes += 1;
            Ok(())
        }
        fn microphones(&self) -> std::io::Result<Vec<Mic>> {
            Ok(self.mics.clone())
        }
        fn call_mic(&self) -> std::io::Result<Option<String>> {
            Ok(self.call_mic.clone())
        }
        fn set_call_mic(&mut self, id: &str) -> std::io::Result<()> {
            if self.fail_mic_switch {
                return Err(std::io::Error::other("mic switch refused"));
            }
            self.call_mic = Some(id.into());
            self.writes += 1;
            Ok(())
        }
    }

    fn settings() -> MeetingSettings {
        MeetingSettings { meeting_mic: Some("laptop".into()), ..Default::default() }
    }

    #[test]
    fn a_failed_mic_switch_still_remembers_the_ducking_it_changed() {
        let mut audio = FakeAudio::new();
        audio.fail_mic_switch = true;
        let mut mm = MeetingMode::default();
        assert!(mm.update(&settings(), true, &mut audio).is_err());
        assert_eq!(audio.ducking, Ducking::DoNothing);
        assert!(mm.is_active(), "something was changed, so there is something to restore");
        audio.fail_mic_switch = false;
        mm.end(&mut audio).unwrap();
        assert_eq!(audio.ducking, Ducking::Reduce80);
        assert_eq!(audio.call_mic.as_deref(), Some("headset"), "the mic was never changed");
    }

    #[test]
    fn starts_when_a_mic_is_in_use_and_restores_after() {
        let mut audio = FakeAudio::new();
        let mut mm = MeetingMode::default();
        assert_eq!(mm.update(&settings(), false, &mut audio).unwrap(), None);
        assert_eq!(mm.update(&settings(), true, &mut audio).unwrap(), Some(Transition::Started));
        assert_eq!(audio.ducking, Ducking::DoNothing);
        assert_eq!(audio.call_mic.as_deref(), Some("laptop"));
        assert_eq!(mm.update(&settings(), true, &mut audio).unwrap(), None, "no repeated writes");
        assert_eq!(mm.update(&settings(), false, &mut audio).unwrap(), Some(Transition::Ended));
        assert_eq!(audio.ducking, Ducking::Reduce80);
        assert_eq!(audio.call_mic.as_deref(), Some("headset"));
    }

    #[test]
    fn without_automatic_it_stays_on_while_enabled() {
        let s = MeetingSettings { automatic: false, ..settings() };
        assert!(MeetingMode::should_be_active(&s, false));
        let off = MeetingSettings { enabled: false, ..s };
        assert!(!MeetingMode::should_be_active(&off, true));
    }

    #[test]
    fn leaves_alone_what_was_already_right() {
        let mut audio = FakeAudio::new();
        audio.ducking = Ducking::DoNothing;
        audio.call_mic = Some("laptop".into());
        let mut mm = MeetingMode::default();
        mm.update(&settings(), true, &mut audio).unwrap();
        mm.update(&settings(), false, &mut audio).unwrap();
        assert_eq!(audio.writes, 0);
        assert_eq!(audio.ducking, Ducking::DoNothing, "the user's own choice is not undone");
    }

    #[test]
    fn ignores_a_meeting_mic_that_is_gone() {
        let mut audio = FakeAudio::new();
        let s = MeetingSettings { meeting_mic: Some("usb-mic".into()), ..Default::default() };
        let mut mm = MeetingMode::default();
        mm.update(&s, true, &mut audio).unwrap();
        assert_eq!(audio.call_mic.as_deref(), Some("headset"));
    }

    #[test]
    fn resumed_state_restores_after_a_crash() {
        let mut audio = FakeAudio::new();
        audio.ducking = Ducking::DoNothing;
        let mut mm = MeetingMode::resume(Some(Saved { ducking: Some(Ducking::Reduce50), call_mic: None }));
        mm.update(&settings(), false, &mut audio).unwrap();
        assert_eq!(audio.ducking, Ducking::Reduce50);
    }

    #[test]
    fn registry_values_and_mic_suggestion() {
        assert_eq!(Ducking::from_registry(None), Ducking::Reduce80);
        assert_eq!(Ducking::from_registry(Some(3)), Ducking::DoNothing);
        assert_eq!(Ducking::DoNothing.to_registry(), 3);
        assert_eq!(suggest_meeting_mic(&FakeAudio::new().mics).unwrap().id, "laptop");
    }
}
