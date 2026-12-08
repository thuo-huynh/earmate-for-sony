//! A command/reply session over a byte transport, handling sequence numbers and acknowledgements.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use earmate_protocol::{parse, DataType, Event, Frame, FrameDecoder, ProtocolVersion, Request};

/// A bidirectional byte stream to the Device (an RFCOMM socket in the app, a fake in tests).
pub trait Transport: Send {
    fn send(&mut self, bytes: &[u8]) -> std::io::Result<()>;
    /// Waits up to `timeout` for bytes. `Ok(None)` means nothing arrived in time.
    fn recv(&mut self, timeout: Duration) -> std::io::Result<Option<Vec<u8>>>;
}

#[derive(Debug)]
pub enum SessionError {
    /// The device did not answer in time; usually it does not support the request.
    Timeout,
    /// This protocol version has no such command.
    Unsupported,
    Io(std::io::Error),
}

impl std::fmt::Display for SessionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SessionError::Timeout => f.write_str("the headphones did not answer in time"),
            SessionError::Unsupported => f.write_str("not supported by this protocol version"),
            SessionError::Io(e) => write!(f, "connection error: {e}"),
        }
    }
}

impl std::error::Error for SessionError {}

impl From<std::io::Error> for SessionError {
    fn from(e: std::io::Error) -> Self {
        SessionError::Io(e)
    }
}

pub type Result<T> = std::result::Result<T, SessionError>;

pub struct Session<T: Transport> {
    transport: T,
    version: ProtocolVersion,
    seq: u8,
    decoder: FrameDecoder,
    /// Events that arrived while waiting for something else (Live Sync notifications).
    notifications: VecDeque<Event>,
    timeout: Duration,
}

impl<T: Transport> Session<T> {
    pub fn new(transport: T, version: ProtocolVersion) -> Self {
        Self {
            transport,
            version,
            seq: 0,
            decoder: FrameDecoder::new(),
            notifications: VecDeque::new(),
            timeout: Duration::from_millis(1500),
        }
    }

    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    pub fn version(&self) -> ProtocolVersion {
        self.version
    }

