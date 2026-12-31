//! Counts the pages that somebody can see, and tells the session when the last one
//! goes and the next one comes (WEB-12). A page counts while it receives
//! snapshots, and it receives them only while it is visible.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use deco_session::{Command, Handle, lock};
use tokio::sync::watch;
use tokio::time::{Instant, sleep_until};

pub struct Pages {
    session: Handle,
    open: watch::Sender<usize>,
    /// Also held while `open` changes and while the session is told, so that the
    /// messages reach it in the right order.
    state: Mutex<State>,
}

struct State {
    /// The session was told that nobody is there.
    away: bool,
    /// Since when nobody is there.
    empty_since: Instant,
}

/// A visible page, until it is dropped.
pub struct Page(Arc<Pages>);

impl Pages {
    /// `open` is the number of visible pages. At the start of the server it is 0,
    /// so a session without a page ends after the same short time.
    pub fn new(session: Handle, open: watch::Sender<usize>) -> Arc<Self> {
        let state = Mutex::new(State {
            away: false,
            empty_since: Instant::now(),
        });
        Arc::new(Self {
            session,
            open,
            state,
        })
    }

    /// When this returns, a session that was left is on its way back, before
    /// anything the page asks for.
    pub fn enter(self: &Arc<Self>) -> Page {
        let mut state = lock(&self.state);
        self.open.send_modify(|open| *open += 1);
        if std::mem::take(&mut state.away) {
            // The snapshot says what came of it.
            drop(self.session.post(Command::Resume));
        }
        Page(Arc::clone(self))
    }

    /// Ends the session some time after the last page has gone. Never returns.
    pub async fn watch(self: Arc<Self>, away_after: Duration) {
        let mut open = self.open.subscribe();
        loop {
            // The sender is in `self`, so these calls do not fail.
            let _ = open.wait_for(|open| *open == 0).await;
            let leave_at = lock(&self.state).empty_since + away_after;
            tokio::select! {
                _ = open.wait_for(|open| *open > 0) => continue,
                () = sleep_until(leave_at) => {}
            }
            {
                let mut state = lock(&self.state);
                // A page may have come and gone in the meantime.
                if *self.open.borrow() > 0 || state.empty_since + away_after > Instant::now() {
                    continue;
                }
                state.away = true;
                drop(self.session.post(Command::Leave));
            }
            let _ = open.wait_for(|open| *open > 0).await;
        }
    }
}

impl Drop for Page {
    fn drop(&mut self) {
        let mut state = lock(&self.0.state);
        self.0.open.send_modify(|open| *open -= 1);
        state.empty_since = Instant::now();
    }
}
