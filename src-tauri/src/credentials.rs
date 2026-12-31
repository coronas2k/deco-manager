//! The login of the Deco account, kept in the login store of the system.
//!
//! The router needs the password itself, so it is not hashed. The store holds
//! the only copy on disk. When it cannot be used, the login stays in memory for
//! this run; there is no file as a second choice.
//!
//! Errors of the store can contain the stored bytes. They are replaced by fixed
//! text here and never shown or logged.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use keyring_core::{CredentialStore, Entry, Error};
use serde::{Deserialize, Serialize};

const SERVICE: &str = "Deco";
const ACCOUNT: &str = "login";

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedLogin {
    pub host: String,
    pub email: String,
    pub password: String,
}

impl std::fmt::Debug for SavedLogin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SavedLogin")
            .field("password", &"redacted")
            .finish_non_exhaustive()
    }
}

impl SavedLogin {
    fn is_complete(&self) -> bool {
        !self.host.trim().is_empty() && !self.email.trim().is_empty() && !self.password.is_empty()
    }
}

/// The part of the login that the interface may see.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct SavedLoginView {
    pub host: String,
    pub email: String,
}

impl From<SavedLogin> for SavedLoginView {
    fn from(login: SavedLogin) -> Self {
        Self {
            host: login.host,
            email: login.email,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum StoreError {
    #[error("The login is incomplete.")]
    Incomplete,
    #[error("The login store is locked.")]
    Locked,
    #[error("The login store could not be used.")]
    Failed,
}

impl From<Error> for StoreError {
    fn from(error: Error) -> Self {
        match error {
            Error::NoStorageAccess(_) => Self::Locked,
            _ => Self::Failed,
        }
    }
}

/// The three calls that touch the store. Tests supply their own.
pub trait SecretStore {
    fn read(&self) -> Result<String, Error>;
    fn write(&self, secret: &str) -> Result<(), Error>;
    fn delete(&self) -> Result<(), Error>;
}

/// Every call can block on an unlock prompt: never use it on the main thread.
#[derive(Default)]
pub struct LoginStore<S> {
    store: S,
    /// Login of this run that the store did not accept.
    unsaved: Mutex<Option<SavedLogin>>,
    /// How often the user has forgotten the login.
    forgotten: AtomicU64,
    /// Held while the entry changes, so that a slow save cannot undo a "forget".
    changing: Mutex<()>,
}

impl<S: SecretStore> LoginStore<S> {
    /// An entry that is missing, damaged or unreadable counts as no login.
    pub fn load(&self) -> Option<SavedLogin> {
        if let Some(login) = self.unsaved().clone() {
            return Some(login);
        }
        let secret = self.store.read().ok()?;
        serde_json::from_str(&secret)
            .ok()
            .filter(SavedLogin::is_complete)
    }

    /// Take it when the user asks for a connection, for the [`save`](Self::save)
    /// that may follow. Never blocks.
    pub fn ticket(&self) -> u64 {
        self.forgotten.load(Ordering::SeqCst)
    }

    /// Keeps the login in any case. An error means that it lasts for this run
    /// only, and the user has to be told so. Does nothing when the user has
    /// forgotten the login since `ticket`.
    pub fn save(&self, login: SavedLogin, ticket: u64) -> Result<(), StoreError> {
        if !login.is_complete() {
            return Err(StoreError::Incomplete);
        }
        let _changing = crate::lock(&self.changing);
        if ticket != self.ticket() {
            return Ok(());
        }
        let secret = serde_json::to_string(&login).map_err(|_| StoreError::Failed)?;
        let result = self.store.write(&secret).map_err(StoreError::from);
        *self.unsaved() = result.is_err().then_some(login);
        result
    }

    pub fn forget(&self) -> Result<(), StoreError> {
        self.forgotten.fetch_add(1, Ordering::SeqCst);
        let _changing = crate::lock(&self.changing);
        *self.unsaved() = None;
        match self.store.delete() {
            Ok(()) | Err(Error::NoEntry) => Ok(()),
            Err(error) => Err(error.into()),
        }
    }

    fn unsaved(&self) -> std::sync::MutexGuard<'_, Option<SavedLogin>> {
        crate::lock(&self.unsaved)
    }
}

/// The login store of the system, opened at first use. A failure is not
/// remembered, so the next use tries again.
#[derive(Default)]
pub struct SystemStore {
    opened: Mutex<Option<Arc<CredentialStore>>>,
}

impl SystemStore {
    fn entry(&self) -> Result<Entry, Error> {
        let mut opened = crate::lock(&self.opened);
        let store = match &*opened {
            Some(store) => store,
            None => opened.insert(open()?),
        };
        store.build(SERVICE, ACCOUNT, None)
    }
}

impl SecretStore for SystemStore {
    fn read(&self) -> Result<String, Error> {
        self.entry()?.get_password()
    }

    fn write(&self, secret: &str) -> Result<(), Error> {
        self.entry()?.set_password(secret)
    }

    fn delete(&self) -> Result<(), Error> {
        self.entry()?.delete_credential()
    }
}

#[cfg(target_os = "macos")]
fn open() -> Result<Arc<CredentialStore>, Error> {
    Ok(apple_native_keyring_store::keychain::Store::new()?)
}

/// The default store is the local one, which iCloud does not synchronise.
#[cfg(target_os = "ios")]
fn open() -> Result<Arc<CredentialStore>, Error> {
    Ok(apple_native_keyring_store::protected::Store::new()?)
}

#[cfg(windows)]
fn open() -> Result<Arc<CredentialStore>, Error> {
    Ok(windows_native_keyring_store::Store::new()?)
}

#[cfg(target_os = "linux")]
fn open() -> Result<Arc<CredentialStore>, Error> {
    Ok(zbus_secret_service_keyring_store::Store::new()?)
}

#[cfg(target_os = "android")]
fn open() -> Result<Arc<CredentialStore>, Error> {
    Ok(android_native_keyring_store::Store::new()?)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    const SECRET: &str = "synthetic-secret";

    /// Stands in for the store of the system, which tests must not touch.
    #[derive(Default)]
    pub struct FakeStore {
        entry: Mutex<Option<String>>,
        failure: Option<fn() -> Error>,
    }

    impl FakeStore {
        fn check(&self) -> Result<(), Error> {
            self.failure.map_or(Ok(()), |error| Err(error()))
        }
    }

    impl SecretStore for FakeStore {
        fn read(&self) -> Result<String, Error> {
            self.check()?;
            crate::lock(&self.entry).clone().ok_or(Error::NoEntry)
        }

        fn write(&self, secret: &str) -> Result<(), Error> {
            self.check()?;
            *crate::lock(&self.entry) = Some(secret.into());
            Ok(())
        }

        fn delete(&self) -> Result<(), Error> {
            self.check()?;
            crate::lock(&self.entry)
                .take()
                .map(drop)
                .ok_or(Error::NoEntry)
        }
    }

    fn working() -> LoginStore<FakeStore> {
        LoginStore::default()
    }

    fn failing(failure: fn() -> Error) -> LoginStore<FakeStore> {
        let store = FakeStore {
            failure: Some(failure),
            ..FakeStore::default()
        };
        LoginStore {
            store,
            unsaved: Mutex::default(),
            forgotten: AtomicU64::default(),
            changing: Mutex::default(),
        }
    }

    fn locked() -> Error {
        Error::NoStorageAccess(Box::new(std::io::Error::other(SECRET)))
    }

    fn no_service() -> Error {
        Error::PlatformFailure(Box::new(std::io::Error::other(SECRET)))
    }

    fn login() -> SavedLogin {
        SavedLogin {
            host: "192.0.2.1".into(),
            email: "person@example.com".into(),
            password: SECRET.into(),
        }
    }

    #[test]
    fn saved_login_comes_back_and_can_be_forgotten() {
        let logins = working();
        assert_eq!(logins.load(), None);
        assert_eq!(logins.save(login(), 0), Ok(()));
        assert_eq!(logins.load(), Some(login()));
        assert_eq!(logins.forget(), Ok(()));
        assert_eq!(logins.load(), None);
        assert_eq!(logins.forget(), Ok(()), "nothing saved is not an error");
    }

    #[test]
    fn a_late_save_does_not_bring_back_a_forgotten_login() {
        for logins in [working(), failing(locked)] {
            let ticket = logins.ticket();
            let _ = logins.forget();
            assert_eq!(logins.save(login(), ticket), Ok(()));
            assert_eq!(logins.load(), None);
            let _ = logins.save(login(), logins.ticket());
            assert_eq!(logins.load(), Some(login()), "a new sign-in counts");
        }
    }

    #[test]
    fn refused_login_lasts_for_this_run() {
        for (failure, error) in [
            (locked as fn() -> Error, StoreError::Locked),
            (no_service, StoreError::Failed),
        ] {
            let logins = failing(failure);
            assert_eq!(logins.save(login(), 0), Err(error));
            assert_eq!(logins.load(), Some(login()));
            assert_eq!(logins.forget(), Err(error));
            assert_eq!(logins.load(), None, "forgotten in memory as well");
        }
    }

    #[test]
    fn damaged_or_incomplete_entry_is_no_login() {
        for entry in [
            "not json",
            r#"{"host":"192.0.2.1","email":"person@example.com","password":""}"#,
        ] {
            let logins = working();
            logins.store.write(entry).expect("fake store");
            assert_eq!(logins.load(), None);
        }
        let mut incomplete = login();
        incomplete.host = " ".into();
        assert_eq!(working().save(incomplete, 0), Err(StoreError::Incomplete));
    }

    #[test]
    fn password_is_in_no_output() {
        let view = SavedLoginView::from(login());
        let outputs = [
            format!("{:?}", login()),
            format!("{view:?}"),
            serde_json::to_string(&view).expect("serialises"),
            StoreError::from(locked()).to_string(),
            StoreError::from(no_service()).to_string(),
        ];
        for output in outputs {
            assert!(!output.contains(SECRET), "{output}");
        }
    }
}
