//! The SSH connection that carries the control channel
//! (`docs/specifications/protocol/02-discovery-and-ssh.md`, section 3).

use std::borrow::Cow;
use std::net::{Shutdown, SocketAddrV4};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use russh::client::{self, AuthResult, Handle, Session};
use russh::keys::{Algorithm, EcdsaCurve, HashAlg, PublicKey, PublicKeyOrCertificate};
use russh::{ChannelStream, Disconnect, Preferred, SshId, cipher, compression, kex, mac};
use tokio::net::TcpStream;
use tokio::time::{Instant, timeout, timeout_at};

use crate::{ConnectFailure, Fingerprint, SignInError};

/// The library name of the vendor's app; some firmware is said to check it
/// (TRN-002).
const CLIENT_ID: &str = "SSH-2.0-JSCH-0.1.54";

/// The offer of TRN-004. Never change the order of the host keys: units have more
/// than one, and another choice would look like a changed router.
const HOST_KEYS: [Algorithm; 7] = [
    Algorithm::Ed25519,
    Algorithm::Ecdsa {
        curve: EcdsaCurve::NistP521,
    },
    Algorithm::Ecdsa {
        curve: EcdsaCurve::NistP384,
    },
    Algorithm::Ecdsa {
        curve: EcdsaCurve::NistP256,
    },
    Algorithm::Rsa {
        hash: Some(HashAlg::Sha512),
    },
    Algorithm::Rsa {
        hash: Some(HashAlg::Sha256),
    },
    Algorithm::Rsa { hash: None },
];
const KEY_EXCHANGES: [kex::Name; 7] = [
    kex::CURVE25519,
    kex::ECDH_SHA2_NISTP256,
    kex::ECDH_SHA2_NISTP384,
    kex::ECDH_SHA2_NISTP521,
    kex::DH_G14_SHA256,
    kex::DH_G14_SHA1,
    kex::DH_G1_SHA1,
];
const CIPHERS: [cipher::Name; 9] = [
    cipher::AES_128_CTR,
    cipher::AES_192_CTR,
    cipher::AES_256_CTR,
    cipher::AES_128_GCM,
    cipher::AES_256_GCM,
    cipher::AES_128_CBC,
    cipher::AES_192_CBC,
    cipher::AES_256_CBC,
    cipher::TRIPLE_DES_CBC,
];
const INTEGRITY: [mac::Name; 3] = [mac::HMAC_SHA256, mac::HMAC_SHA512, mac::HMAC_SHA1];

fn config() -> client::Config {
    let mut config = client::Config::default();
    config.client_id = SshId::Standard(Cow::Borrowed(CLIENT_ID));
    config.preferred = Preferred {
        kex: Cow::Borrowed(&KEY_EXCHANGES),
        key: Cow::Borrowed(&HOST_KEYS),
        host_key_certificates: Cow::Borrowed(&[]),
        cipher: Cow::Borrowed(&CIPHERS),
        mac: Cow::Borrowed(&INTEGRITY),
        compression: Cow::Borrowed(&[compression::NONE]),
    };
    config
}

/// The fingerprint that common SSH tools print (TRN-005).
pub(crate) fn fingerprint(key: &PublicKey) -> Fingerprint {
    Fingerprint::new(key.fingerprint(HashAlg::Sha256).to_string())
}

/// What the router showed during the key exchange.
enum Shown {
    Key(Fingerprint),
    Certificate,
}

/// Looks at the host key before the library may send anything about the login.
struct Gatekeeper {
    trusted: Option<Fingerprint>,
    shown: Arc<OnceLock<Shown>>,
}

impl client::Handler for Gatekeeper {
    type Error = russh::Error;

    async fn check_server_key(
        &mut self,
        presented: &PublicKeyOrCertificate,
    ) -> Result<bool, russh::Error> {
        let (shown, accepted) = match presented {
            PublicKeyOrCertificate::PublicKey { key, .. } => {
                let seen = fingerprint(key);
                let accepted = self.trusted.as_ref().is_none_or(|trusted| *trusted == seen);
                (Shown::Key(seen), accepted)
            }
            PublicKeyOrCertificate::Certificate(_) => (Shown::Certificate, false),
        };
        // Only the first key counts, and this runs once per connection.
        Ok(self.shown.set(shown).is_ok() && accepted)
    }

