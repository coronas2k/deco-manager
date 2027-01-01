//! The login of the Deco account, and which part of it goes where.

use serde::{Deserialize, Serialize};

use crate::arguments;
use crate::session::Command;

const NO_SAVED_LOGIN: &str = "No login is saved. Type the password.";
const OTHER_LOGIN: &str = "This is not the saved login. Type the password.";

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
    pub fn is_complete(&self) -> bool {
        !self.host.trim().is_empty() && !self.email.trim().is_empty() && !self.password.is_empty()
    }

    /// The same address and email, whatever the password.
    pub fn same_account(&self, other: &Self) -> bool {
        self.is_for(&other.host, &other.email)
    }

    fn is_for(&self, host: &str, email: &str) -> bool {
        let same = |a: &str, b: &str| a.trim().to_lowercase() == b.trim().to_lowercase();
        same(&self.host, host) && same(&self.email, email)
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

/// Checks what the user entered before they pressed Connect. `ticket` is the one
/// for [`crate::Shell::save_login`]. Without a password the `saved` login is used,
/// and only then it is loaded.
pub async fn connect_command(
    host: &str,
    email: &str,
    password: Option<String>,
    ticket: u64,
    saved: impl Future<Output = Option<SavedLogin>>,
) -> Result<Command, &'static str> {
    let host = arguments::address(host)?;
    let email = arguments::email(email)?;
    Ok(match password {
        Some(password) => Command::Connect {
            login: SavedLogin {
                host,
                email,
                password: arguments::password(password)?,
            },
            save: Some(ticket),
        },
        None => Command::Connect {
            login: same_login(saved.await, &host, &email)?,
            save: None,
        },
    })
}

/// The saved login, if it is the one the user sees. Its password must not go to
/// another address or account.
fn same_login(
    saved: Option<SavedLogin>,
    host: &str,
    email: &str,
) -> Result<SavedLogin, &'static str> {
    match saved {
        None => Err(NO_SAVED_LOGIN),
        Some(login) if login.is_for(host, email) => Ok(login),
        Some(_) => Err(OTHER_LOGIN),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The saved password goes only where it went before.
    #[test]
    fn a_saved_password_stays_with_its_address_and_email() {
        let saved = || {
            Some(SavedLogin {
                host: "deco.lan".into(),
                email: "person@example.com".into(),
                password: "synthetic".into(),
            })
        };
        assert!(same_login(saved(), "Deco.lan", "Person@example.com").is_ok());
        let error = same_login(saved(), "192.0.2.9", "person@example.com");
        assert_eq!(error, Err(OTHER_LOGIN));
        let error = same_login(saved(), "deco.lan", "other@example.com");
        assert_eq!(error, Err(OTHER_LOGIN));
        let error = same_login(None, "deco.lan", "person@example.com");
        assert_eq!(error, Err(NO_SAVED_LOGIN));
    }
}
