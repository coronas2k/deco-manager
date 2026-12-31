//! HTTPS: the owner's certificate, or one that the server makes for itself and
//! keeps, so that a browser has to be told only once to trust it.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use ::ring::digest::{SHA256, digest};
use deco_session::record::write_private;
use rcgen::{CertificateParams, DistinguishedName, DnType, ExtendedKeyUsagePurpose, KeyPair};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use tokio_rustls::TlsAcceptor;
use tokio_rustls::rustls::ServerConfig;
use tokio_rustls::rustls::crypto::{CryptoProvider, ring};
use tokio_rustls::rustls::pki_types::pem::PemObject;
use tokio_rustls::rustls::pki_types::{CertificateDer, PrivateKeyDer};
use tokio_rustls::rustls::version::TLS13;

use crate::Config;

const FILE: &str = "certificate.json";
const DAY: i64 = 24 * 60 * 60;
/// Apple devices take no certificate that is valid for more than 825 days.
const LIFE_DAYS: i64 = 800;
/// Looked at when the server starts.
const RENEWED_BEFORE_DAYS: i64 = 90;

/// The certificate that the server made, with its key.
#[derive(Serialize, Deserialize)]
struct OwnCertificate {
    names: Vec<String>,
    /// Unix seconds.
    ends: i64,
    certificate: String,
    key: String,
}

pub struct Https {
    pub acceptor: TlsAcceptor,
    /// What a browser shows for the certificate: SHA-256, in hexadecimal.
    pub fingerprint: String,
    /// Browsers warn, because nobody else vouches for it.
    pub self_made: bool,
}

pub fn https(config: &Config) -> Result<Https, String> {
    let read = |path: &Path, name: &str| {
        fs::read(path).map_err(|_| format!("the file in {name} cannot be read"))
    };
    let (certificate, key, bad) = match &config.certificate {
        Some((certificate, key)) => (
            read(certificate, "DECO_TLS_CERT")?,
            read(key, "DECO_TLS_KEY")?,
            "DECO_TLS_CERT and DECO_TLS_KEY must be PEM files that belong together",
        ),
        None => {
            let own = own_certificate(&config.data, names(config), now())?;
            let bad = "the certificate in the data folder is damaged. Delete certificate.json";
            (own.certificate.into_bytes(), own.key.into_bytes(), bad)
        }
    };
    let chain: Vec<_> = CertificateDer::pem_slice_iter(&certificate)
        .collect::<Result<_, _>>()
        .map_err(|_| bad)?;
    let first = chain.first().ok_or(bad)?;
    let hash = digest(&SHA256, first);
    let hash: Vec<_> = hash.as_ref().iter().map(|b| format!("{b:02X}")).collect();
    let key = PrivateKeyDer::from_pem_slice(&key).map_err(|_| bad)?;
    let mut settings = ServerConfig::builder_with_provider(Arc::new(provider()))
        .with_protocol_versions(&[&TLS13])
        .map_err(|_| "HTTPS is not available")?
        .with_no_client_auth()
        .with_single_cert(chain, key)
        .map_err(|_| bad)?;
    settings.alpn_protocols = vec![b"http/1.1".to_vec()];
    Ok(Https {
        acceptor: TlsAcceptor::from(Arc::new(settings)),
        fingerprint: hash.join(":"),
        self_made: config.certificate.is_none(),
    })
}

/// `ring` as for SSH: the other choice needs a C compiler and CMake on every system.
/// It is marked as deprecated only because it has no post-quantum key exchange.
#[allow(deprecated)]
fn provider() -> CryptoProvider {
    ring::default_provider()
}

/// Everything a browser can have in its address bar.
fn names(config: &Config) -> Vec<String> {
    let mut names = config.hosts.clone();
    let own = config.listen.ip().to_canonical();
    if !own.is_unspecified() {
        names.push(own.to_string());
    }
    names.extend(["localhost", "127.0.0.1", "::1"].map(String::from));
    names.sort();
    names.dedup();
    names
}

fn own_certificate(data: &Path, names: Vec<String>, now: i64) -> Result<OwnCertificate, String> {
    let kept = match fs::read(data.join(FILE)) {
        Ok(text) => serde_json::from_slice::<OwnCertificate>(&text).ok(),
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        Err(_) => return Err("the certificate in the data folder cannot be read".into()),
    };
    if let Some(kept) = kept
        && kept.names == names
        && now < kept.ends - RENEWED_BEFORE_DAYS * DAY
    {
        return Ok(kept);
    }
    let new = make(names, now).ok_or("the certificate for HTTPS could not be made")?;
    let text = serde_json::to_vec_pretty(&new).map_err(|_| "the certificate is not text")?;
    write_private(data, FILE, &text)
        .map_err(|_| "the certificate could not be stored in the data folder")?;
    Ok(new)
}

fn make(names: Vec<String>, now: i64) -> Option<OwnCertificate> {
    let ends = now + LIFE_DAYS * DAY;
    let mut asked = CertificateParams::new(names.clone()).ok()?;
    let mut name = DistinguishedName::new();
    name.push(DnType::CommonName, "Deco server at home");
    asked.distinguished_name = name;
    asked.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
    // The clocks at home may differ.
    asked.not_before = OffsetDateTime::from_unix_timestamp(now - DAY).ok()?;
    asked.not_after = OffsetDateTime::from_unix_timestamp(ends).ok()?;
    let key = KeyPair::generate().ok()?;
    let certificate = asked.self_signed(&key).ok()?;
    Some(OwnCertificate {
        names,
        ends,
        certificate: certificate.pem(),
        key: key.serialize_pem(),
    })
}

fn now() -> i64 {
    let since_1970 = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    let since_1970: Duration = since_1970.unwrap_or_default();
    i64::try_from(since_1970.as_secs()).unwrap_or(i64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_certificate_is_kept_until_it_has_to_change() {
        let data = std::env::temp_dir().join(format!("deco-tls-{}", std::process::id()));
        let names = |more: &str| vec!["localhost".to_owned(), more.to_owned()];
        let now = now();
        let get = |more, now| own_certificate(&data, names(more), now).expect("a certificate");
        let first = get("deco.lan", now);
        assert_eq!(get("deco.lan", now + DAY).key, first.key);
        let other = get("192.0.2.10", now);
        assert_ne!(other.key, first.key, "another name");
        let later = get("192.0.2.10", now + (LIFE_DAYS - 89) * DAY);
        assert_ne!(later.key, other.key, "soon over");
        assert_eq!(later.ends, now + (2 * LIFE_DAYS - 89) * DAY);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(data.join(FILE)).expect("file").permissions();
            assert_eq!(mode.mode() & 0o777, 0o600);
        }
        fs::remove_dir_all(data).expect("removed");
    }

    #[test]
    fn the_certificate_has_the_names_of_the_settings() {
        let read = |listen: &str| {
            let hosts = "deco.lan,192.0.2.20";
            let config = Config::read(
                [
                    ("DECO_LISTEN", listen),
                    ("DECO_HOSTS", hosts),
                    ("DECO_DATA", "x"),
                ]
                .map(|(name, value)| (name.into(), value.into())),
            );
            names(&config.expect("valid"))
        };
        let always = ["127.0.0.1", "192.0.2.20", "::1", "deco.lan", "localhost"];
        assert_eq!(read("0.0.0.0:8470"), always);
        assert!(read("192.0.2.10:8470").contains(&"192.0.2.10".to_owned()));
    }
}
