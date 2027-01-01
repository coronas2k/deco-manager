//! The file that holds the login lock, the login marker and the trusted keys.
//! It holds no secret.

use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

use deco_core::session::{Record, RecordStore, StorageError};

const FILE: &str = "session.json";

/// Without a folder every call fails, and then no password is ever sent.
pub struct RecordFile {
    folder: Option<PathBuf>,
}

impl RecordFile {
    pub fn new(folder: Option<PathBuf>) -> Self {
        Self { folder }
    }

    fn folder(&self) -> Result<&PathBuf, StorageError> {
        self.folder.as_ref().ok_or(StorageError)
    }
}

/// Writes a new file that only this user can read, waits until it is on the disk,
/// and only then puts it in the place of the old one. A crash leaves the old or
/// the new file.
pub fn write_private(folder: &Path, name: &str, text: &[u8]) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    let new = folder.join(format!("{name}.new"));
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(&new)?;
    file.write_all(text)?;
    file.sync_all()?;
    fs::rename(&new, folder.join(name))?;
    // Windows cannot open a folder as a file, and does not need this step.
    #[cfg(unix)]
    fs::File::open(folder)?.sync_all()?;
    Ok(())
}

impl RecordStore for RecordFile {
    fn load(&self) -> Result<Option<Record>, StorageError> {
        match fs::read(self.folder()?.join(FILE)) {
            Ok(text) => serde_json::from_slice(&text)
                .map(Some)
                .map_err(|_| StorageError),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(_) => Err(StorageError),
        }
    }

    fn save(&self, record: &Record) -> Result<(), StorageError> {
        let text = serde_json::to_vec_pretty(record).map_err(|_| StorageError)?;
        write_private(self.folder()?, FILE, &text).map_err(|_| StorageError)
    }
}

/// A folder of its own for one test, removed at the end.
#[cfg(test)]
pub struct TestFolder(pub PathBuf);

#[cfg(test)]
impl TestFolder {
    pub fn new(test: &str) -> Self {
        let folder = std::env::temp_dir().join(format!("deco-{test}-{}", std::process::id()));
        fs::create_dir_all(&folder).expect("folder");
        Self(folder)
    }
}

#[cfg(test)]
impl Drop for TestFolder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[cfg(test)]
mod tests {
    use deco_core::session::{Lock, LockReason};

    use super::*;

    fn record() -> Record {
        Record {
            lock: Some(Lock {
                reason: LockReason::Rejected,
                since_ms: 7,
            }),
            login_started_ms: Some(5),
            trusted_keys: [("192.0.2.1".to_owned(), "SHA256:abc".to_owned())].into(),
            change: None,
        }
    }

    #[test]
    fn a_record_survives_and_is_replaced() {
        let folder = TestFolder::new("replaced");
        let store = || RecordFile::new(Some(folder.0.join("data")));
        assert_eq!(store().load(), Ok(None));
        store().save(&record()).expect("saved");
        assert_eq!(store().load(), Ok(Some(record())));
        store().save(&Record::default()).expect("saved");
        assert_eq!(store().load(), Ok(Some(Record::default())));
    }

    #[cfg(unix)]
    #[test]
    fn only_the_user_can_read_the_file() {
        use std::os::unix::fs::PermissionsExt;
        let folder = TestFolder::new("private");
        let store = RecordFile::new(Some(folder.0.clone()));
        store.save(&record()).expect("saved");
        let file = fs::metadata(folder.0.join(FILE)).expect("file");
        assert_eq!(file.permissions().mode() & 0o777, 0o600);
    }

    /// A lock that cannot be read must not look like "no lock".
    #[test]
    fn a_damaged_or_missing_place_is_an_error() {
        let folder = TestFolder::new("damaged");
        let store = RecordFile::new(Some(folder.0.clone()));
        for text in [
            "",
            "{",
            r#"{"lock":{"reason":"from the future","since_ms":1}}"#,
        ] {
            fs::write(folder.0.join(FILE), text).expect("written");
            assert_eq!(store.load(), Err(StorageError), "{text}");
        }
        let nowhere = RecordFile::new(None);
        assert_eq!(nowhere.load(), Err(StorageError));
        assert_eq!(nowhere.save(&record()), Err(StorageError));
    }
}
