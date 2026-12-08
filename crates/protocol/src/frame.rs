//! Wire framing: `0x3E <escaped(type seq len[4 BE] payload checksum)> 0x3C`.

const START: u8 = 0x3E;
const END: u8 = 0x3C;
const ESCAPE: u8 = 0x3D;
/// The largest frame the headphones accept in one write.
pub const MAX_FRAME_SIZE: usize = 2048;

/// The kind of frame, carried in the first byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataType {
    Data,
    Ack,
    /// Command table 1, used for almost every setting.
    Mdr,
    /// Command table 2 (v2 only): multipoint and paired-device management.
    Mdr2,
    Other(u8),
}

impl DataType {
    pub fn to_byte(self) -> u8 {
        match self {
            DataType::Data => 0,
            DataType::Ack => 1,
            DataType::Mdr => 12,
            DataType::Mdr2 => 14,
            DataType::Other(b) => b,
        }
    }

    pub fn from_byte(b: u8) -> Self {
        match b {
            0 => DataType::Data,
            1 => DataType::Ack,
            12 => DataType::Mdr,
            14 => DataType::Mdr2,
            other => DataType::Other(other),
        }
    }

    /// Frames of these types are retransmitted by the device until the host acknowledges them.
    pub fn needs_ack(self) -> bool {
        matches!(self, DataType::Mdr | DataType::Mdr2)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub data_type: DataType,
    pub seq: u8,
    pub payload: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrameError {
    TooShort,
    BadEscape,
    LengthMismatch,
    BadChecksum,
    TooLarge,
}

impl std::fmt::Display for FrameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let msg = match self {
            FrameError::TooShort => "frame shorter than its header",
            FrameError::BadEscape => "invalid escape sequence",
            FrameError::LengthMismatch => "declared length does not match the data",
            FrameError::BadChecksum => "checksum mismatch",
            FrameError::TooLarge => "frame exceeds the maximum size",
        };
        f.write_str(msg)
    }
}

impl std::error::Error for FrameError {}

impl Frame {
    pub fn new(data_type: DataType, seq: u8, payload: Vec<u8>) -> Self {
        Self { data_type, seq, payload }
    }

    /// An acknowledgement for a frame the device sent with sequence number `seq`.
    pub fn ack_for(seq: u8) -> Self {
        Self::new(DataType::Ack, 1u8.wrapping_sub(seq) & 1, Vec::new())
    }

    pub fn encode(&self) -> Result<Vec<u8>, FrameError> {
        let mut body = Vec::with_capacity(self.payload.len() + 7);
        body.push(self.data_type.to_byte());
        body.push(self.seq);
        body.extend_from_slice(&(self.payload.len() as u32).to_be_bytes());
        body.extend_from_slice(&self.payload);
        body.push(checksum(&body));

        let mut out = Vec::with_capacity(body.len() + 4);
        out.push(START);
        for b in body {
            match b {
                0x3C | 0x3D | 0x3E => {
                    out.push(ESCAPE);
                    out.push(b & 0xEF);
                }
                _ => out.push(b),
            }
        }
        out.push(END);
        if out.len() > MAX_FRAME_SIZE {
            return Err(FrameError::TooLarge);
        }
        Ok(out)
    }

    /// Decodes the bytes between the start and end markers.
    pub fn decode_inner(escaped: &[u8]) -> Result<Self, FrameError> {
        let mut body = Vec::with_capacity(escaped.len());
        let mut iter = escaped.iter();
        while let Some(&b) = iter.next() {
            if b == ESCAPE {
                let &next = iter.next().ok_or(FrameError::BadEscape)?;
                match next {
                    0x2C | 0x2D | 0x2E => body.push(next | 0x10),
                    _ => return Err(FrameError::BadEscape),
                }
            } else {
                body.push(b);
            }
        }
        if body.len() < 7 {
            return Err(FrameError::TooShort);
        }
        let len = u32::from_be_bytes([body[2], body[3], body[4], body[5]]) as usize;
        if len != body.len() - 7 {
            return Err(FrameError::LengthMismatch);
        }
        let sum_at = 6 + len;
        if body[sum_at] != checksum(&body[..sum_at]) {
            return Err(FrameError::BadChecksum);
        }
        Ok(Self {
            data_type: DataType::from_byte(body[0]),
            seq: body[1],
            payload: body[6..sum_at].to_vec(),
        })
    }
}

