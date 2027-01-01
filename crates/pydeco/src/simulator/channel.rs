//! The control channel of the simulated router: session, requests and replies.

use std::io::Write as _;

use flate2::{Compression, write::ZlibEncoder};
use serde_json::json;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::time::{Instant, sleep};

use super::{Arrived, Behaviour, Fault, Push, SessionAnswer, Shared, lock, pushed};
use crate::Read;
use crate::discovery::random;
use crate::frame::{Frame, FrameDecoder, PULL, Packet, RECEIVED, REPLY, REQUEST};
use crate::frame::{HEARTBEAT, PACKET_HEADER, checksum, data_frame};

/// Opcode of the events that the router sends by itself.
const EVENT: u16 = 0x4015;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum End {
    /// The channel ends, the connection may go on.
    Closed,
    /// The connection is to end at once.
    Cut,
}

/// The document that is being handed out.
struct Answer {
    opcode: u16,
    transaction: u16,
    document: Vec<u8>,
    fault: Option<Fault>,
}

struct Host<'a, S> {
    stream: S,
    shared: &'a Shared,
    sequence: u32,
    answer: Option<Answer>,
    replied_at: Option<Instant>,
    /// Frames to be written together.
    out: Vec<u8>,
}

/// What shows the setting that this number changes.
fn changed_by(opcode: u16) -> Option<Read> {
    Some(match opcode {
        0x401B => Read::LedSchedule,
        0x4209 => Read::FastRoaming,
        0x421C => Read::Beamforming,
        0x421E => Read::SipAlg,
        0x424B => Read::Upnp,
        0x4303 => Read::ClientIsolation,
        _ => return None,
    })
}

/// Serves one channel until either side ends it.
pub(crate) async fn serve<S>(stream: S, shared: &Shared) -> End
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let mut host = Host {
        stream,
        shared,
        sequence: 0,
        answer: None,
        replied_at: None,
        out: Vec::new(),
    };
    let end = host.run().await.unwrap_or_else(|end| end);
    let _ = host.stream.write_all(&host.out).await;
    let _ = host.stream.shutdown().await;
    end
}

