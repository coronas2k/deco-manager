//! The bytes inside the control channel: outer frames and inner packets
//! (`docs/specifications/protocol/03-framing-and-exchange.md`).

use std::io::Read as _;

use flate2::read::ZlibDecoder;

use crate::LinkLost;

const VERSION: [u8; 2] = [1, 1];
const DATA_HEADER: usize = 16;
/// Limit for an inflated payload, and for a whole reply document.
pub(crate) const MAX_DOCUMENT: usize = 8 * 1024 * 1024;

pub(crate) const HEARTBEAT: [u8; 4] = [1, 1, 4, 0];

/// CRC-32 over the parts, with the four checksum bytes at `at` taken as
/// `5A6B7C8D` (DSC-004). Discovery datagrams and data frames share this rule.
pub(crate) fn checksum(message: &[u8], at: usize) -> u32 {
    let mut crc = crc32fast::Hasher::new();
    crc.update(&message[..at]);
    crc.update(&[0x5A, 0x6B, 0x7C, 0x8D]);
    crc.update(&message[at + 4..]);
    crc.finalize()
}

pub(crate) fn be32(bytes: &[u8], at: usize) -> u32 {
    u32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

pub(crate) fn be16(bytes: &[u8], at: usize) -> u16 {
    u16::from_be_bytes([bytes[at], bytes[at + 1]])
}

/// One data frame, uncompressed. `payload` is at most 65535 bytes (FRM-007).
pub(crate) fn data_frame(sequence: u32, payload: &[u8]) -> Vec<u8> {
    let length = u16::try_from(payload.len()).expect("payload fits in a frame");
    let mut frame = Vec::with_capacity(DATA_HEADER + payload.len());
    frame.extend_from_slice(&VERSION);
    frame.extend_from_slice(&[5, 0]);
    frame.extend_from_slice(&length.to_be_bytes());
    frame.extend_from_slice(&[0, 0]);
    frame.extend_from_slice(&sequence.to_be_bytes());
    frame.extend_from_slice(&[0; 4]);
    frame.extend_from_slice(payload);
    let sum = checksum(&frame, 12);
    frame[12..16].copy_from_slice(&sum.to_be_bytes());
    frame
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Frame {
    /// Association request or acceptance: no reaction needed.
    Ignored,
    AssociationRefused,
    Heartbeat,
    /// The payload, already inflated.
    Data(Vec<u8>),
    Goodbye(u8),
}

/// Cuts a byte stream into frames, whatever way it arrives in.
#[derive(Default)]
pub(crate) struct FrameDecoder {
    held: Vec<u8>,
}

impl FrameDecoder {
    pub fn push(&mut self, bytes: &[u8]) {
        self.held.extend_from_slice(bytes);
    }

    /// The next complete frame, or `None` when more bytes are needed. After an
    /// error the stream is out of step and must be dropped (FRM-003).
    pub fn next(&mut self) -> Result<Option<Frame>, LinkLost> {
        // Complain about the first wrong byte: waiting for the rest could be long.
        let start = &self.held[..self.held.len().min(3)];
        if !VERSION.iter().zip(start).all(|(want, got)| want == got) {
            return Err(LinkLost::BadFrame("wrong version"));
        }
        if start.len() == 3 && !(1..=6).contains(&start[2]) {
            return Err(LinkLost::BadFrame("unknown kind"));
        }
        if self.held.len() < 4 {
            return Ok(None);
        }
        let (frame, used) = match self.held[2] {
            3 => (Frame::AssociationRefused, 4),
            4 => (Frame::Heartbeat, 4),
            5 => match self.data()? {
                Some(found) => found,
                None => return Ok(None),
            },
            6 => (Frame::Goodbye(self.held[3]), 4),
            _ => (Frame::Ignored, 4),
        };
        self.held.drain(..used);
        Ok(Some(frame))
    }

    fn data(&self) -> Result<Option<(Frame, usize)>, LinkLost> {
        if self.held.len() < DATA_HEADER {
            return Ok(None);
        }
        let used = DATA_HEADER + usize::from(be16(&self.held, 4));
        let Some(frame) = self.held.get(..used) else {
            return Ok(None);
        };
        if checksum(frame, 12) != be32(frame, 12) {
            return Err(LinkLost::BadFrame("wrong checksum"));
        }
        let payload = &frame[DATA_HEADER..];
        let payload = if frame[6] & 1 == 0 {
            payload.to_vec()
        } else {
            inflate(payload)?
        };
        Ok(Some((Frame::Data(payload), used)))
    }
}

fn inflate(bytes: &[u8]) -> Result<Vec<u8>, LinkLost> {
    let mut plain = Vec::new();
    let limit = MAX_DOCUMENT as u64 + 1;
    ZlibDecoder::new(bytes)
        .take(limit)
        .read_to_end(&mut plain)
        .map_err(|_| LinkLost::BadFrame("damaged compression"))?;
    if plain.len() > MAX_DOCUMENT {
        return Err(LinkLost::BadFrame("compressed data is too large"));
    }
    Ok(plain)
}

pub(crate) const PACKET_HEADER: usize = 20;
/// Largest request body (FRM-011).
pub(crate) const MAX_BODY: usize = 8156;

pub(crate) const REQUEST: u8 = 2;
pub(crate) const RECEIVED: u8 = 3;
pub(crate) const PULL: u8 = 4;
pub(crate) const REPLY: u8 = 5;

/// An inner packet. `total` and `body_crc` describe the document it belongs to.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Packet<'a> {
    pub opcode: u16,
    pub kind: u8,
    pub status: u8,
    pub transaction: u16,
    pub body_crc: u32,
    pub total: u32,
    pub offset: u32,
    pub slice: &'a [u8],
}

impl<'a> Packet<'a> {
    /// A request with its whole body, or `None` when the body is too large.
    pub fn request(opcode: u16, transaction: u16, body: &'a [u8]) -> Option<Self> {
        (body.len() <= MAX_BODY).then(|| Self {
            opcode,
            kind: REQUEST,
            status: 0,
            transaction,
            body_crc: crc32fast::hash(body),
            total: body.len() as u32,
            offset: 0,
            slice: body,
        })
    }

    /// Asks for the reply from `offset` on (FRM-010).
    pub fn pull(opcode: u16, transaction: u16, offset: u32) -> Self {
        Self {
            opcode,
            kind: PULL,
            status: 0,
            transaction,
            body_crc: 0,
            total: 0,
            offset,
            slice: &[],
        }
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(PACKET_HEADER + self.slice.len());
        bytes.extend_from_slice(&[1, 2]);
        bytes.extend_from_slice(&self.opcode.to_be_bytes());
        bytes.extend_from_slice(&[self.kind, self.status]);
        bytes.extend_from_slice(&self.transaction.to_be_bytes());
        bytes.extend_from_slice(&self.body_crc.to_be_bytes());
        bytes.extend_from_slice(&self.total.to_be_bytes());
        bytes.extend_from_slice(&self.offset.to_be_bytes());
        bytes.extend_from_slice(self.slice);
        bytes
    }

    /// `None` when it is too short or has another version (FRM-012).
    pub fn decode(bytes: &'a [u8]) -> Option<Self> {
        if bytes.len() < PACKET_HEADER || bytes[..2] != [1, 2] {
            return None;
        }
        Some(Self {
            opcode: be16(bytes, 2),
            kind: bytes[4],
            status: bytes[5],
            transaction: be16(bytes, 6),
            body_crc: be32(bytes, 8),
            total: be32(bytes, 12),
            offset: be32(bytes, 16),
            slice: &bytes[PACKET_HEADER..],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(text: &str) -> Vec<u8> {
        hex::decode(text.split_whitespace().collect::<String>()).expect("hex")
    }

    fn frames(bytes: &[u8]) -> Vec<Frame> {
        let mut decoder = FrameDecoder::default();
        decoder.push(bytes);
        let mut frames = Vec::new();
        while let Some(frame) = decoder.next().expect("good frames") {
            frames.push(frame);
        }
        assert!(decoder.held.is_empty(), "bytes left over");
        frames
    }

    const DOCUMENT: &[u8] = br#"{"error_code":0,"result":{"enable":1}}"#;

    const V2: &str = "010105000014000000000001 50384e94
        0102000102000000000000000000000000000000";
    const V3: &str = "010105000034000000000002 d0b5d7d6
        0102400f0200000135a0220f0000002000000000
        7b22636f6e6669675f76657273696f6e223a313730303030303030303030307d";
    const V4A: &str = "010105000014000000000007 ed81fbef
        0102401a03000002000000000000000000000000";
    const V4B: &str = "010105000014000000000004 2595b5c9
        0102401a04000002000000000000000000000000";
    const V4C: &str = "010105000028000000000008 cdba18ed
        0102401a0500000211bcdb140000002600000000
        7b226572726f725f636f6465223a302c22726573";
    const V4D: &str = "010105000014000000000005 9ac4f1ba
        0102401a04000002000000000000000000000014";
    const V4E: &str = "010105000026000000000009 bc638571
        0102401a05000002c1f9089f0000002600000014
        756c74223a7b22656e61626c65223a317d7d";
    const V5: &str = "01010500003e01000000000a7849d625
        78da63647290626560600adb3bbf898181410d8819aa95528b8af28be293f3535295ac0c74948a528b4b734a94ac8012798949394041c3da5a008aec0fe0";
    const V6: &str = "01010500000000000000000bf8ea5c30";

    /// T-020, FRM-050: what the client sends.
    #[test]
    fn published_requests_are_reproduced() {
        let token = Packet::request(1, 0, b"").expect("fits").encode();
        assert_eq!(data_frame(1, &token), hex(V2));
        let body = br#"{"config_version":1700000000000}"#;
        let read = Packet::request(0x400F, 1, body).expect("fits").encode();
        assert_eq!(data_frame(2, &read), hex(V3));
        for (sequence, offset, frame) in [(4, 0, V4B), (5, 20, V4D)] {
            let pull = Packet::pull(0x401A, 2, offset).encode();
            assert_eq!(data_frame(sequence, &pull), hex(frame));
        }
        assert_eq!(HEARTBEAT.to_vec(), hex("01010400"));
    }

    /// T-020, FRM-050: what the router sends, in both directions.
    #[test]
    fn published_replies_are_decoded_and_reproduced() {
        let reply = |kind, body_crc, total, offset, slice| Packet {
            opcode: 0x401A,
            kind,
            status: 0,
            transaction: 2,
            body_crc,
            total,
            offset,
            slice,
        };
        for (sequence, packet, bytes) in [
            (7, reply(RECEIVED, 0, 0, 0, b"".as_slice()), V4A),
            (8, reply(REPLY, 0x11BC_DB14, 38, 0, &DOCUMENT[..20]), V4C),
            (9, reply(REPLY, 0xC1F9_089F, 38, 20, &DOCUMENT[20..]), V4E),
        ] {
            assert_eq!(data_frame(sequence, &packet.encode()), hex(bytes));
            let [Frame::Data(payload)] = &frames(&hex(bytes))[..] else {
                panic!("one data frame");
            };
            assert_eq!(Packet::decode(payload), Some(packet));
        }
        assert_eq!(crc32fast::hash(&DOCUMENT[..20]), 0x11BC_DB14);
        assert_eq!(data_frame(11, b""), hex(V6));
        assert_eq!(frames(&hex(V6)), [Frame::Data(vec![])]);
        assert_eq!(frames(&hex("01010610")), [Frame::Goodbye(16)]);
    }

    /// T-020, T-024: V5 is checked, then inflated.
    #[test]
    fn published_compressed_frame_is_decoded() {
        let [Frame::Data(payload)] = &frames(&hex(V5))[..] else {
            panic!("one data frame");
        };
        let packet = Packet::decode(payload).expect("packet");
        assert_eq!(packet.slice, DOCUMENT);
        assert_eq!(packet.total, 38);
    }

    /// T-021: the way the bytes are cut does not matter.
    #[test]
    fn chunks_of_any_size_give_the_same_frames() {
        let stream: Vec<u8> = [V4A, "01010400", V4C, "01010100", V5, "01010200", V4E, V6]
            .iter()
            .flat_map(|frame| hex(frame))
            .collect();
        let whole = frames(&stream);
        assert_eq!(whole.len(), 8);
        for size in [1, 2, 3, 7, 16, 41] {
            let mut decoder = FrameDecoder::default();
            let mut pieces = Vec::new();
            for chunk in stream.chunks(size) {
                decoder.push(chunk);
                while let Some(frame) = decoder.next().expect("good frames") {
                    pieces.push(frame);
                }
            }
            assert_eq!(pieces, whole, "chunks of {size}");
        }
    }

    /// T-023: out of step means no further frame.
    #[test]
    fn broken_frames_end_the_stream() {
        let mut wrong_sum = hex(V4C);
        *wrong_sum.last_mut().expect("bytes") ^= 1;
        for (bytes, reason) in [
            (hex("02"), "wrong version"),
            (hex("0102"), "wrong version"),
            (hex("010100"), "unknown kind"),
            (hex("010107"), "unknown kind"),
            (wrong_sum, "wrong checksum"),
        ] {
            let mut decoder = FrameDecoder::default();
            decoder.push(&bytes);
            assert_eq!(decoder.next(), Err(LinkLost::BadFrame(reason)));
        }
    }

    fn compressed(payload: &[u8]) -> Vec<u8> {
        let mut frame = data_frame(1, payload);
        frame[6] = 1;
        let sum = checksum(&frame, 12);
        frame[12..16].copy_from_slice(&sum.to_be_bytes());
        frame
    }

    /// T-024: a correct checksum over bytes that do not inflate, or too far.
    #[test]
    fn bad_compression_ends_the_stream() {
        use std::io::Write as _;
        let mut bomb = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
        bomb.write_all(&vec![0; MAX_DOCUMENT + 1]).expect("memory");
        let bomb = bomb.finish().expect("memory");
        for (payload, reason) in [
            (b"not zlib".as_slice(), "damaged compression"),
            (&bomb, "compressed data is too large"),
        ] {
            let mut decoder = FrameDecoder::default();
            decoder.push(&compressed(payload));
            assert_eq!(decoder.next(), Err(LinkLost::BadFrame(reason)));
        }
    }

    /// T-027.
    #[test]
    fn body_above_the_limit_is_refused() {
        assert!(Packet::request(1, 0, &[0; MAX_BODY]).is_some());
        assert!(Packet::request(1, 0, &[0; MAX_BODY + 1]).is_none());
    }

    #[test]
    fn short_or_foreign_packets_are_not_decoded() {
        let good = Packet::pull(1, 0, 0).encode();
        assert!(Packet::decode(&good[..19]).is_none());
        let mut other = good;
        other[1] = 1;
        assert!(Packet::decode(&other).is_none());
    }
}
