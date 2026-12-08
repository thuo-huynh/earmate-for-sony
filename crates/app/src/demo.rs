//! A simulated WF-C710N, used with `--demo` and on platforms without Bluetooth support.
//! It answers like the real Device so the whole app can be tried without headphones.

use std::collections::VecDeque;
use std::time::Duration;

use earmate_core::protocol::{DataType, Frame, FrameDecoder};
use earmate_core::session::Transport;

pub struct DemoDevice {
    decoder: FrameDecoder,
    outbox: VecDeque<Vec<u8>>,
    seq: u8,
    ncasm: [u8; 4],
    eq: Vec<u8>,
    dsee: u8,
    stc: u8,
}

impl Default for DemoDevice {
    fn default() -> Self {
        Self {
            decoder: FrameDecoder::new(),
            outbox: VecDeque::new(),
            seq: 0,
            ncasm: [0x01, 0x00, 0x00, 0x01],
            eq: vec![0x10, 0x06, 9, 10, 11, 12, 14, 15],
            dsee: 1,
            stc: 1,
        }
    }
}

impl DemoDevice {
    fn reply(&mut self, payload: Vec<u8>) {
        let f = Frame::new(DataType::Mdr, self.seq, payload);
        self.seq ^= 1;
        self.outbox.push_back(f.encode().expect("small frame"));
    }

    fn handle(&mut self, p: &[u8]) {
        let r: Option<Vec<u8>> = match p {
            [0x00, ..] => Some(vec![0x01, 0x00, 0, 0, 0, 2, 0x00, 0x00]),
            [0x22, 0x01] => Some(vec![0x23, 0x01, 80, 0, 75, 0]),
            [0x22, 0x0A] => Some(vec![0x23, 0x0A, 40, 1]),
            [0x66, 0x17] => Some([&[0x67, 0x17, 0x01][..], &self.ncasm].concat()),
            [0x68, 0x17, 0x01, rest @ ..] if rest.len() == 4 => {
                self.ncasm.copy_from_slice(rest);
                None
            }
            [0x56, 0x00] => Some([&[0x57, 0x00][..], &self.eq].concat()),
            [0x58, 0x00, 0xA0, 0x06, bands @ ..] if bands.len() == 6 => {
                self.eq = [&[0xA0, 0x06][..], bands].concat();
                None
            }
            [0x58, 0x00, preset, 0x00] => {
                let curve: [u8; 6] = match *preset {
                    0x16 => [17, 14, 11, 10, 10, 10],
                    0x14 => [8, 10, 13, 15, 13, 11],
                    0x00 => [10; 6],
                    _ => [9, 10, 11, 12, 14, 15],
                };
                self.eq = [&[*preset, 0x06][..], &curve].concat();
                None
            }
            [0xE6, 0x01] => Some(vec![0xE7, 0x01, self.dsee]),
            [0xE8, 0x01, v] => {
                self.dsee = *v;
                None
            }
            [0xF6, 0x0C] => Some(vec![0xF7, 0x0C, self.stc]),
            [0xF8, 0x0C, v, ..] => {
                self.stc = *v;
                None
            }
            [0x26, 0x05] => Some(vec![0x27, 0x05, 0x01, 0x01]),
            [0x04, 0x02] => Some([&[0x05, 0x02, 5][..], b"1.0.2"].concat()),
            [0x12, 0x02] => Some(vec![0x13, 0x02, 0x02]),
            _ => None,
        };
        if let Some(r) = r {
            self.reply(r);
        }
    }
}

impl Transport for DemoDevice {
    fn send(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        self.decoder.push(bytes);
        while let Some(Ok(frame)) = self.decoder.next_frame() {
            if frame.data_type != DataType::Mdr {
                continue;
            }
            self.outbox.push_back(Frame::ack_for(frame.seq).encode().expect("ack"));
            self.handle(&frame.payload);
        }
        Ok(())
    }

    fn recv(&mut self, timeout: Duration) -> std::io::Result<Option<Vec<u8>>> {
        match self.outbox.pop_front() {
            Some(b) => Ok(Some(b)),
            None => {
                std::thread::sleep(timeout.min(Duration::from_millis(100)));
                Ok(None)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use earmate_core::device::{Change, Device};
    use earmate_core::protocol::{EqPreset, ProtocolVersion, SoundMode};
    use earmate_core::session::Session;

    #[test]
    fn demo_device_behaves_like_a_wf_c710n() {
        let s = Session::new(DemoDevice::default(), ProtocolVersion::V2).with_timeout(Duration::from_millis(300));
        let mut d = Device::connect(s, "WF-C710N").unwrap();
        assert_eq!(d.state().sound_mode, Some(SoundMode::NoiseCancelling));
        assert_eq!(d.state().battery.case.unwrap().percent, Some(40));
        d.change(&Change::EqPreset(EqPreset::BassBoost)).unwrap();
        assert_eq!(d.state().equalizer.as_ref().unwrap().bands.unwrap().clear_bass, 7);
        d.change(&Change::SoundMode(SoundMode::Ambient { level: 9, voice: true })).unwrap();
        assert_eq!(d.state().firmware.as_deref(), Some("1.0.2"));
    }
}
