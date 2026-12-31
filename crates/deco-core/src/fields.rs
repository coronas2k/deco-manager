//! Reading single values out of a reply. Models and firmware versions leave keys
//! out, rename them and change their types, so every helper accepts that.

use serde_json::Value;

pub(crate) fn str_any(v: &Value, keys: &[&str]) -> String {
    for k in keys {
        if let Some(s) = v.get(*k).and_then(|x| x.as_str())
            && !s.is_empty()
        {
            return s.to_string();
        }
    }
    String::new()
}

/// The same key is a number on one firmware and text on another
/// (`docs/specifications/protocol/05-read-catalogue.md`, RD-080).
fn number(v: &Value) -> Option<f64> {
    v.as_f64()
        .or_else(|| v.as_str().and_then(|s| s.trim().parse().ok()))
        .filter(|n: &f64| n.is_finite())
}

pub(crate) fn integer(v: &Value) -> Option<i64> {
    v.as_i64()
        .or_else(|| v.as_str().and_then(|s| s.trim().parse().ok()))
}

pub(crate) fn int_any(v: &Value, keys: &[&str]) -> i64 {
    keys.iter()
        .find_map(|k| v.get(*k).and_then(integer))
        .unwrap_or(0)
}

pub(crate) fn bool_any(v: &Value, keys: &[&str]) -> Option<bool> {
    for k in keys {
        if let Some(b) = v.get(*k).and_then(|x| x.as_bool()) {
            return Some(b);
        }
        if let Some(n) = v.get(*k).and_then(|x| x.as_i64()) {
            return Some(n != 0);
        }
        if let Some(s) = v.get(*k).and_then(|x| x.as_str()) {
            match s.trim().to_ascii_lowercase().as_str() {
                "true" | "on" | "1" => return Some(true),
                "false" | "off" | "0" => return Some(false),
                _ => {}
            }
        }
    }
    None
}

pub(crate) fn flag_or_nested_enable(v: &Value, key: &str) -> Option<bool> {
    let field = v.get(key)?;
    if let Some(b) = field.as_bool() {
        return Some(b);
    }
    if let Some(n) = field.as_i64() {
        return Some(n != 0);
    }
    bool_any(field, &["enable", "enabled", "state"])
}

