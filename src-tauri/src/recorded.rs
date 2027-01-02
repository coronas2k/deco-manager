//! A router made of recorded replies. The session runs
//! as with a real one, but nothing touches the network, the disk or the login
//! store of the system.

use std::sync::{LazyLock, Mutex};
use std::time::{Duration, SystemTime};

use deco_core::session::{Record, RecordStore, StorageError};
use pydeco::{
    CallRecord, Connector, DiscoverError, Fingerprint, FoundDeco, Link, LinkLost, Timing,
};
use pydeco::{
    Login, PortCheckError, RawReply, Read, ReadError, SearchError, SignInError, SignedIn,
};
use pydeco::{Stop, Unit};
use serde_json::{Map, Value};

use deco_session::{SavedLogin, lock};

static REPLIES: LazyLock<Map<String, Value>> = LazyLock::new(|| {
    let text = include_str!("../../fixtures/replies.json");
    serde_json::from_str(text).expect("valid recording")
});

/// Long enough to see the values arrive one after the other.
const ANSWER_TIME: Duration = Duration::from_millis(30);

/// Not an account: the recording accepts everything.
pub fn login() -> SavedLogin {
    let host = REPLIES["meta"]["host"].as_str().unwrap_or("192.0.2.1");
    SavedLogin {
        host: host.into(),
        email: "recorded@example.com".into(),
        password: "recorded".into(),
    }
}

#[derive(Default)]
pub struct Recorded;

impl Connector for Recorded {
    type Link = RecordedLink;

    async fn search(&self) -> Result<Vec<FoundDeco>, SearchError> {
        let address = login().host.parse().map_err(|_| SearchError::NoNetwork)?;
        let model = None;
        Ok(vec![FoundDeco { address, model }])
    }

    async fn discover(&self, _: &str) -> Result<Unit, DiscoverError> {
        Err(DiscoverError::NoAnswer)
    }

    async fn check_port(&self, _: &str) -> Result<(), PortCheckError> {
        Ok(())
    }

    async fn sign_in<F, Fut>(
        &self,
        _: Login,
        before_password: F,
    ) -> Result<SignedIn<RecordedLink>, SignInError>
    where
        F: FnOnce(Fingerprint) -> Fut + Send,
        Fut: Future<Output = Result<(), Stop>> + Send,
    {
        let host_key = Fingerprint::new("SHA256:recorded");
        tokio::time::sleep(ANSWER_TIME).await;
        before_password(host_key.clone())
            .await
            .map_err(|Stop| SignInError::Stopped)?;
        let link = RecordedLink { record: None };
        Ok(SignedIn { link, host_key })
    }
}

pub struct RecordedLink {
    record: Option<CallRecord>,
}

impl Link for RecordedLink {
    async fn read(&mut self, read: Read) -> Result<Value, ReadError> {
        tokio::time::sleep(ANSWER_TIME).await;
        let reply = REPLIES.get(read.name());
        let result = reply.cloned().ok_or(ReadError::NotPresent);
        self.record = Some(CallRecord {
            read,
            started: SystemTime::now(),
            took: ANSWER_TIME,
            timing: Timing::default(),
            outcome: result
                .as_ref()
                .map(|reply| reply.to_string().len())
                .map_err(ReadError::clone),
        });
        result
    }

    async fn read_for_change(&mut self, _: pydeco::ChangeRead) -> Result<RawReply, ReadError> {
        Err(ReadError::NotPresent)
    }

    async fn change(&mut self, _: &pydeco::Change) -> Result<(), ReadError> {
        Err(ReadError::NotPresent)
    }

    fn take_record(&mut self) -> Option<CallRecord> {
        self.record.take()
    }

    fn lost(&self) -> Option<LinkLost> {
        None
    }

    async fn close(self) {}
}

/// Forgets everything at the end of the run.
#[derive(Default)]
pub struct MemoryRecord(Mutex<Record>);

impl RecordStore for MemoryRecord {
    fn load(&self) -> Result<Option<Record>, StorageError> {
        Ok(Some(lock(&self.0).clone()))
    }

    fn save(&self, record: &Record) -> Result<(), StorageError> {
        *lock(&self.0) = record.clone();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use deco_core::UiSnapshot;

    use deco_session::{Command, Shell, session};

    use super::*;

    #[derive(Clone, Default)]
    struct Screen(Arc<Mutex<Option<UiSnapshot>>>);

    impl Shell for Screen {
        fn show(&self, snapshot: UiSnapshot) {
            *lock(&self.0) = Some(snapshot);
        }

        fn visible(&self) -> bool {
            true
        }

        fn save_login(&self, _: SavedLogin, _: u64) -> impl Future<Output = bool> + Send + 'static {
            std::future::ready(true)
        }
    }

    #[tokio::test(start_paused = true)]
    async fn recording_fills_the_overview() {
        let screen = Screen::default();
        let router = Arc::new(Recorded);
        let (handle, task) = session(router, MemoryRecord::default(), screen.clone());
        tokio::spawn(task.run());
        handle.send(Command::Start(login())).await.expect("start");
        tokio::time::sleep(Duration::from_secs(5)).await;
        let snapshot = lock(&screen.0).clone().expect("a snapshot");
        assert_eq!(snapshot.status, "connected");
        assert_eq!(snapshot.internet, "online");
        assert_eq!(snapshot.units.len(), 3);
        assert!(snapshot.clients_reported);
        assert!(snapshot.units.iter().any(|unit| unit.cpu.is_some()));
    }
}
