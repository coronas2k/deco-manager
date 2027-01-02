//! Checks what the interface sends. The page is not trusted more than any other
//! input: a command uses a value only after it went through here.

use crate::{ChangeAction, ChangeRequest};

pub const BAD_ADDRESS: &str = "Enter the IP address or name of the Deco.";
pub const BAD_EMAIL: &str = "Enter the email address of the TP-Link account.";
pub const BAD_PASSWORD: &str = "Enter the password of the TP-Link account.";
const BAD_REPLY: &str = "This is not an answer of the Deco.";
const LONGEST_REPLY: usize = 4096;
pub const BAD_FINGERPRINT: &str = "This is not a fingerprint.";

/// Longest name in the DNS.
const LONGEST_ADDRESS: usize = 253;
/// Longest address that mail can be sent to.
const LONGEST_EMAIL: usize = 254;
/// Far above what an account allows, and small enough for one packet.
const LONGEST_PASSWORD: usize = 1024;
const LONGEST_FINGERPRINT: usize = 100;

/// An IPv4 address or a host name, without spaces around it. Whether it is in the
/// home network is checked before anything is sent to it.
pub fn address(text: &str) -> Result<String, &'static str> {
    let text = text.trim();
    let allowed = |c: char| c.is_ascii_alphanumeric() || c == '.' || c == '-';
    let first = text.starts_with(|c: char| c.is_ascii_alphanumeric());
    if first && text.len() <= LONGEST_ADDRESS && text.chars().all(allowed) {
        Ok(text.to_owned())
    } else {
        Err(BAD_ADDRESS)
    }
}

pub fn email(text: &str) -> Result<String, &'static str> {
    let text = text.trim();
    let whole =
        matches!(text.split_once('@'), Some((name, host)) if !name.is_empty() && !host.is_empty());
    let odd = |c: char| c.is_control() || c.is_whitespace();
    if whole && text.len() <= LONGEST_EMAIL && !text.contains(odd) {
        Ok(text.to_owned())
    } else {
        Err(BAD_EMAIL)
    }
}

/// Every character counts, also a space at the end: nothing is removed.
pub fn password(text: String) -> Result<String, &'static str> {
    if text.is_empty() || text.len() > LONGEST_PASSWORD {
        Err(BAD_PASSWORD)
    } else {
        Ok(text)
    }
}

pub fn fingerprint(text: String) -> Result<String, &'static str> {
    let base64 = |c: char| c.is_ascii_alphanumeric() || c == '+' || c == '/' || c == '=';
    match text.strip_prefix("SHA256:") {
        Some(hash)
            if !hash.is_empty()
                && text.len() <= LONGEST_FINGERPRINT
                && hash.chars().all(base64) =>
        {
            Ok(text)
        }
        _ => Err(BAD_FINGERPRINT),
    }
}

/// The answer about a setting that the page showed. It is only compared with a
/// fresh one, never sent.
pub fn setting_reply(text: &str) -> Result<serde_json::Value, &'static str> {
    if text.len() > LONGEST_REPLY {
        return Err(BAD_REPLY);
    }
    serde_json::from_str(text).map_err(|_| BAD_REPLY)
}

/// A change as a page asks for it. The gate compares it with fresh answers; here is
/// only what can be wrong with it at first sight.
pub fn change_request(request: ChangeRequest) -> Result<ChangeRequest, &'static str> {
    match &request.action {
        ChangeAction::ToggleSetting { .. } => drop(setting_reply(&request.seen)?),
    }
    Ok(request)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses() {
        assert_eq!(address(" 192.0.2.1 "), Ok("192.0.2.1".into()));
        assert_eq!(address("deco-main.lan"), Ok("deco-main.lan".into()));
        for bad in [
            "",
            " ",
            "-oProxyCommand=x",
            "192.0.2.1:22",
            "http://192.0.2.1",
            "user@192.0.2.1",
            "a b",
            "fe80::1",
            "deco\n",
            &"a".repeat(254),
        ] {
            let result = address(bad);
            // A line break at the end is a space around the address.
            assert_eq!(result.is_err(), bad != "deco\n", "{bad:?}");
        }
    }

    #[test]
    fn emails() {
        let good = "person@example.com";
        assert_eq!(email(" person@example.com "), Ok(good.into()));
        let long = format!("{}@example.com", "a".repeat(250));
        for bad in [
            "",
            "person",
            "@example.com",
            "person@",
            "a b@c.d",
            "a\0@c.d",
            &long,
        ] {
            assert_eq!(email(bad), Err(BAD_EMAIL), "{bad:?}");
        }
    }

    #[test]
    fn passwords_keep_their_spaces() {
        assert_eq!(password(" synthetic ".into()), Ok(" synthetic ".into()));
        assert_eq!(password(String::new()), Err(BAD_PASSWORD));
        assert_eq!(password("x".repeat(1025)), Err(BAD_PASSWORD));
    }

    #[test]
    fn light_replies() {
        let reply = setting_reply(r#"{ "enable": true }"#);
        assert_eq!(reply, Ok(serde_json::json!({ "enable": true })));
        assert_eq!(setting_reply("{"), Err(BAD_REPLY));
        assert_eq!(setting_reply(&"1".repeat(5000)), Err(BAD_REPLY));
    }

    #[test]
    fn a_switch_needs_the_answer_that_was_seen() {
        let action = ChangeAction::ToggleSetting {
            setting: crate::Setting::Upnp,
            on: true,
        };
        for (seen, good) in [(r#"{ "enable": false }"#, true), ("", false), ("{", false)] {
            let (action, seen) = (action.clone(), seen.to_owned());
            let checked = change_request(ChangeRequest { action, seen });
            assert_eq!(checked.is_ok(), good);
        }
    }

    #[test]
    fn fingerprints() {
        assert!(fingerprint("SHA256:abc+/9".into()).is_ok());
        for bad in ["", "SHA256:", "MD5:aa", "SHA256:<b>", "sha256:abc"] {
            assert_eq!(fingerprint(bad.into()), Err(BAD_FINGERPRINT), "{bad}");
        }
        assert!(fingerprint(format!("SHA256:{}", "a".repeat(100))).is_err());
    }
}
