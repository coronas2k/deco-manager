//! Requests and replies on an open control channel, one at a time
//! (`docs/specifications/protocol/03-framing-and-exchange.md`, section 4).
//!
//! A task of its own owns the channel. So heartbeats are answered while nothing is
//! read, and a caller that leaves in the middle of a request cannot put the
//! stream out of step.

use std::future::Future;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::sync::{mpsc, oneshot};
use tokio::time::{Instant, timeout, timeout_at};

use crate::error::RouterText;
use crate::frame::{Frame, FrameDecoder, HEARTBEAT, MAX_DOCUMENT, Packet};
use crate::frame::{RECEIVED, REPLY, data_frame};
use crate::{ChangeRead, LinkLost, RawReply, Read, ReadError, Timing};

/// Everything this app can ask. There is no way to build another request.
#[derive(Clone, Copy)]
enum Request {
    Token,
    Read(Read),
    Change(u16),
}

impl Request {
    const fn opcode(self) -> u16 {
        match self {
            Self::Token => 1,
            Self::Read(read) => read.code(),
            Self::Change(code) => code,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct ExchangeTimes {
    /// Pause between the end of one exchange and the start of the next, shorter than
    /// FRM-022 asks for (`CLAUDE.md`, rule 3).
    pub gap: Duration,
    /// The pause of FRM-022: before a change, and once the router did not cope.
    pub careful_gap: Duration,
    /// For one exchange with all its pulls, counted after the pause (FRM-024).
    pub limit: Duration,
}

/// How long to wait for more once writing failed.
const LAST_BYTES: Duration = Duration::from_secs(1);

/// What a read gives back: the reply and its size in bytes.
pub(crate) type Reply = Result<(Value, usize), ReadError>;

/// The caller's end of the task that owns the channel.
pub(crate) struct Requests {
    sender: mpsc::Sender<Asked>,
    lost: Arc<OnceLock<LinkLost>>,
    /// Dropped together with this struct: ends the task, even in the middle of a
    /// request.
    _alive: oneshot::Sender<()>,
}

type Asked = (Order, oneshot::Sender<(Reply, Timing)>);

enum Order {
    Read(Read),
    /// The reply keeps its secrets: only for [`Requests::read_for_change`].
    ReadForChange(ChangeRead),
    Change(crate::Change),
}

impl Requests {
    pub async fn read(&self, read: Read) -> (Reply, Timing) {
        self.order(Order::Read(read)).await
    }

    pub async fn read_for_change(
        &self,
        read: ChangeRead,
    ) -> (Result<(RawReply, usize), ReadError>, Timing) {
        let (reply, timing) = self.order(Order::ReadForChange(read)).await;
        (
            reply.map(|(reply, size)| (RawReply::new(reply), size)),
            timing,
        )
    }

    /// Sent once at most, whatever happens.
    pub async fn change(&self, change: &crate::Change) -> Reply {
        self.order(Order::Change(change.clone())).await.0
    }

    async fn order(&self, order: Order) -> (Reply, Timing) {
        let (sender, receiver) = oneshot::channel();
        // Not kept: a failed `send` gives `sender` back, and waiting for the reply
        // while it exists would never end.
        let sent = self.sender.send((order, sender)).await.is_ok();
        if sent && let Ok(reply) = receiver.await {
            return reply;
        }
        let lost = self.lost().unwrap_or(LinkLost::Closed);
        (Err(lost.into()), Timing::default())
    }

    pub fn lost(&self) -> Option<LinkLost> {
        self.lost.get().copied()
    }
}

/// Asks for the session token and returns the caller's end, and the task that
/// serves it. The task ends when the link is lost or the caller's end is dropped.
pub(crate) async fn open<S>(
    stream: S,
    times: ExchangeTimes,
    careful: Arc<AtomicBool>,
) -> Result<(Requests, impl Future<Output = ()> + Send + use<S>), ReadError>
where
    S: AsyncRead + AsyncWrite + Unpin + Send,
{
    let mut channel = Channel::new(stream, times, careful);
    let token = channel.exchange(Request::Token, b"").await?;
    // Later requests do not need it. It is dropped here, unseen (FRM-020).
    if token.is_empty() {
        return Err(ReadError::Malformed("empty session token"));
    }
    drop(token);

    let (sender, mut receiver) = mpsc::channel(1);
    let (alive, dropped) = oneshot::channel();
    let lost = Arc::new(OnceLock::new());
    let requests = Requests {
        sender,
        lost: lost.clone(),
        _alive: alive,
    };
    let serve = async move {
        tokio::select! {
            () = serve(&mut channel, &mut receiver, &lost) => {}
            _ = dropped => {}
        }
    };
    Ok((requests, serve))
}

/// Runs until the link is lost, and keeps the cause in `lost`.
async fn serve<S: AsyncRead + AsyncWrite + Unpin>(
    channel: &mut Channel<S>,
    requests: &mut mpsc::Receiver<Asked>,
    lost: &OnceLock<LinkLost>,
) {
    loop {
        let (order, answer) = tokio::select! {
            // First what the router sent, so that a goodbye is seen before another
            // request goes out.
            biased;
            cause = channel.idle() => {
                tracing::debug!(%cause, "router link lost");
                let _ = lost.set(cause);
                return;
            }
            Some(asked) = requests.recv() => asked,
        };
        if answer.is_closed() {
            continue; // The caller left while it was waiting.
        }
        let reply = match order {
            Order::Read(read) => channel.read(read).await.map(|(mut reply, size)| {
                clean(&mut reply);
                (reply, size)
            }),
            Order::ReadForChange(read) => channel.read(read.read()).await,
            Order::Change(change) => channel.change(&change).await,
        };
        let cause = match &reply {
            Err(ReadError::Lost(cause)) => Some(*cause),
            _ => None,
        };
        if let Some(cause) = cause {
            tracing::debug!(%cause, "router link lost");
            let _ = lost.set(cause);
        }
        let _ = answer.send((reply, channel.timing));
        if cause.is_some() {
            return;
        }
    }
}

struct Channel<S> {
    stream: S,
    times: ExchangeTimes,
    /// Set for good when the router did not cope with the short pause.
    careful: Arc<AtomicBool>,
    timing: Timing,
    decoder: FrameDecoder,
    /// Bytes still to be written. Kept here so that a time limit in the middle of
    /// a write does not lose half a frame.
    unsent: Vec<u8>,
    /// Writing failed. What the router sent before is still read (FRM-028).
    write_failed: bool,
    sequence: u32,
    transaction: u16,
    last_end: Option<Instant>,
}

impl<S: AsyncRead + AsyncWrite + Unpin> Channel<S> {
    fn new(stream: S, times: ExchangeTimes, careful: Arc<AtomicBool>) -> Self {
        Self {
            stream,
            times,
            careful,
            timing: Timing::default(),
            decoder: FrameDecoder::default(),
            unsent: Vec::new(),
            write_failed: false,
            sequence: 0,
            transaction: 0,
            last_end: None,
        }
    }

    /// Reads one value, with its secrets. Firmware is said to refuse requests that come too quickly, so a
    /// refusal after the short pause is checked once with the long one. The long pause
    /// stays if that made a difference. Only for reads: a change is sent once.
    async fn read(&mut self, read: Read) -> Reply {
        let quick = !self.careful.load(Relaxed);
        let reply = self.ask(read).await;
        let Err(error) = &reply else { return reply };
        match error {
            _ if !quick => reply,
            ReadError::Refused | ReadError::Status(_) | ReadError::ErrorCode { .. } => {
                self.careful.store(true, Relaxed);
                let again = self.ask(read).await;
                self.timing.asked_twice = true;
                if again == reply {
                    self.careful.store(false, Relaxed);
                }
                again
            }
            // Nobody knows why, so the next requests take no chance.
            ReadError::TimedOut | ReadError::Lost(_) => {
                self.careful.store(true, Relaxed);
                reply
            }
            ReadError::NotPresent | ReadError::Malformed(_) => reply,
        }
    }

    /// One read, and the check of its reply (FRM-042, FRM-043).
    async fn ask(&mut self, read: Read) -> Reply {
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        let now = now.map_or(0, |now| now.as_millis());
        let body = format!(r#"{{"config_version":{now}}}"#);
        let document = self.exchange(Request::Read(read), body.as_bytes()).await?;
        Ok((parse(&document)?, document.len()))
    }

    async fn change(&mut self, change: &crate::Change) -> Reply {
        let request = Request::Change(change.opcode());
        let document = self.exchange(request, change.body().as_bytes()).await?;
        let mut reply = parse(&document)?;
        clean(&mut reply);
        Ok((reply, document.len()))
    }

    /// One exchange: the pause, the request, and the reply with all its parts.
    async fn exchange(&mut self, request: Request, body: &[u8]) -> Result<Vec<u8>, ReadError> {
        let asked = Instant::now();
        self.timing = Timing::default();
        let careful = matches!(request, Request::Change(_)) || self.careful.load(Relaxed);
        let gap = if careful {
            self.times.careful_gap
        } else {
            self.times.gap
        };
        if let Some(end) = self.last_end
            && let Ok(lost) = timeout_at(end + gap, self.idle()).await
        {
            return Err(lost.into());
        }
        self.timing.pause = asked.elapsed();
        let limit = Instant::now() + self.times.limit;
        let transaction = self.transaction;
        self.transaction = transaction.wrapping_add(1);
        let result = timeout_at(limit, self.transfer(request.opcode(), transaction, body)).await;
        self.last_end = Some(Instant::now());
        result.unwrap_or(Err(ReadError::TimedOut))
    }

    /// Steps 3 to 11 of section 4.
    async fn transfer(
        &mut self,
        opcode: u16,
        transaction: u16,
        body: &[u8],
    ) -> Result<Vec<u8>, ReadError> {
        let request = Packet::request(opcode, transaction, body)
            .ok_or(ReadError::Malformed("request body is too large"))?;
        self.queue(&request);
        let asked = Instant::now();

        let mut document = Vec::new();
        let mut announced = None;
        loop {
            let payload = self.next_data().await?;
            if payload.is_empty() {
                return Err(ReadError::Refused);
            }
            let packet =
                Packet::decode(&payload).ok_or(ReadError::Malformed("not a reply packet"))?;
            if (packet.opcode, packet.transaction) != (opcode, transaction) {
                // An event of the router, or a late reply to an earlier request.
                tracing::trace!(opcode = packet.opcode, "skipped a packet");
                continue;
            }
            match packet.status {
                0 => {}
                12 => return Err(ReadError::NotPresent),
                status => return Err(ReadError::Status(status)),
            }
            if packet.kind == REPLY {
                self.timing.parts += 1;
                let first = *self.timing.first.get_or_insert(asked.elapsed());
                self.timing.rest = asked.elapsed() - first;
                let total = packet.total as usize;
                if total > MAX_DOCUMENT {
                    return Err(ReadError::Malformed("the reply is too large"));
                }
                if *announced.get_or_insert(total) != total {
                    return Err(ReadError::Malformed("the length changed between parts"));
                }
                if packet.offset as usize != document.len() {
                    return Err(ReadError::Malformed("a part is out of order"));
                }
                if packet.body_crc != crc32fast::hash(packet.slice) {
                    // Nobody knows yet whether it covers the part or the whole
                    // document, so it cannot be an error (FRM-013).
                    tracing::debug!(opcode, "body checksum differs from the part");
                }
                document.extend_from_slice(packet.slice);
                if document.len() >= total {
                    return Ok(document);
                }
                if packet.slice.is_empty() {
                    return Err(ReadError::Malformed("an empty part"));
                }
            } else if packet.kind != RECEIVED {
                return Err(ReadError::Malformed("unexpected packet type"));
            }
            self.queue(&Packet::pull(opcode, transaction, document.len() as u32));
        }
    }

    fn queue(&mut self, packet: &Packet) {
        self.sequence = self.sequence.wrapping_add(1);
        let frame = data_frame(self.sequence, &packet.encode());
        self.unsent.extend_from_slice(&frame);
    }

    /// Serves heartbeats and drops everything else, until the link is lost.
    async fn idle(&mut self) -> LinkLost {
        loop {
            if let Err(lost) = self.next_data().await {
                return lost;
            }
        }
    }

    /// The payload of the next data frame. Heartbeats are answered on the way.
    /// May be cancelled at any point without losing a byte in either direction.
    async fn next_data(&mut self) -> Result<Vec<u8>, LinkLost> {
        loop {
            while !self.unsent.is_empty() && !self.write_failed {
                match self.stream.write(&self.unsent).await {
                    Ok(0) | Err(_) => self.write_failed = true,
                    Ok(written) => drop(self.unsent.drain(..written)),
                }
            }
            match self.decoder.next()? {
                Some(Frame::Data(payload)) => return Ok(payload),
                Some(Frame::Heartbeat) => self.unsent.extend_from_slice(&HEARTBEAT),
                Some(Frame::AssociationRefused) => return Err(LinkLost::AssociationRefused),
                Some(Frame::Goodbye(reason)) => return Err(LinkLost::Goodbye(reason)),
                Some(Frame::Ignored) => {}
                None => {
                    let mut chunk = [0; 4096];
                    let read = self.stream.read(&mut chunk);
                    let read = if self.write_failed {
                        timeout(LAST_BYTES, read).await.unwrap_or(Ok(0))
                    } else {
                        read.await
                    };
                    match read {
                        Ok(0) | Err(_) => return Err(LinkLost::Closed),
                        Ok(length) => self.decoder.push(&chunk[..length]),
                    }
                }
            }
        }
    }
}

/// What is inside `result`, still with its secrets: see [`clean`].
fn parse(document: &[u8]) -> Result<Value, ReadError> {
    let mut reply: Value = serde_json::from_slice(document)
        .map_err(|_| ReadError::Malformed("the reply is not JSON"))?;
    let Value::Object(fields) = &mut reply else {
        return Err(ReadError::Malformed("the reply is not an object"));
    };
    let code = match fields.get("error_code") {
        None | Some(Value::Null) => 0,
        Some(Value::Number(code)) => code.as_i64().unwrap_or(i64::MIN),
        // Some firmware writes numbers as text (RD-080).
        Some(Value::String(code)) => code
            .parse()
            .map_err(|_| ReadError::Malformed("the error code is not a number"))?,
        Some(_) => return Err(ReadError::Malformed("the error code is not a number")),
    };
    if code != 0 {
        let message = fields.get("msg").and_then(Value::as_str);
        return Err(ReadError::ErrorCode {
            code,
            message: RouterText::new(message),
        });
    }
    // The fields of the catalogue are inside `result`, which may be missing.
    Ok(fields.remove("result").unwrap_or(reply))
}

/// Fields that hold a password, a key or an account, in any reply (RD-007). The
/// screens need none of them, so no other code ever sees one.
const SECRET_FIELDS: [&str; 16] = [
    "account",
    "email",
    "key",
    "passwd",
    "password",
    "pre_shared_key",
    "preshared_key",
    "private_key",
    "psk",
    "pwd",
    "secret",
    "token",
    "user",
    "user_info",
    "user_name",
    "username",
];

fn remove_secrets(fields: &mut Map<String, Value>) {
    fields.retain(|name, _| !SECRET_FIELDS.contains(&name.to_ascii_lowercase().as_str()));
    fields.values_mut().for_each(clean);
}

/// Removes every secret from a reply.
pub(crate) fn clean(value: &mut Value) {
    match value {
        Value::Object(fields) => remove_secrets(fields),
        Value::Array(items) => items.iter_mut().for_each(clean),
        _ => {}
    }
}
