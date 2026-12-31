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

pub(crate) fn int_any(v: &Value, keys: &[&str]) -> i64 {
    for k in keys {
        if let Some(n) = v.get(*k).and_then(|x| x.as_i64()) {
            return n;
        }
    }
    0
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
    let start = v.get("time_begin").and_then(Value::as_i64)?;
    let end = v.get("time_end").and_then(Value::as_i64)?;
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
    let looks_encoded = raw.len() >= 8
        && raw
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '/' | '='));
    if looks_encoded
        && let Some(s) =
            b64_field(v, key).filter(|s| !s.is_empty() && s.chars().all(|c| !c.is_control()))
    {
        return Some(s);
    }
    Some(raw.to_string())
}

pub(crate) fn num_field(v: &Value, keys: &[&str]) -> Option<f64> {
    keys.iter().find_map(|k| {
        v.get(*k).and_then(|x| {
            x.as_f64()
                .or_else(|| x.as_str().and_then(|s| s.parse().ok()))
        })
    })
}

pub(crate) fn str_field(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string()
}

/// The router sends names and SSIDs in Base64.
pub(crate) fn b64_field(v: &Value, key: &str) -> Option<String> {
    let s = v.get(key).and_then(|x| x.as_str())?;
    if s.is_empty() {
        return None;
    }
    use base64::Engine;
    let cleaned: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(cleaned.as_bytes())
        .ok()
        .or_else(|| {
            base64::engine::general_purpose::STANDARD
                .decode(format!("{cleaned}==").as_bytes())
                .ok()
        })?;
    Some(String::from_utf8_lossy(&bytes).trim().to_string())
}
