//! Who may use this server: the access password, the sign-ins and the waits after
//! wrong guesses. None of this has to do with the router's password.

use std::collections::HashMap;
use std::fs;
use std::io::ErrorKind;
use std::net::{IpAddr, Ipv6Addr};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use argon2::Argon2;
use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use base64::Engine;
use base64::prelude::BASE64_URL_SAFE_NO_PAD;
use deco_session::lock;
use deco_session::record::write_private;
use ring::digest::{SHA256, digest};
use ring::rand::{SecureRandom, SystemRandom};
use tokio::sync::watch;
use tokio::time::Instant;

use crate::{Config, Times};

const FILE: &str = "access-password";
/// In characters. There is one password for everybody, and no second factor.
const SHORTEST: usize = 12;
/// In bytes.
const LONGEST: usize = 1024;
/// More browsers than a household has. The one unused for longest makes room.
const MOST_SIGN_INS: usize = 100;
/// Wrong guesses before the waits begin.
const FREE_GUESSES: u32 = 5;
const LONGEST_WAIT: Duration = Duration::from_secs(5 * 60);
/// After this time without a guess an address starts again.
const GUESSES_KEPT: Duration = Duration::from_secs(60 * 60);
const MOST_ADDRESSES: usize = 1000;

pub const SIGN_IN_LIFE: Duration = Duration::from_secs(30 * 24 * 60 * 60);

pub struct Access {
    /// `None` when the owner has not set a password. Nobody can sign in then.
    hash: Option<Arc<str>>,
    /// Checks one password at a time: each takes much memory on purpose.
    checking: tokio::sync::Mutex<()>,
    guesses: Mutex<HashMap<IpAddr, Guesses>>,
    sign_ins: Mutex<HashMap<[u8; 32], SignIn>>,
    first_wait: Duration,
    unused_life: Duration,
}

struct Guesses {
    wrong: u32,
    last: Instant,
    next_at: Instant,
}

struct SignIn {
    since: Instant,
    used: Instant,
    /// Dropped with the sign-in, which ends the streams that belong to it.
    alive: watch::Sender<()>,
}

/// Ends when the sign-in ends.
#[derive(Clone)]
pub struct Signed(watch::Receiver<()>);

impl Signed {
    pub async fn ended(&mut self) {
        while self.0.changed().await.is_ok() {}
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    NoPasswordSet,
    Wrong,
    /// Too many wrong guesses from this address.
    Wait(Duration),
}

impl Access {
    /// The password comes from the file the owner names, else from the hash that
    /// `set-password` left in the data folder.
    pub fn load(config: &Config, times: &Times) -> Result<Self, String> {
        let hash = match &config.access_password_file {
            Some(file) => {
                let text = fs::read_to_string(file)
                    .map_err(|_| "the file in DECO_ACCESS_PASSWORD_FILE cannot be read")?;
                Some(hash(first_line(&text))?)
            }
            None => stored(&config.data)?,
        };
        Ok(Self {
            hash: hash.map(Into::into),
            checking: tokio::sync::Mutex::default(),
            guesses: Mutex::default(),
            sign_ins: Mutex::default(),
            first_wait: times.first_wait,
            unused_life: times.sign_in_unused,
        })
    }

    pub fn has_password(&self) -> bool {
        self.hash.is_some()
    }

    /// Checks a guess and makes a new sign-in. Returns the secret for the cookie.
    pub async fn sign_in(&self, guess: String, from: IpAddr) -> Result<String, Refused> {
        let from = neighbourhood(from);
        self.wait(from)?;
        let _one_at_a_time = self.checking.lock().await;
        // Others may have guessed from there while this one was in the queue.
        self.wait(from)?;
        if !self.matches(guess).await? {
            self.guessed_wrong(from);
            return Err(Refused::Wrong);
        }
        lock(&self.guesses).remove(&from);
        Ok(self.new_sign_in())
    }

    /// Whether somebody is about to send the access password to the router. That
    /// would cost the one attempt there.
    pub async fn is_access_password(&self, text: &str) -> bool {
        let _one_at_a_time = self.checking.lock().await;
        self.matches(text.to_owned()).await.unwrap_or(false)
    }

    async fn matches(&self, guess: String) -> Result<bool, Refused> {
        let hash = Arc::clone(self.hash.as_ref().ok_or(Refused::NoPasswordSet)?);
        if guess.len() > LONGEST {
            return Ok(false);
        }
        let checked = tokio::task::spawn_blocking(move || {
            PasswordHash::new(&hash).is_ok_and(|hash| {
                Argon2::default()
                    .verify_password(guess.as_bytes(), &hash)
                    .is_ok()
            })
        });
        Ok(checked.await.unwrap_or(false))
    }

