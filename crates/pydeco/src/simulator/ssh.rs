//! The SSH server of the simulated router.

use std::borrow::Cow;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use russh::keys::{Algorithm, EcdsaCurve, PrivateKey, key::safe_rng};
use russh::server::{self, Auth, ChannelOpenHandle, Msg, Session};
use russh::{Channel, MethodSet, Preferred, SshId, cipher, kex, mac};
use tokio::io::AsyncReadExt;
use tokio::net::TcpStream;

use super::{PasswordAnswer, Shared, channel, lock};
use crate::Fingerprint;
use crate::ssh::{Socket, fingerprint, with_guard};

/// Two P-521 keys and one RSA key of 2048 bits, made once for the process because
/// the last one takes a while.
static HOST_KEYS: OnceLock<[PrivateKey; 3]> = OnceLock::new();

fn host_keys() -> &'static [PrivateKey; 3] {
    HOST_KEYS.get_or_init(|| {
        let ecdsa = Algorithm::Ecdsa {
            curve: EcdsaCurve::NistP521,
        };
        [ecdsa.clone(), ecdsa, Algorithm::Rsa { hash: None }]
            .map(|kind| PrivateKey::random(&mut safe_rng(), kind).expect("a new key"))
    })
}

pub(super) async fn make_host_keys() {
    tokio::task::spawn_blocking(host_keys)
        .await
        .expect("new host keys");
}

pub(super) fn host_key(second: bool, legacy: bool) -> Fingerprint {
    let key = if legacy { 2 } else { usize::from(second) };
    fingerprint(host_keys()[key].public_key())
}

fn config(second_keys: bool, legacy: bool) -> server::Config {
    let [first, second, rsa] = host_keys();
    let ecdsa = if second_keys { second } else { first };
    let mut config = server::Config::default();
    config.server_id = SshId::Standard(Cow::Borrowed("SSH-2.0-dropbear_2020.81"));
    config.keys = vec![rsa.clone(), ecdsa.clone()];
    config.auth_rejection_time = Duration::from_millis(5);
    config.nodelay = true;
    if legacy {
        config.keys = vec![rsa.clone()];
        config.preferred = Preferred {
            kex: Cow::Borrowed(&[kex::DH_G14_SHA1]),
            key: Cow::Borrowed(&[Algorithm::Rsa { hash: None }]),
            cipher: Cow::Borrowed(&[cipher::AES_128_CBC]),
            mac: Cow::Borrowed(&[mac::HMAC_SHA1]),
            ..Preferred::DEFAULT
        };
    }
    config
}

/// Counts something that is open, until it is dropped.
struct Open {
    shared: Arc<Shared>,
    counter: fn(&mut super::Counts) -> &mut usize,
}

impl Open {
    fn new(shared: &Arc<Shared>, counter: fn(&mut super::Counts) -> &mut usize) -> Self {
        *counter(&mut lock(&shared.counts)) += 1;
        Self {
            shared: shared.clone(),
            counter,
        }
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        *(self.counter)(&mut lock(&self.shared.counts)) -= 1;
    }
}

/// Serves one TCP connection to its end.
pub(super) async fn serve(stream: TcpStream, shared: Arc<Shared>) {
    lock(&shared.counts).connections += 1;
    let _open = Open::new(&shared, |counts| &mut counts.open_connections);
    let Ok((mut stream, socket)) = with_guard(stream) else {
        return;
    };
    let socket = Arc::new(socket);
    if shared.now().silent_port {
        while !matches!(stream.read(&mut [0; 256]).await, Ok(0) | Err(_)) {}
        return;
    }
    let second_keys = *lock(&shared.second_keys);
    let config = Arc::new(config(second_keys, shared.now().legacy_ssh));
    let door = Door {
        shared,
        socket: socket.clone(),
        waiting: None,
    };
    if let Ok(session) = server::run_stream(config, stream, door).await {
        let _ = session.await;
    }
    socket.shut();
}

struct Door {
    shared: Arc<Shared>,
    socket: Arc<Socket>,
    /// A channel request that gets no answer. Dropping it would be one.
    waiting: Option<ChannelOpenHandle>,
}

impl Door {
    fn other_login(&self) -> Auth {
        lock(&self.shared.counts).other_logins += 1;
        Auth::reject()
    }
}

impl server::Handler for Door {
    type Error = russh::Error;

    async fn auth_none(&mut self, _user: &str) -> Result<Auth, russh::Error> {
        Ok(self.other_login())
    }

    async fn auth_publickey_offered(
        &mut self,
        _user: &str,
        _key: server::PublicKeyOffer<'_>,
    ) -> Result<Auth, russh::Error> {
        Ok(self.other_login())
    }

    async fn auth_keyboard_interactive<'a>(
        &'a mut self,
        _user: &str,
        _submethods: &str,
        _response: Option<server::Response<'a>>,
    ) -> Result<Auth, russh::Error> {
        Ok(self.other_login())
    }

    async fn auth_password(&mut self, user: &str, password: &str) -> Result<Auth, russh::Error> {
        lock(&self.shared.counts).logins += 1;
        let refused = |methods| Auth::Reject {
            proceed_with_methods: Some(methods),
            partial_success: false,
        };
        Ok(match self.shared.now().password {
            PasswordAnswer::Check
                if user == self.shared.user() && password == self.shared.password =>
            {
                Auth::Accept
            }
            PasswordAnswer::Check | PasswordAnswer::Refuse => {
                refused(MethodSet::server_supported())
            }
            PasswordAnswer::RefuseForGood => refused(MethodSet::empty()),
            PasswordAnswer::Cut => {
                self.socket.shut();
                return Err(russh::Error::Disconnect);
            }
            PasswordAnswer::Silent => std::future::pending().await,
        })
    }

    async fn channel_open_direct_tcpip(
        &mut self,
        channel: Channel<Msg>,
        host: &str,
        port: u32,
        _origin: &str,
        _origin_port: u32,
        reply: ChannelOpenHandle,
        _session: &mut Session,
    ) -> Result<(), russh::Error> {
        if self.shared.now().channel_silent {
            self.waiting = Some(reply);
            return Ok(());
        }
        if (host, port) != ("127.0.0.1", 20002) {
            return Ok(()); // Dropping the reply refuses the channel.
        }
        reply.accept().await;
        let shared = self.shared.clone();
        let socket = self.socket.clone();
        tokio::spawn(async move {
            let _open = Open::new(&shared, |counts| &mut counts.open_channels);
            if channel::serve(channel.into_stream(), &shared).await == channel::End::Cut {
                socket.shut();
            }
        });
        Ok(())
    }
}
