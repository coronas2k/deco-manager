//! The Deco account login, stored in the macOS keychain.
//!
//! The password has to be recoverable for SSH, so it is not hashed. The keychain
//! holds the only copy at rest. Nothing in this module prints the secret, and
//! keychain errors are mapped to fixed text because some of them attach the
//! stored bytes.

use serde::{Deserialize, Serialize};

const SERVICE: &str = "Deco";
const ACCOUNT: &str = "login";

#[derive(Clone, Serialize, Deserialize)]
pub struct SavedLogin {
    pub host: String,
    pub email: String,
    pub password: String,
}

impl std::fmt::Debug for SavedLogin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SavedLogin")
            .field("host", &self.host)
            .field("email", &self.email)
            .field("password", &"redacted")
            .finish()
    }
}

pub fn load() -> Option<SavedLogin> {
    let entry = keyring::Entry::new(SERVICE, ACCOUNT).ok()?;
    let raw = match entry.get_password() {
        Ok(raw) => raw,
        Err(_) => return None,
    };
    decode(&raw)
}

pub fn save(login: &SavedLogin) -> Result<(), String> {
    let entry = keyring::Entry::new(SERVICE, ACCOUNT).map_err(keychain_message)?;
    let raw = encode(login)?;
    entry.set_password(&raw).map_err(keychain_message)
}

pub fn delete() -> Result<(), String> {
    let entry = keyring::Entry::new(SERVICE, ACCOUNT).map_err(keychain_message)?;
    map_delete_result(entry.delete_credential())
}

fn map_delete_result(result: Result<(), keyring::Error>) -> Result<(), String> {
    match result {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(err) => Err(keychain_message(err)),
    }
}

pub fn encode(login: &SavedLogin) -> Result<String, String> {
    if login.host.trim().is_empty() || login.email.trim().is_empty() || login.password.is_empty() {
        return Err("the login is incomplete".into());
    }
    serde_json::to_string(login).map_err(|_| "could not store the login".into())
}

pub fn decode(raw: &str) -> Option<SavedLogin> {
    let login: SavedLogin = serde_json::from_str(raw).ok()?;
    if login.host.trim().is_empty() || login.email.trim().is_empty() || login.password.is_empty() {
        return None;
    }
    Some(login)
}

fn keychain_message(err: keyring::Error) -> String {
    match err {
        keyring::Error::NoEntry => "no saved login".into(),
        keyring::Error::NoStorageAccess(_) => "the keychain is locked".into(),
        keyring::Error::NoDefaultStore => "the keychain is unavailable".into(),
        _ => "the keychain could not be used".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> SavedLogin {
        SavedLogin {
            host: "192.168.15.165".into(),
            email: "person@example.com".into(),
            password: "secret-value".into(),
        }
    }

    #[test]
    fn round_trip_keeps_the_three_fields() {
        let login = sample();
        let back = decode(&encode(&login).unwrap()).unwrap();
        assert_eq!(back.host, login.host);
        assert_eq!(back.email, login.email);
        assert_eq!(back.password, login.password);
    }

    #[test]
    fn decode_rejects_a_record_without_a_password() {
        let raw = r#"{"host":"192.168.15.165","email":"person@example.com","password":""}"#;
        assert!(decode(raw).is_none());
    }

    #[test]
    fn debug_hides_the_password() {
        let rendered = format!("{:?}", sample());
        assert!(!rendered.contains("secret-value"));
        assert!(rendered.contains("redacted"));
    }

    #[test]
    fn delete_result_treats_ok_and_no_entry_as_ok() {
        assert_eq!(map_delete_result(Ok(())), Ok(()));
        assert_eq!(map_delete_result(Err(keyring::Error::NoEntry)), Ok(()));
    }

    #[test]
    fn delete_result_maps_other_errors_to_fixed_text() {
        assert_eq!(
            map_delete_result(Err(keyring::Error::NoDefaultStore)),
            Err("the keychain is unavailable".into())
        );

        let locked = map_delete_result(Err(keyring::Error::NoStorageAccess(Box::new(
            std::io::Error::other("secret-value"),
        ))))
        .unwrap_err();
        assert_eq!(locked, "the keychain is locked");
        assert!(!locked.contains("secret-value"));

        let generic = map_delete_result(Err(keyring::Error::PlatformFailure(Box::new(
            std::io::Error::other("secret-value"),
        ))))
        .unwrap_err();
        assert_eq!(generic, "the keychain could not be used");
        assert!(!generic.contains("secret-value"));
    }
}