    async fn kex_done(
        &mut self,
        _shared_secret: Option<&[u8]>,
        names: &russh::Names,
        _session: &mut Session,
    ) -> Result<(), russh::Error> {
        tracing::debug!(
            kex = names.kex.as_ref(),
            host_key = names.key.as_str(),
            cipher = names.client_cipher.as_ref(),
            mac = names.client_mac.as_ref(),
            "negotiated with the router"
        );
        Ok(())
    }
}

/// Closes the socket when dropped, whatever the library's own task is doing. So an
/// abandoned login or link never keeps the router's only session.
pub(crate) struct Socket(std::net::TcpStream);

impl Socket {
    pub fn shut(&self) {
        let _ = self.0.shutdown(Shutdown::Both);
    }
}

impl Drop for Socket {
    fn drop(&mut self) {
        self.shut();
    }
}

/// A connection whose host key was checked. Nothing about the account was sent.
pub(crate) struct Connection {
    handle: Handle<Gatekeeper>,
    /// The library's task has reported its end. It does so only once.
    ended: bool,
    host_key: Fingerprint,
    socket: Socket,
}

/// Connects, exchanges keys and checks the host key.
pub(crate) async fn connect(
    address: SocketAddrV4,
    trusted: Option<Fingerprint>,
    deadline: Instant,
) -> Result<Connection, SignInError> {
    let failed = |failure| Err(SignInError::Connect(failure));
    let stream = match timeout_at(deadline, TcpStream::connect(address)).await {
        Ok(Ok(stream)) => stream,
        Ok(Err(_)) => return failed(ConnectFailure::Refused),
        Err(_) => return failed(ConnectFailure::TimedOut),
    };
    let Ok((stream, socket)) = with_guard(stream) else {
        return failed(ConnectFailure::Handshake);
    };

    let shown = Arc::new(OnceLock::new());
    let gatekeeper = Gatekeeper {
        trusted: trusted.clone(),
        shown: shown.clone(),
    };
    let connecting = client::connect_stream(Arc::new(config()), stream, gatekeeper);
    let result = timeout_at(deadline, connecting).await;
    match (result, shown.get(), trusted) {
        (_, Some(Shown::Certificate), _) => failed(ConnectFailure::CertificateRefused),
        (_, Some(Shown::Key(seen)), Some(trusted)) if *seen != trusted => {
            Err(SignInError::HostKeyChanged {
                trusted,
                seen: seen.clone(),
            })
        }
        (Ok(Ok(handle)), Some(Shown::Key(seen)), _) => Ok(Connection {
            handle,
            ended: false,
            host_key: seen.clone(),
            socket,
        }),
        // Cannot happen: the library asks before it reports success.
        (Ok(Ok(_)), None, _) => failed(ConnectFailure::HostKeyUnverified),
        (Ok(Err(error)), ..) => failed(match error {
            russh::Error::NoCommonAlgo { .. } => ConnectFailure::NoCommonAlgorithm,
            russh::Error::WrongServerSig
            | russh::Error::Signature(_)
            | russh::Error::SshKey(_)
            | russh::Error::UnknownKey => ConnectFailure::HostKeyUnverified,
            _ => ConnectFailure::Handshake,
        }),
        (Err(_), ..) => failed(ConnectFailure::TimedOut),
    }
}

pub(crate) fn with_guard(stream: TcpStream) -> std::io::Result<(TcpStream, Socket)> {
    // Without this, small frames wait for each other (TRN-007).
    stream.set_nodelay(true)?;
    let stream = stream.into_std()?;
    let guard = Socket(stream.try_clone()?);
    Ok((TcpStream::from_std(stream)?, guard))
}

impl Connection {
    pub fn host_key(&self) -> &Fingerprint {
        &self.host_key
    }