fn checksum(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0u8, |acc, b| acc.wrapping_add(*b))
}

/// Splits a byte stream into frames. Bytes may arrive in any chunking.
#[derive(Default)]
pub struct FrameDecoder {
    buf: Vec<u8>,
}

impl FrameDecoder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, bytes: &[u8]) {
        self.buf.extend_from_slice(bytes);
        if self.buf.len() > MAX_FRAME_SIZE * 4 {
            // Garbage with no frame end in sight: keep only the tail.
            let keep = self.buf.len() - MAX_FRAME_SIZE;
            self.buf.drain(..keep);
        }
    }

    /// Returns the next complete frame, if any. Bytes before a start marker are discarded.
    pub fn next_frame(&mut self) -> Option<Result<Frame, FrameError>> {
        let start = self.buf.iter().position(|&b| b == START)?;
        if start > 0 {
            self.buf.drain(..start);
        }
        let end = self.buf.iter().skip(1).position(|&b| b == END)? + 1;
        let inner: Vec<u8> = self.buf[1..end].to_vec();
        self.buf.drain(..=end);
        Some(Frame::decode_inner(&inner))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_a_known_init_frame() {
        // 0c 00 00000002 00 00 + checksum 0x0e
        let f = Frame::new(DataType::Mdr, 0, vec![0x00, 0x00]);
        assert_eq!(
            f.encode().unwrap(),
            vec![0x3E, 0x0C, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x0E, 0x3C]
        );
    }

    #[test]
    fn escapes_marker_bytes_in_the_body() {
        let f = Frame::new(DataType::Mdr, 0, vec![0x3C, 0x3D, 0x3E]);
        let enc = f.encode().unwrap();
        let inner = &enc[1..enc.len() - 1];
        assert!(!inner.contains(&0x3C) && !inner.contains(&0x3E));
        assert!(inner.windows(2).any(|w| w == [0x3D, 0x2C]));
        assert!(inner.windows(2).any(|w| w == [0x3D, 0x2D]));
        assert!(inner.windows(2).any(|w| w == [0x3D, 0x2E]));
    }

    #[test]
    fn round_trips_any_payload() {
        for payload in [vec![], vec![0x68, 0x17, 0x01, 0x01, 0x00, 0x00, 0x14], (0..=255u8).collect()] {
            let f = Frame::new(DataType::Mdr2, 1, payload);
            let enc = f.encode().unwrap();
            assert_eq!(Frame::decode_inner(&enc[1..enc.len() - 1]).unwrap(), f);
        }
    }

    #[test]
    fn rejects_bad_checksum_and_length() {
        let mut enc = Frame::new(DataType::Mdr, 0, vec![1, 2, 3]).encode().unwrap();
        let n = enc.len();
        enc[n - 2] ^= 0x01;
        assert_eq!(Frame::decode_inner(&enc[1..n - 1]), Err(FrameError::BadChecksum));
        assert_eq!(Frame::decode_inner(&[0x0C, 0, 0, 0, 0, 9, 0]), Err(FrameError::LengthMismatch));
        assert_eq!(Frame::decode_inner(&[0x0C, 0]), Err(FrameError::TooShort));
        assert_eq!(Frame::decode_inner(&[0x3D, 0x01]), Err(FrameError::BadEscape));
    }

    #[test]
    fn ack_toggles_the_sequence_bit() {
        assert_eq!(Frame::ack_for(0).seq, 1);
        assert_eq!(Frame::ack_for(1).seq, 0);
        assert_eq!(Frame::ack_for(0).data_type, DataType::Ack);
    }

    #[test]
    fn decoder_handles_split_and_back_to_back_frames() {
        let a = Frame::new(DataType::Mdr, 0, vec![0x01, 0x02]).encode().unwrap();
        let b = Frame::new(DataType::Ack, 1, vec![]).encode().unwrap();
        let mut stream = vec![0xFF, 0x00]; // noise before the first frame
        stream.extend(&a);
        stream.extend(&b);
        let mut d = FrameDecoder::new();
        let (first, rest) = stream.split_at(5);
        d.push(first);
        assert!(d.next_frame().is_none());
        d.push(rest);
        assert_eq!(d.next_frame().unwrap().unwrap().payload, vec![0x01, 0x02]);
        assert_eq!(d.next_frame().unwrap().unwrap().data_type, DataType::Ack);
        assert!(d.next_frame().is_none());
    }
}
