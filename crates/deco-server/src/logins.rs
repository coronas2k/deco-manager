//! The TP-Link login. It lives in memory and nowhere else (WEB-30).

use std::sync::Mutex;

use deco_session::{SavedLogin, lock};

#[derive(Default)]
pub struct Logins(Mutex<Kept>);

#[derive(Default)]
struct Kept {
    login: Option<SavedLogin>,
    /// How often somebody has forgotten the login.
    forgotten: u64,
}

impl Logins {
    pub fn load(&self) -> Option<SavedLogin> {
        lock(&self.0).login.clone()
    }

    /// Take it when somebody presses Connect, for the [`save`](Self::save) that may
    /// follow.
    pub fn ticket(&self) -> u64 {
        lock(&self.0).forgotten
    }

    /// Keeps a login that the router accepted, unless it was forgotten since.
    pub fn save(&self, login: SavedLogin, ticket: u64) {
        let mut kept = lock(&self.0);
        if kept.forgotten == ticket {
            kept.login = Some(login);
        }
    }

    pub fn forget(&self) {
        let mut kept = lock(&self.0);
        kept.login = None;
        kept.forgotten += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_forgotten_login_does_not_come_back() {
        let login = SavedLogin {
            host: "192.0.2.1".into(),
            email: "person@example.com".into(),
            password: "synthetic".into(),
        };
        let logins = Logins::default();
        let before = logins.ticket();
        logins.save(login.clone(), before);
        assert!(logins.load().is_some());
        logins.forget();
        logins.save(login.clone(), before);
        assert!(logins.load().is_none());
        logins.save(login, logins.ticket());
        assert!(logins.load().is_some());
    }
}