    fn wait(&self, from: IpAddr) -> Result<(), Refused> {
        let now = Instant::now();
        match lock(&self.guesses).get(&from) {
            Some(guesses) if guesses.next_at > now => Err(Refused::Wait(guesses.next_at - now)),
            _ => Ok(()),
        }
    }

    fn guessed_wrong(&self, from: IpAddr) {
        let now = Instant::now();
        let mut all = lock(&self.guesses);
        all.retain(|_, guesses| now < guesses.last + GUESSES_KEPT);
        if all.len() >= MOST_ADDRESSES
            && !all.contains_key(&from)
            && let Some(oldest) = all.iter().min_by_key(|(_, guesses)| guesses.last)
        {
            let oldest = *oldest.0;
            all.remove(&oldest);
        }
        let guesses = all.entry(from).or_insert(Guesses {
            wrong: 0,
            last: now,
            next_at: now,
        });
        guesses.wrong = guesses.wrong.saturating_add(1);
        guesses.last = now;
        if let Some(doublings) = guesses.wrong.checked_sub(FREE_GUESSES) {
            let factor = 2_u32.saturating_pow(doublings);
            guesses.next_at = now + self.first_wait.saturating_mul(factor).min(LONGEST_WAIT);
        }
    }

    fn new_sign_in(&self) -> String {
        let mut secret = [0; 32];
        SystemRandom::new()
            .fill(&mut secret)
            .expect("the system has random numbers");
        let now = Instant::now();
        let mut all = lock(&self.sign_ins);
        all.retain(|_, sign_in| self.is_valid(sign_in, now));
        if all.len() >= MOST_SIGN_INS
            && let Some(oldest) = all.iter().min_by_key(|(_, sign_in)| sign_in.used)
        {
            let oldest = *oldest.0;
            all.remove(&oldest);
        }
        let secret = BASE64_URL_SAFE_NO_PAD.encode(secret);
        let sign_in = SignIn {
            since: now,
            used: now,
            alive: watch::Sender::new(()),
        };
        all.insert(key(&secret), sign_in);
        secret
    }

    fn is_valid(&self, sign_in: &SignIn, now: Instant) -> bool {
        now < sign_in.since + SIGN_IN_LIFE && now < sign_in.used + self.unused_life
    }

    /// Looks a cookie up.
    pub fn signed(&self, secret: &str) -> Option<Signed> {
        let now = Instant::now();
        let mut all = lock(&self.sign_ins);
        let key = key(secret);
        let sign_in = all.get_mut(&key)?;
        if !self.is_valid(sign_in, now) {
            all.remove(&key);
            return None;
        }
        sign_in.used = now;
        Some(Signed(sign_in.alive.subscribe()))
    }