impl<S: AsyncRead + AsyncWrite + Unpin> Host<'_, S> {
    async fn run(&mut self) -> Result<End, End> {
        let mut pushes = self.shared.push.subscribe();
        let mut decoder = FrameDecoder::default();
        let mut chunk = [0; 4096];
        loop {
            tokio::select! {
                Ok(push) = pushes.recv() => {
                    self.out.extend_from_slice(&pushed(push).ok_or(End::Cut)?);
                    if matches!(push, Push::Goodbye(_)) {
                        return Ok(End::Closed);
                    }
                }
                read = self.stream.read(&mut chunk) => match read {
                    Ok(0) | Err(_) => return Ok(End::Closed),
                    Ok(length) => decoder.push(&chunk[..length]),
                },
            }
            while let Some(frame) = decoder.next().map_err(|_| End::Closed)? {
                match frame {
                    Frame::Data(payload) => self.packet(&payload).await?,
                    Frame::Heartbeat => lock(&self.shared.counts).heartbeats += 1,
                    _ => {}
                }
            }
            let out = std::mem::take(&mut self.out);
            self.stream.write_all(&out).await.map_err(|_| End::Closed)?;
            self.stream.flush().await.map_err(|_| End::Closed)?;
            self.replied_at = Some(Instant::now());
        }
    }

    async fn packet(&mut self, payload: &[u8]) -> Result<(), End> {
        let Some(packet) = Packet::decode(payload) else {
            return Ok(());
        };
        let now = self.shared.now();
        match packet.kind {
            REQUEST => {
                if let Some(hook) = &*lock(&self.shared.hook) {
                    hook(packet.opcode);
                }
                self.request(&packet, &now).await
            }
            PULL => {
                let answer = self.answer.take();
                if let Some(answer) = &answer
                    && (answer.opcode, answer.transaction) == (packet.opcode, packet.transaction)
                {
                    self.part(answer, packet.offset as usize, &now);
                }
                self.answer = answer;
                Ok(())
            }
            _ => Ok(()),
        }
    }

    async fn request(&mut self, packet: &Packet<'_>, now: &Behaviour) -> Result<(), End> {
        let read = Read::try_from(packet.opcode).ok();
        let since = self.replied_at.map(|at| at.elapsed());
        let fault = match &now.too_soon {
            Some((least, fault)) if read.is_some() && since < Some(*least) => Some(fault.clone()),
            _ => read.and_then(|read| now.faults.get(&read)).cloned(),
        };
        if fault == Some(Fault::CutBefore) {
            return Err(End::Cut);
        }
        lock(&self.shared.counts).requests.push(Arrived {
            opcode: packet.opcode,
            body: String::from_utf8_lossy(packet.slice).into_owned(),
            at: Instant::now(),
        });
        sleep(now.delay).await;

        if let Some(read) = changed_by(packet.opcode) {
            return self.change(packet, now, read);
        }

        let known = read.and_then(|read| lock(&self.shared.replies).get(&read).cloned());
        let document = if packet.opcode == 1 {
            self.session()?
        } else if let Some(reason) = lock(&self.shared.behaviour).goodbye_at_next_read.take() {
            self.out.extend_from_slice(&[1, 1, 6, reason]);
            return Err(End::Closed);
        } else if let Some(reply) = known {
            json!({ "error_code": 0, "result": reply })
                .to_string()
                .into_bytes()
        } else {
            self.status(packet, 12);
            return Ok(());
        };

        let document = match &fault {
            None | Some(Fault::OutOfOrder | Fault::TotalChanges | Fault::WrongBodyChecksum) => {
                document
            }
            Some(Fault::Refused) => {
                self.frame(b"", now.compressed);
                return Ok(());
            }
            Some(Fault::ErrorCode(code)) => json!({ "error_code": code, "msg": "simulated" })
                .to_string()
                .into_bytes(),
            Some(Fault::Status(status)) => {
                self.status(packet, *status);
                return Ok(());
            }
            Some(Fault::Silent) => return Ok(()),
            Some(Fault::Document(document)) => document.clone(),
            Some(Fault::BrokenFraming) => {
                self.out.extend_from_slice(b"not a frame");
                return Ok(());
            }
            Some(Fault::NoPacket) => {
                self.frame(b"not a packet", now.compressed);
                return Ok(());
            }
            Some(Fault::CutBefore | Fault::CutAfter) => return Err(End::Cut),
            Some(Fault::ReplyThenGoodbye(reason)) => {
                let answer = Answer {
                    opcode: packet.opcode,
                    transaction: packet.transaction,
                    document,
                    fault: None,
                };
                let whole = Behaviour {
                    part_size: usize::MAX,
                    ..now.clone()
                };
                self.part(&answer, 0, &whole);
                self.out.extend_from_slice(&[1, 1, 6, *reason]);
                return Err(End::Closed);
            }
        };

        let answer = Answer {
            opcode: packet.opcode,
            transaction: packet.transaction,
            document,
            fault,
        };
        if now.direct_replies {
            self.part(&answer, 0, now);
        } else {
            self.send(&answer, RECEIVED, 0, 0, b"", now.compressed);
        }
        self.answer = Some(answer);
        Ok(())
    }

    /// A change of a setting. It takes over exactly what the body says.
    fn change(&mut self, packet: &Packet<'_>, now: &Behaviour, read: Read) -> Result<(), End> {
        use super::ChangeAnswer as Does;
        let body: serde_json::Value = serde_json::from_slice(packet.slice).unwrap_or_default();
        let mut params = body["params"].clone();
        let good = body["operation"] == "set" && params.is_object();
        let code = match now.change {
            Does::ErrorCode(code) => code,
            _ if good => 0,
            _ => 1,
        };
        let applies = !matches!(now.change, Does::AcceptOnly | Does::CutWithoutApplying);
        if code == 0 && applies {
            if now.change == Does::ApplyMore {
                params["time_end"] = 1.into();
            }
            lock(&self.shared.replies).insert(read, params);
        }
        match now.change {
            Does::Silent => return Ok(()),
            Does::CutAfterApplying | Does::CutWithoutApplying => return Err(End::Cut),
            _ => {}
        }
        let answer = Answer {
            opcode: packet.opcode,
            transaction: packet.transaction,
            document: json!({ "error_code": code }).to_string().into_bytes(),
            fault: None,
        };
        self.send(&answer, RECEIVED, 0, 0, b"", now.compressed);
        self.answer = Some(answer);
        Ok(())
    }

    /// The answer to the request for a session.
    fn session(&mut self) -> Result<Vec<u8>, End> {
        match self.shared.session_answer() {
            SessionAnswer::Give => {
                let token = format!("{:016x}{:016x}", random(), random());
                lock(&self.shared.tokens).push(token.clone());
                Ok(token.into_bytes())
            }
            SessionAnswer::EmptyToken => Ok(Vec::new()),
            SessionAnswer::RefuseAssociation => {
                self.out.extend_from_slice(&[1, 1, 3, 0]);
                Err(End::Closed)
            }
            SessionAnswer::Goodbye(reason) => {
                self.out.extend_from_slice(&[1, 1, 6, reason]);
                Err(End::Closed)
            }
        }
    }

    /// The part of the document that starts at `offset`.
    fn part(&mut self, answer: &Answer, offset: usize, now: &Behaviour) {
        if now.stray_packets {
            let event = Answer {
                opcode: EVENT,
                transaction: answer.transaction,
                document: Vec::new(),
                fault: None,
            };
            let late = Answer {
                opcode: answer.opcode,
                transaction: answer.transaction.wrapping_sub(1),
                document: Vec::new(),
                fault: None,
            };
            for (stray, kind) in [(event, 1), (late, REPLY)] {
                let body = br#"{"error_code":0,"result":{"stray":true}}"#;
                self.send(&stray, kind, body.len(), 0, body, now.compressed);
            }
        }
        if now.heartbeats {
            self.out.extend_from_slice(&HEARTBEAT);
        }
        let document = &answer.document;
        let largest = usize::from(u16::MAX) - PACKET_HEADER;
        let size = now.part_size.clamp(1, largest);
        let start = offset.min(document.len());
        let end = document.len().min(start + size);
        let (total, offset) = match answer.fault {
            Some(Fault::OutOfOrder) => (document.len(), offset + 1),
            Some(Fault::TotalChanges) => (document.len() + offset, offset),
            _ => (document.len(), offset),
        };
        self.send(
            answer,
            REPLY,
            total,
            offset,
            &document[start..end],
            now.compressed,
        );
    }

    fn status(&mut self, packet: &Packet<'_>, status: u8) {
        let packet = Packet {
            opcode: packet.opcode,
            kind: REPLY,
            status,
            transaction: packet.transaction,
            body_crc: 0,
            total: 0,
            offset: 0,
            slice: b"",
        };
        self.frame(&packet.encode(), false);
    }

    fn send(
        &mut self,
        answer: &Answer,
        kind: u8,
        total: usize,
        offset: usize,
        slice: &[u8],
        compressed: bool,
    ) {
        let wrong = u32::from(answer.fault == Some(Fault::WrongBodyChecksum));
        let packet = Packet {
            opcode: answer.opcode,
            kind,
            status: 0,
            transaction: answer.transaction,
            body_crc: crc32fast::hash(slice) ^ wrong,
            total: total as u32,
            offset: offset as u32,
            slice,
        };
        self.frame(&packet.encode(), compressed);
    }

    fn frame(&mut self, payload: &[u8], compressed: bool) {
        self.sequence += 1;
        // An empty payload stays empty.
        if !compressed || payload.is_empty() {
            self.out.extend(data_frame(self.sequence, payload));
            return;
        }
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(payload).expect("writes to memory");
        let payload = encoder.finish().expect("writes to memory");
        let mut frame = data_frame(self.sequence, &payload);
        frame[6] = 1;
        let sum = checksum(&frame, 12);
        frame[12..16].copy_from_slice(&sum.to_be_bytes());
        self.out.extend(frame);
    }
}