    /// The one password attempt of this connection. No other method is tried
    /// before or after it (TRN-003).
    pub async fn log_in(
        &mut self,
        user: String,
        password: &str,
        deadline: Instant,
    ) -> Result<(), SignInError> {
        let attempt = self.handle.authenticate_password(user, password);
        match timeout_at(deadline, attempt).await {
            Ok(Ok(AuthResult::Success)) => Ok(()),
            Ok(Ok(AuthResult::Failure {
                remaining_methods, ..
            })) if !remaining_methods.is_empty() => Err(SignInError::Rejected),
            // The library reports an ended connection in the same way as a refusal
            // that leaves no method. Only its final error tells them apart.
            Ok(Ok(AuthResult::Failure { .. })) => match self.end().await {
                Some(Err(russh::Error::NoAuthMethod)) => Err(SignInError::Rejected),
                _ => Err(SignInError::LostAfterPassword),
            },
            Ok(Err(_)) | Err(_) => Err(SignInError::LostAfterPassword),
        }
    }

    /// How the library's task ended, if it does within a second.
    async fn end(&mut self) -> Option<Result<(), russh::Error>> {
        if self.ended {
            return None;
        }
        let end = timeout(Duration::from_secs(1), &mut self.handle).await.ok();
        self.ended = end.is_some();
        end
    }

    /// Opens the control channel (TRN-008).
    pub async fn open_channel(
        &self,
        limit: Duration,
    ) -> Result<ChannelStream<client::Msg>, SignInError> {
        let opening = self
            .handle
            .channel_open_direct_tcpip("127.0.0.1", 20002, "127.0.0.1", 54321);
        match timeout(limit, opening).await {
            Ok(Ok(channel)) => Ok(channel.into_stream()),
            Ok(Err(_)) | Err(_) => Err(SignInError::Channel),
        }
    }

    /// Says goodbye to the SSH server, waits a moment and closes the socket.
    pub async fn close(mut self) {
        let goodbye = self.handle.disconnect(Disconnect::ByApplication, "", "");
        let _ = timeout(Duration::from_millis(500), goodbye).await;
        let _ = self.end().await;
        drop(self.socket);
    }
}

#[cfg(test)]
mod tests {
    use russh::keys::ssh_key::certificate::Builder;
    use russh::keys::ssh_key::public::{Ed25519PublicKey, KeyData};
    use russh::keys::{PrivateKey, key::safe_rng};

    use super::*;

    /// V9.
    #[test]
    fn published_fingerprint_is_reproduced() {
        let bytes = std::array::from_fn(|index| index as u8);
        let key = PublicKey::from(KeyData::Ed25519(Ed25519PublicKey(bytes)));
        assert_eq!(
            fingerprint(&key).as_str(),
            "SHA256:ZkAslGjFiUHdGf/WUL8rQvkib4PTvQatUV0OUQSncCA"
        );
    }

    /// The offer names no certificates, so no honest server sends one. A dishonest
    /// one must not get past the check with it.
    #[tokio::test]
    async fn certificates_are_refused() {
        let key = PrivateKey::random(&mut safe_rng(), Algorithm::Ed25519).expect("a key");
        let mut certificate =
            Builder::new_with_random_nonce(&mut safe_rng(), key.public_key(), 0, u64::MAX >> 1)
                .expect("a certificate");
        certificate.all_principals_valid().expect("for every host");
        let certificate = certificate.sign(&key).expect("signed");
        for trusted in [None, Some(fingerprint(key.public_key()))] {
            let shown = Arc::new(OnceLock::new());
            let mut gatekeeper = Gatekeeper {
                trusted,
                shown: shown.clone(),
            };
            let presented = PublicKeyOrCertificate::Certificate(certificate.clone());
            let accepted = client::Handler::check_server_key(&mut gatekeeper, &presented);
            assert!(!accepted.await.expect("an answer"));
            assert!(matches!(shown.get(), Some(Shown::Certificate)));
        }
    }
}