    pub fn sign_out(&self, secret: &str) {
        lock(&self.sign_ins).remove(&key(secret));
    }
}

/// Only this is kept, so neither the memory nor the time of the search tells a
/// cookie.
fn key(secret: &str) -> [u8; 32] {
    let hash = digest(&SHA256, secret.as_bytes());
    hash.as_ref().try_into().expect("32 bytes")
}

/// One home often has a whole IPv6 network, so guesses count for its /64.
fn neighbourhood(from: IpAddr) -> IpAddr {
    match from {
        IpAddr::V4(_) => from,
        IpAddr::V6(ip) => Ipv6Addr::from_bits(ip.to_bits() >> 64 << 64).into(),
    }
}

/// The text without the line break that editors add. Spaces count.
pub fn first_line(text: &str) -> &str {
    text.lines().next().unwrap_or_default()
}

fn hash(password: &str) -> Result<String, String> {
    if password.chars().count() < SHORTEST || password.len() > LONGEST {
        return Err(format!(
            "the access password needs at least {SHORTEST} characters"
        ));
    }
    let hash = Argon2::default().hash_password(password.as_bytes());
    let hash = hash.map_err(|_| "the access password could not be hashed")?;
    Ok(hash.to_string())
}

fn stored(data: &Path) -> Result<Option<String>, String> {
    match fs::read_to_string(data.join(FILE)) {
        Ok(text) if PasswordHash::new(text.trim()).is_ok() => Ok(Some(text.trim().to_owned())),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        _ => {
            Err("the stored access password cannot be read. Run `deco-server set-password`".into())
        }
    }
}

/// Stores the hash of a new access password.
pub fn set_password(data: &Path, password: &str) -> Result<(), String> {
    let hash = hash(password)?;
    write_private(data, FILE, hash.as_bytes())
        .map_err(|_| "the access password could not be stored in the data folder".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    const PASSWORD: &str = "synthetic access";

    fn access(name: &str) -> (Access, std::path::PathBuf) {
        let data = std::env::temp_dir().join(format!("deco-access-{name}-{}", std::process::id()));
        set_password(&data, PASSWORD).expect("stored");
        let config = Config::read([("DECO_DATA".into(), data.clone().into())]).expect("valid");
        let access = Access::load(&config, &Times::default()).expect("loaded");
        (access, data)
    }

    async fn guess(access: &Access, text: &str, from: &str) -> Result<String, Refused> {
        let from = from.parse().expect("an address");
        access.sign_in(text.into(), from).await
    }

    /// WEB-21.
    #[tokio::test]
    async fn only_a_hash_is_stored_for_this_user() {
        let (access, data) = access("hash");
        let text = fs::read_to_string(data.join(FILE)).expect("file");
        assert!(text.starts_with("$argon2id$") && !text.contains(PASSWORD));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(data.join(FILE)).expect("file").permissions();
            assert_eq!(mode.mode() & 0o777, 0o600);
        }
        assert!(guess(&access, PASSWORD, "192.0.2.7").await.is_ok());
        assert!(access.is_access_password(PASSWORD).await);
        assert!(!access.is_access_password("another").await);
        assert!(set_password(&data, "elevenchars").is_err());
        assert!(set_password(&data, &"x".repeat(1025)).is_err());
        fs::write(data.join(FILE), "damaged").expect("written");
        assert!(stored(&data).is_err(), "not the same as no password");
        fs::remove_dir_all(data).expect("removed");
    }

    /// WEB-21.
    #[tokio::test(start_paused = true)]
    async fn wrong_guesses_wait_longer_and_longer() {
        let (access, data) = access("guesses");
        for _ in 0..5 {
            let answer = guess(&access, "wrong", "192.0.2.7").await;
            assert_eq!(answer, Err(Refused::Wrong));
        }
        let signed = access.signed(&access.new_sign_in());
        let mut waited = Vec::new();
        for _ in 0..12 {
            // Also the right password has to wait, or the wait would tell it.
            let answer = guess(&access, PASSWORD, "192.0.2.7").await;
            let Err(Refused::Wait(time)) = answer else {
                panic!("{answer:?}");
            };
            waited.push(time.as_secs());
            tokio::time::sleep(time).await;
            let answer = guess(&access, "wrong", "192.0.2.7").await;
            assert_eq!(answer, Err(Refused::Wrong));
        }
        assert_eq!(waited[..4], [2, 4, 8, 16]);
        assert_eq!(waited.iter().max(), Some(&300), "never more");
        assert!(signed.is_some(), "a valid sign-in does not wait");
        assert!(guess(&access, PASSWORD, "192.0.2.8").await.is_ok());
        tokio::time::sleep(LONGEST_WAIT).await;
        assert!(guess(&access, PASSWORD, "192.0.2.7").await.is_ok());
        fs::remove_dir_all(data).expect("removed");
    }

    #[test]
    fn guesses_of_one_ipv6_network_count_together() {
        let near = |text: &str| neighbourhood(text.parse().expect("an address"));
        assert_eq!(near("2001:db8::1"), near("2001:db8::ffff:1"));
        assert_ne!(near("2001:db8::1"), near("2001:db8:0:1::1"));
        assert_ne!(near("192.0.2.1"), near("192.0.2.2"));
    }

    /// WEB-23.
    #[tokio::test(start_paused = true)]
    async fn a_sign_in_ends() {
        const DAY: Duration = Duration::from_secs(24 * 60 * 60);
        let (access, data) = access("ends");
        let unused = access.new_sign_in();
        let used = access.new_sign_in();
        assert_ne!(unused, used);
        for day in 0..29 {
            assert!(access.signed(&used).is_some(), "day {day}");
            tokio::time::sleep(DAY).await;
        }
        assert!(access.signed(&unused).is_none());
        tokio::time::sleep(DAY).await;
        assert!(access.signed(&used).is_none(), "30 days in total");

        let secret = access.new_sign_in();
        let mut signed = access.signed(&secret).expect("signed in");
        access.sign_out(&secret);
        signed.ended().await;
        assert!(access.signed(&secret).is_none());
        assert!(access.signed("").is_none());

        let first = access.new_sign_in();
        tokio::time::sleep(Duration::from_secs(1)).await;
        for _ in 0..MOST_SIGN_INS {
            access.new_sign_in();
        }
        assert!(access.signed(&first).is_none(), "the oldest makes room");
        fs::remove_dir_all(data).expect("removed");
    }
}