pub(crate) fn int_or_str(v: &Value, key: &str) -> String {
    match v.get(key) {
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

pub(crate) fn port_field(v: &Value, keys: &[&str]) -> String {
    for k in keys {
        let s = int_or_str(v, k);
        if !s.is_empty() {
            return s;
        }
    }
    String::new()
}

pub(crate) fn lease_time_label(v: &Value) -> String {
    for k in ["lease_time", "remain_time", "time"] {
        match v.get(k) {
            Some(Value::String(s)) if !s.trim().is_empty() => return s.trim().to_string(),
            Some(Value::Number(n)) => {
                if let Some(secs) = n.as_i64() {
                    if secs <= 0 {
                        continue;
                    }
                    let h = secs / 3600;
                    let m = (secs % 3600) / 60;
                    return if h > 0 && m > 0 {
                        format!("{h}h {m}m")
                    } else if h > 0 {
                        format!("{h}h")
                    } else if m > 0 {
                        format!("{m}m")
                    } else {
                        format!("{secs}s")
                    };
                }
            }
            _ => {}
        }
    }
    String::new()
}

pub(crate) fn format_minute_range(v: &Value) -> Option<String> {
    let start = v.get("time_begin").and_then(integer)?;
    let end = v.get("time_end").and_then(integer)?;
    if !(0..=1440).contains(&start) || !(0..=1440).contains(&end) {
        return None;
    }
    Some(format!(
        "{:02}:{:02}–{:02}:{:02}",
        start / 60,
        start % 60,
        end / 60,
        end % 60
    ))
}

pub(crate) fn format_utc_offset(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Ok(mins) = trimmed.parse::<i64>()
        && (-720..=840).contains(&mins)
    {
        let sign = if mins >= 0 { '+' } else { '-' };
        let abs = mins.unsigned_abs();
        return format!("UTC{sign}{:02}:{:02}", abs / 60, abs % 60);
    }
    trimmed.to_string()
}

pub(crate) fn normalize_mac(mac: &str) -> String {
    mac.chars()
        .filter(|c| c.is_ascii_hexdigit())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

pub(crate) fn signal_line(d: &Value) -> String {
    let Some(sig) = d.get("signal_level").filter(|n| n.is_object()) else {
        return String::new();
    };
    [
        ("band2_4", "2.4 GHz"),
        ("band5", "5 GHz"),
        ("band5_1", "5 GHz"),
        ("band6", "6 GHz"),
    ]
    .into_iter()
    .filter_map(|(key, label)| {
        let value = sig.get(key)?;
        let n = value
            .as_i64()
            .or_else(|| value.as_f64().map(|n| n as i64))
            .or_else(|| value.as_str().and_then(|s| s.parse().ok()))?;
        Some(format!("{label} {n}"))
    })
    .collect::<Vec<_>>()
    .join(" · ")
}

pub(crate) fn flag(v: &Value, key: &str) -> Option<bool> {
    match v.get(key)? {
        Value::Bool(on) => Some(*on),
        Value::Number(n) => Some(n.as_i64().unwrap_or(0) != 0),
        Value::String(s) => match s.trim().to_ascii_lowercase().as_str() {
            "" => None,
            "1" | "on" | "true" | "enable" | "enabled" | "yes" => Some(true),
            "0" | "off" | "false" | "disable" | "disabled" | "no" => Some(false),
            _ => None,
        },
        _ => None,
    }
}

pub(crate) fn channel_text(v: &Value) -> Option<String> {
    match v.get("channel")? {
        Value::String(s) => {
            let s = s.trim();
            if s.is_empty() {
                None
            } else {
                Some(s.to_string())
            }
        }
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

pub(crate) fn object_field<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    v.get(key).filter(|n| n.is_object())
}

pub(crate) fn inet_status_of(v: &Value) -> Option<String> {
    ["inet_status", "internet_status", "wan_status"]
        .into_iter()
        .find_map(|key| status_text(v, key))
}

pub(crate) fn status_text(v: &Value, key: &str) -> Option<String> {
    match v.get(key)? {
        Value::String(s) => {
            let s = s.trim();
            if s.is_empty() {
                None
            } else {
                Some(s.to_string())
            }
        }
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(true) => Some("online".into()),
        Value::Bool(false) => Some("offline".into()),
        _ => None,
    }
}

/// Deco dial types as the app shows them. `dynamic_ip` is DHCP.
pub(crate) fn dial_label(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" => String::new(),
        "dynamic_ip" | "dynamic" | "dhcp" => "Dynamic IP".into(),
        "static_ip" | "static" => "Static IP".into(),
        "pppoe" => "PPPoE".into(),
        "l2tp" => "L2TP".into(),
        "pptp" => "PPTP".into(),
        other => other.to_string(),
    }
}

/// Plain string, or base64 when the value is long enough to be an encoded
/// name or SSID. Short tokens such as "dhcp" are valid base64 and must stay
/// as written.
pub(crate) fn text_field(v: &Value, key: &str) -> Option<String> {
    let raw = v.get(key)?.as_str()?.trim();
    if raw.is_empty() {
        return None;
    }
    (raw.len() >= 8)
        .then(|| decode(raw))
        .flatten()
        .or_else(|| Some(raw.to_string()))
}

/// A field that is always encoded, such as a client name. Only text that
/// cannot be Base64 stays as written, so a short name is decoded too.
pub(crate) fn encoded_field(v: &Value, key: &str) -> Option<String> {
    let raw = v.get(key)?.as_str()?.trim();
    decode(raw).or_else(|| (!raw.is_empty()).then(|| raw.to_string()))
}

pub(crate) fn num_field(v: &Value, keys: &[&str]) -> Option<f64> {
    keys.iter().find_map(|k| v.get(*k).and_then(number))
}

pub(crate) fn str_field(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string()
}

/// Strict Base64: standard alphabet, full padding, valid UTF-8, no control
/// characters. `None` means that the text was not encoded.
fn decode(raw: &str) -> Option<String> {
    use base64::Engine;
    let bytes = base64::engine::general_purpose::STANDARD.decode(raw).ok()?;
    let text = String::from_utf8(bytes).ok()?;
    let printable = |c: char| !c.is_control() || matches!(c, '\t' | '\n' | '\r');
    let text = text.chars().all(printable).then(|| text.trim())?;
    (!text.is_empty()).then(|| text.to_string())
}

/// The name of a unit. `custom` as the location points to the user's own name;
/// the other locations are preset keys such as `living_room`.
pub(crate) fn unit_name(v: &Value) -> String {
    let own = || text_field(v, "custom_nickname");
    let Some(location) = text_field(v, "nickname").filter(|l| l != "custom" || own().is_none())
    else {
        return own().unwrap_or_default();
    };
    let preset = location.starts_with(|c: char| c.is_ascii_lowercase())
        && location
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    if !preset {
        return location;
    }
    let words = location.split('_').filter(|word| !word.is_empty());
    words
        .map(|word| word[..1].to_ascii_uppercase() + &word[1..])
        .collect::<Vec<_>>()
        .join(" ")
}
