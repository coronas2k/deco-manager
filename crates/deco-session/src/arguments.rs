//! Checks what the interface sends. The page is not trusted more than any other
//! input: a command uses a value only after it went through here.

use std::net::Ipv4Addr;

use crate::guard::Mac;
use crate::{ChangeAction, ChangeRequest};

pub const BAD_ADDRESS: &str = "Enter the IP address or name of the Deco.";
pub const BAD_EMAIL: &str = "Enter the email address of the TP-Link account.";
pub const BAD_PASSWORD: &str = "Enter the password of the TP-Link account.";
const BAD_REPLY: &str = "This is not an answer of the Deco.";
const LONGEST_REPLY: usize = 4096;
const BAD_SEEN: &str = "Deco cannot tell what was on the screen. Reload the page.";
pub const BAD_DEVICE: &str = "Enter a MAC address like 02-00-5E-20-00-01.";
pub const BAD_IP: &str = "Enter an IP address like 192.168.68.50.";
pub const BAD_MASK: &str = "Enter a subnet mask like 255.255.255.0.";
pub const BAD_NETWORK: &str =
    "This is not the first address of a network with this mask, like 10.20.0.0.";
pub const BAD_NAME: &str = "Enter a name without line breaks. It can have up to 64 letters, and fewer with accents or other scripts.";
pub const BAD_ROUTE_NAME: &str = "Enter a name without line breaks. It can have up to 32 letters, and fewer with accents or other scripts.";
const BAD_ENTRY: &str = "This is not an entry of the Deco.";
/// Identifiers of a Deco, a route and a priority: far longer than any that was seen.
const LONGEST_ID: usize = 128;
const MOST_MODES: usize = 32;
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
pub fn change_request(mut request: ChangeRequest) -> Result<ChangeRequest, &'static str> {
    if let ChangeAction::ToggleSetting { .. } = request.action {
        setting_reply(&request.seen)?;
        return Ok(request);
    }
    let hexadecimal = request.seen.bytes().all(|byte| byte.is_ascii_hexdigit());
    if request.seen.len() != 64 || !hexadecimal {
        return Err(BAD_SEEN);
    }
    match &mut request.action {
        ChangeAction::ToggleSetting { .. } | ChangeAction::AppQosDisable => {}
        ChangeAction::ClientRename { mac, name } => {
            device(mac)?;
            typed(name, pydeco::LONGEST_NAME, BAD_NAME)?;
        }
        ChangeAction::ClientMesh { mac, .. }
        | ChangeAction::ClientUnblock { mac }
        | ChangeAction::ReservationRemove { mac } => device(mac)?,
        ChangeAction::UnitLocation { device_id, preset } => {
            identifier(device_id)?;
            if !pydeco::LOCATIONS.contains(&preset.as_str()) {
                return Err(BAD_ENTRY);
            }
        }
        ChangeAction::ReservationAdd { mac, ip } => {
            device(mac)?;
            ipv4(ip, BAD_IP)?;
        }
        ChangeAction::ReservationEdit {
            mac,
            old_ip,
            new_ip,
        } => {
            device(mac)?;
            ipv4(old_ip, BAD_ENTRY)?;
            ipv4(new_ip, BAD_IP)?;
        }
        ChangeAction::StaticRouteAdd {
            name,
            network,
            mask,
            gateway,
        } => route(name, network, mask, gateway)?,
        ChangeAction::StaticRouteEdit {
            id,
            name,
            network,
            mask,
            gateway,
            ..
        } => {
            identifier(id)?;
            route(name, network, mask, gateway)?;
        }
        ChangeAction::StaticRouteRemove { id } => identifier(id)?,
        ChangeAction::AppQosModes { modes } => {
            let long = modes.iter().any(|mode| mode.priority.len() > LONGEST_ID);
            if modes.is_empty() || modes.len() > MOST_MODES || long {
                return Err(BAD_ENTRY);
            }
        }
    }
    Ok(request)
}

fn device(mac: &mut String) -> Result<(), &'static str> {
    trim(mac);
    Mac::parse(mac).map(drop).ok_or(BAD_DEVICE)
}

fn ipv4(text: &mut String, wrong: &'static str) -> Result<Ipv4Addr, &'static str> {
    trim(text);
    text.parse().map_err(|_| wrong)
}

fn route(
    name: &mut String,
    network: &mut String,
    mask: &mut String,
    gateway: &mut String,
) -> Result<(), &'static str> {
    typed(name, pydeco::LONGEST_ROUTE_NAME, BAD_ROUTE_NAME)?;
    ipv4(gateway, BAD_IP)?;
    let network = ipv4(network, BAD_IP)?.to_bits();
    let mask = ipv4(mask, BAD_MASK)?.to_bits();
    if mask.leading_ones() + mask.trailing_zeros() != 32 {
        return Err(BAD_MASK);
    }
    if network & !mask != 0 {
        return Err(BAD_NETWORK);
    }
    Ok(())
}

/// A name that somebody typed. Spaces around it do not count.
fn typed(name: &mut String, longest: usize, wrong: &'static str) -> Result<(), &'static str> {
    trim(name);
    let fine = !name.is_empty() && name.len() <= longest && !name.contains(char::is_control);
    fine.then_some(()).ok_or(wrong)
}

fn identifier(text: &str) -> Result<(), &'static str> {
    let fine = !text.is_empty() && text.len() <= LONGEST_ID && !text.contains(char::is_control);
    fine.then_some(()).ok_or(BAD_ENTRY)
}

fn trim(text: &mut String) {
    let trimmed = text.trim();
    if trimmed.len() != text.len() {
        *text = trimmed.to_owned();
    }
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