    /// Sends a request. For a GET, returns the parsed reply; for a SET, `None` once acknowledged.
    pub fn request(&mut self, req: &Request) -> Result<Option<Event>> {
        let payload = req.encode(self.version).ok_or(SessionError::Unsupported)?;
        let frame = Frame::new(DataType::Mdr, self.seq, payload);
        let bytes = frame.encode().map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidInput, e))?;
        self.transport.send(&bytes)?;

        let key = req.reply_key(self.version);
        let deadline = Instant::now() + self.timeout;
        let mut acked = false;
        loop {
            let Some(frame) = self.read_frame(deadline)? else {
                return Err(SessionError::Timeout);
            };
            if frame.data_type == DataType::Ack {
                self.seq = frame.seq;
                acked = true;
                if key.is_none() {
                    return Ok(None);
                }
                continue;
            }
            if frame.data_type != DataType::Mdr {
                continue;
            }
            match key {
                Some(k) if k.matches(&frame.payload) => {
                    if let Some(ev) = parse(&frame.payload, self.version) {
                        return Ok(Some(ev));
                    }
                    // Matched but unusable (e.g. a zeroed reply): treat as no answer.
                    if acked {
                        return Err(SessionError::Timeout);
                    }
                }
                _ => {
                    if let Some(ev) = parse(&frame.payload, self.version) {
                        self.notifications.push_back(ev);
                    }
                }
            }
        }
    }

    /// Collects notifications for up to `timeout`, returning as soon as at least one is available.
    pub fn poll(&mut self, timeout: Duration) -> Result<Vec<Event>> {
        if self.notifications.is_empty() {
            let deadline = Instant::now() + timeout;
            while let Some(frame) = self.read_frame(deadline)? {
                if frame.data_type == DataType::Mdr {
                    if let Some(ev) = parse(&frame.payload, self.version) {
                        self.notifications.push_back(ev);
                        break;
                    }
                }
            }
        }
        Ok(self.notifications.drain(..).collect())
    }

    /// Reads one frame, acknowledging device frames that need it. `None` at the deadline.
    fn read_frame(&mut self, deadline: Instant) -> Result<Option<Frame>> {
        loop {
            while let Some(res) = self.decoder.next_frame() {
                let Ok(frame) = res else { continue };
                if frame.data_type.needs_ack() {
                    let ack = Frame::ack_for(frame.seq).encode().expect("an empty ack always fits");
                    self.transport.send(&ack)?;
                }
                return Ok(Some(frame));
            }
            let now = Instant::now();
            if now >= deadline {
                return Ok(None);
            }
            match self.transport.recv(deadline - now)? {
                Some(bytes) => self.decoder.push(&bytes),
                None => return Ok(None),
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod fake {
    use super::*;
    use std::sync::{Arc, Mutex};

    /// A scripted device: for each payload it receives, it answers with an ACK and the scripted reply.
    #[derive(Clone, Default)]
    pub struct FakeDevice {
        pub inner: Arc<Mutex<FakeState>>,
    }

    #[derive(Default)]
    pub struct FakeState {
        pub replies: Vec<(Vec<u8>, Vec<Vec<u8>>)>,
        pub sent: Vec<Frame>,
        pub outbox: VecDeque<u8>,
        pub device_seq: u8,
    }

    impl FakeDevice {
        pub fn new() -> Self {
            Self::default()
        }

        /// When the host sends `request`, answer with `replies` (each a payload) after the ACK.
        pub fn on(&self, request: &[u8], replies: &[&[u8]]) -> &Self {
            self.inner
                .lock()
                .unwrap()
                .replies
                .push((request.to_vec(), replies.iter().map(|r| r.to_vec()).collect()));
            self
        }

        /// A notification the device sends on the next read, before anything else.
        pub fn notify(&self, payload: &[u8]) {
            let mut s = self.inner.lock().unwrap();
            let seq = s.device_seq;
            s.device_seq ^= 1;
            let bytes = Frame::new(DataType::Mdr, seq, payload.to_vec()).encode().unwrap();
            s.outbox.extend(bytes);
        }

        pub fn sent_payloads(&self) -> Vec<Vec<u8>> {
            self.inner
                .lock()
                .unwrap()
                .sent
                .iter()
                .filter(|f| f.data_type == DataType::Mdr)
                .map(|f| f.payload.clone())
                .collect()
        }

        pub fn sent_acks(&self) -> usize {
            self.inner.lock().unwrap().sent.iter().filter(|f| f.data_type == DataType::Ack).count()
        }
    }

    impl Transport for FakeDevice {
        fn send(&mut self, bytes: &[u8]) -> std::io::Result<()> {
            let mut d = FrameDecoder::new();
            d.push(bytes);
            let frame = d.next_frame().unwrap().unwrap();
            let mut s = self.inner.lock().unwrap();
            s.sent.push(frame.clone());
            if frame.data_type != DataType::Mdr {
                return Ok(());
            }
            let ack = Frame::ack_for(frame.seq).encode().unwrap();
            s.outbox.extend(ack);
            let replies = s
                .replies
                .iter()
                .find(|(req, _)| *req == frame.payload)
                .map(|(_, r)| r.clone())
                .unwrap_or_default();
            for r in replies {
                let seq = s.device_seq;
                s.device_seq ^= 1;
                let bytes = Frame::new(DataType::Mdr, seq, r).encode().unwrap();
                s.outbox.extend(bytes);
            }
            Ok(())
        }

        fn recv(&mut self, _timeout: Duration) -> std::io::Result<Option<Vec<u8>>> {
            let mut s = self.inner.lock().unwrap();
            if s.outbox.is_empty() {
                return Ok(None);
            }
            // Deliver in small chunks to exercise reassembly.
            let n = s.outbox.len().min(5);
            Ok(Some(s.outbox.drain(..n).collect()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fake::FakeDevice;
    use super::*;
    use earmate_protocol::{SoundMode, ProtocolVersion::V2};

    fn session(dev: &FakeDevice) -> Session<FakeDevice> {
        Session::new(dev.clone(), V2).with_timeout(Duration::from_millis(50))
    }

    #[test]
    fn get_returns_the_matching_reply() {
        let dev = FakeDevice::new();
        dev.on(&[0x66, 0x17], &[&[0x67, 0x17, 0x01, 0x01, 0x01, 0x00, 0x05]]);
        let ev = session(&dev).request(&Request::GetSoundMode).unwrap();
        assert_eq!(ev, Some(Event::SoundMode(SoundMode::Ambient { level: 5, voice: false })));
    }

    #[test]
    fn set_completes_on_ack_and_follows_the_device_sequence() {
        let dev = FakeDevice::new();
        let mut s = session(&dev);
        assert_eq!(s.request(&Request::SetDsee(true)).unwrap(), None);
        s.request(&Request::SetDsee(false)).unwrap();
        let sent = dev.inner.lock().unwrap().sent.iter().filter(|f| f.data_type == DataType::Mdr).map(|f| f.seq).collect::<Vec<_>>();
        assert_eq!(sent, vec![0, 1], "seq comes from the previous ACK");
    }

    #[test]
    fn unrelated_frames_become_notifications_and_are_acked() {
        let dev = FakeDevice::new();
        dev.on(&[0x66, 0x17], &[&[0x25, 0x01, 50, 0, 60, 0], &[0x67, 0x17, 0x01, 0x00, 0x00, 0x00, 0x01]]);
        let mut s = session(&dev);
        assert_eq!(s.request(&Request::GetSoundMode).unwrap(), Some(Event::SoundMode(SoundMode::Off)));
        assert_eq!(dev.sent_acks(), 2, "both device frames are acknowledged");
        let notes = s.poll(Duration::from_millis(10)).unwrap();
        assert!(matches!(notes.as_slice(), [Event::Battery(_)]));
    }

    #[test]
    fn missing_reply_times_out() {
        let dev = FakeDevice::new();
        assert!(matches!(session(&dev).request(&Request::GetCodec), Err(SessionError::Timeout)));
    }

    #[test]
    fn unsupported_requests_are_not_sent() {
        let dev = FakeDevice::new();
        let mut s = Session::new(dev.clone(), ProtocolVersion::V1);
        assert!(matches!(s.request(&Request::GetAdaptiveVolume), Err(SessionError::Unsupported)));
        assert!(dev.sent_payloads().is_empty());
    }

    #[test]
    fn poll_picks_up_live_sync_notifications() {
        let dev = FakeDevice::new();
        dev.notify(&[0x69, 0x17, 0x01, 0x01, 0x00, 0x00, 0x01]);
        let mut s = session(&dev);
        assert_eq!(s.poll(Duration::from_millis(10)).unwrap(), vec![Event::SoundMode(SoundMode::NoiseCancelling)]);
        assert_eq!(dev.sent_acks(), 1);
        assert!(s.poll(Duration::from_millis(1)).unwrap().is_empty());
    }
}

impl<T: Transport + ?Sized> Transport for Box<T> {
    fn send(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        (**self).send(bytes)
    }

    fn recv(&mut self, timeout: Duration) -> std::io::Result<Option<Vec<u8>>> {
        (**self).recv(timeout)
    }
}
