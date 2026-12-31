//! The settings. They come from the environment only: arguments can be seen by
//! other users of the computer. No message repeats a value, because somebody may
//! have put a password in the wrong place.

use std::ffi::OsString;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;

use axum::http::uri::Authority;

const PREFIX: &str = "DECO_";
const PORT: u16 = 8470;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub listen: SocketAddr,
    /// For the lock, the trusted keys, the access password and the certificate.
    pub data: PathBuf,
    /// Names and addresses under which browsers open the server, without a port.
    pub hosts: Vec<String>,
    /// The only computers that may connect, when a reverse proxy is in front.
    pub proxy: Vec<IpAddr>,
    pub access_password_file: Option<PathBuf>,
    pub login_file: Option<PathBuf>,
    /// The owner's certificate and key.
    pub certificate: Option<(PathBuf, PathBuf)>,
}

impl Config {
    /// Reads the variables that start with `DECO_`. An unknown one is an error: a
    /// typing error must not silently switch a rule off. An empty one is not set.
    pub fn read(variables: impl IntoIterator<Item = (OsString, OsString)>) -> Result<Self, String> {
        let mut config = Self {
            listen: (Ipv4Addr::LOCALHOST, PORT).into(),
            data: PathBuf::new(),
            hosts: Vec::new(),
            proxy: Vec::new(),
            access_password_file: None,
            login_file: None,
            certificate: None,
        };
        let (mut certificate, mut key) = (None, None);
        let mut home = None;
        let mut data_home = None;
        for (name, value) in variables {
            let Some(name) = name.to_str() else { continue };
            if value.is_empty() {
                continue;
            }
            let path = || PathBuf::from(&value);
            let text = || {
                let text = value.to_str().map(str::trim);
                text.ok_or_else(|| format!("{name} is not readable text"))
            };
            match name {
                "HOME" => home = Some(path()),
                "XDG_DATA_HOME" => data_home = Some(path()),
                "DECO_LISTEN" => {
                    config.listen = text()?.parse().map_err(|_| {
                        format!(
                            "{name} must be an address and a port, for example 192.0.2.10:{PORT}"
                        )
                    })?;
                }
                "DECO_DATA" => config.data = path(),
                "DECO_HOSTS" => {
                    config.hosts = list(text()?, |entry| host_name(entry, false)).ok_or_else(
                        || format!("{name} must be names or addresses without a port, separated by commas"),
                    )?;
                }
                "DECO_PROXY" => {
                    config.proxy = list(text()?, |entry| {
                        entry.parse().ok().map(|ip: IpAddr| ip.to_canonical())
                    })
                    .ok_or_else(|| {
                        format!("{name} must be the IP addresses of the proxy, separated by commas")
                    })?;
                }
                "DECO_ACCESS_PASSWORD_FILE" => config.access_password_file = Some(path()),
                "DECO_LOGIN_FILE" => config.login_file = Some(path()),
                "DECO_TLS_CERT" => certificate = Some(path()),
                "DECO_TLS_KEY" => key = Some(path()),
                name if name.starts_with(PREFIX) => {
                    return Err(format!("{name} is not a setting of this program"));
                }
                _ => {}
            }
        }
        config.certificate = match (certificate, key) {
            (Some(certificate), Some(key)) => Some((certificate, key)),
            (None, None) => None,
            _ => return Err("DECO_TLS_CERT and DECO_TLS_KEY belong together".into()),
        };
        if config.data.as_os_str().is_empty() {
            let base = data_home.or_else(|| home.map(|home| home.join(".local/share")));
            let base = base.ok_or("DECO_DATA is needed: a folder for the data")?;
            config.data = base.join("deco-server");
        }
        Ok(config)
    }

    /// Only programs on this computer can connect.
    pub fn is_loopback(&self) -> bool {
        self.listen.ip().is_loopback()
    }

    /// Plain HTTP is for this computer only (WEB-22).
    pub fn uses_https(&self) -> bool {
        !self.is_loopback() || self.certificate.is_some()
    }
}

fn list<T>(text: &str, entry: impl Fn(&str) -> Option<T>) -> Option<Vec<T>> {
    text.split(',').map(|part| entry(part.trim())).collect()
}

/// The name in a `Host` header or a setting, in the form used to compare.
pub fn host_name(text: &str, port_allowed: bool) -> Option<String> {
    if let Ok(ip) = text.parse::<IpAddr>() {
        return Some(ip.to_canonical().to_string());
    }
    let authority: Authority = text.parse().ok()?;
    if text.contains('@') || (!port_allowed && authority.port().is_some()) || text.ends_with(':') {
        return None;
    }
    let host = authority.host();
    let bare = host.strip_prefix('[').and_then(|h| h.strip_suffix(']'));
    if let Some(ip) = bare {
        return Some(ip.parse::<IpAddr>().ok()?.to_canonical().to_string());
    }
    let host = host.strip_suffix('.').unwrap_or(host);
    (!host.is_empty()).then(|| host.to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(variables: &[(&str, &str)]) -> Result<Config, String> {
        let home = ("HOME", "/home/person");
        let all = variables.iter().chain([&home]);
        Config::read(all.map(|(name, value)| (name.into(), value.into())))
    }

    /// WEB-20.
    #[test]
    fn without_settings_only_this_computer_can_connect() {
        let config = read(&[]).expect("valid");
        assert_eq!(config.listen, "127.0.0.1:8470".parse().unwrap());
        assert!(config.is_loopback() && !config.uses_https());
        assert_eq!(
            config.data,
            PathBuf::from("/home/person/.local/share/deco-server")
        );
        let config = read(&[("XDG_DATA_HOME", "/data/home")]).expect("valid");
        assert_eq!(config.data, PathBuf::from("/data/home/deco-server"));
    }

    /// WEB-22.
    #[test]
    fn every_other_address_uses_https() {
        for listen in [
            "192.0.2.10:8470",
            "0.0.0.0:8470",
            "[::]:1",
            "[2001:db8::1]:1",
        ] {
            let config = read(&[("DECO_LISTEN", listen)]).expect("valid");
            assert!(config.uses_https(), "{listen}");
            let proxy = [("DECO_LISTEN", listen), ("DECO_PROXY", "192.0.2.1")];
            assert!(read(&proxy).expect("valid").uses_https(), "{listen}");
        }
        let own = [("DECO_TLS_CERT", "c.pem"), ("DECO_TLS_KEY", "k.pem")];
        assert!(read(&own).expect("valid").uses_https());
    }

    #[test]
    fn a_mistake_is_an_error_that_repeats_no_value() {
        for (name, value) in [
            ("DECO_ACCESS_PASSWORD", "secret-value"),
            ("DECO_HOST", "secret-value"),
            ("DECO_LISTEN", "secret-value"),
            ("DECO_LISTEN", "198.51.100.7"),
            ("DECO_HOSTS", "deco.lan:8470"),
            ("DECO_HOSTS", "https://secret-value"),
            ("DECO_HOSTS", "a,,b"),
            ("DECO_HOSTS", "secret@value"),
            ("DECO_PROXY", "secret-value"),
            ("DECO_TLS_CERT", "secret-value"),
        ] {
            let error = read(&[(name, value)]).expect_err(name);
            assert!(error.contains("DECO_"), "{error}");
            assert!(!error.contains(value), "{error}");
        }
        assert_eq!(read(&[("DECO_HOSTS", "")]), read(&[]), "empty is not set");
        let nowhere = Config::read([]).expect_err("no folder");
        assert!(nowhere.contains("DECO_DATA"));
    }

    #[test]
    fn host_names_are_compared_in_one_form() {
        let config = read(&[
            (
                "DECO_HOSTS",
                "Deco.LAN , 192.0.2.10,[2001:DB8::1], ::ffff:192.0.2.11",
            ),
            ("DECO_PROXY", "192.0.2.1, 2001:db8::2"),
        ]);
        let config = config.expect("valid");
        let hosts = ["deco.lan", "192.0.2.10", "2001:db8::1", "192.0.2.11"];
        assert_eq!(config.hosts, hosts);
        assert_eq!(config.proxy.len(), 2);
        for (header, name) in [
            ("deco.lan:8470", Some("deco.lan")),
            ("DECO.lan.", Some("deco.lan")),
            ("[2001:db8::1]:8470", Some("2001:db8::1")),
            ("192.0.2.10", Some("192.0.2.10")),
            ("deco.lan@evil.example", None),
            ("deco.lan:", None),
            ("a/b", None),
            ("", None),
        ] {
            assert_eq!(host_name(header, true).as_deref(), name, "{header}");
        }
    }
}
