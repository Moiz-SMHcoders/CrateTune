//! Keeping likes and the rest of the library in step with YouTube Music, exactly as
//! ArchiveTune does (`SyncUtils`, `HomeViewModel`, `AutoPlaylistScreen`).
//!
//! * **When.** A full sync when the app starts signed in and after a sign-in; an
//!   *authoritative* full sync after an account switch; the liked songs whenever
//!   the Liked tab opens; and "Sync now" (full, or the Liked tab's liked songs). No
//!   timers, no syncs on focus. Settings → Account → "Sync with YouTube Music
//!   automatically" turns off all but "Sync now" ([`SyncSchedule::plan`]).
//! * **One at a time.** [`SyncSchedule`] runs one sync; a request made meanwhile
//!   waits and runs after it, unless the finished sync already covered it.
//! * **What a sync changes** (`account.rs`, `sync_library`): likes YouTube lists
//!   are added, and local likes it doesn't list are removed *only* by an
//!   authoritative sync (an account switch). Library songs, saved albums,
//!   subscribed artists and playlists follow YouTube's lists, except when a list
//!   comes back empty (then only an authoritative sync removes anything). Local
//!   files are never touched.
//! * **Offline ratings.** A like / dislike YouTube didn't take waits in the
//!   library's queue (`Library::queue_rating`); it is retried every
//!   [`RETRY_EVERY`] and before each sync, and syncs don't undo it meanwhile (as
//!   ArchiveTune's pending likes).
//!
//! **Not verified against a real account**: the requests are music-core's cookie
//! layer, tested against fixtures and loopback fakes only.

use std::time::{Duration, Instant};

use gpui::{Context, Window};

use crate::app::MusicApp;
use crate::util::off_thread;

/// How often the watcher looks for queued ratings to send.
const TICK: Duration = Duration::from_secs(60);
/// Queued ratings are retried this often.
pub const RETRY_EVERY: Duration = Duration::from_secs(5 * 60);
/// Queued ratings sent per retry.
const RETRY_BATCH: usize = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SyncKind {
    /// Liked songs only.
    Liked,
    /// Liked songs, library songs, albums, subscriptions, playlists.
    Full,
}

/// Why a sync is asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trigger {
    /// The app started signed in.
    Startup,
    /// The Liked tab opened.
    LikedPage,
    SignIn,
    AccountSwitch,
    /// "Sync now" (Settings, `@library=sync`).
    Manual,
    /// The Liked tab's sync button.
    ManualLiked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyncRequest {
    pub kind: SyncKind,
    /// Another account's library replaces this one: local likes, library songs,
    /// albums, artists and playlists YouTube doesn't list go, even when a list
    /// comes back empty (ArchiveTune's `authoritative`).
    pub authoritative: bool,
    /// Toast the result.
    pub announce: bool,
}

impl SyncRequest {
    fn merge(self, other: Self) -> Self {
        Self {
            kind: self.kind.max(other.kind),
            authoritative: self.authoritative || other.authoritative,
            announce: self.announce || other.announce,
        }
    }

    /// Whether running `self` makes `other` unnecessary.
    fn covers(self, other: Self) -> bool {
        self.kind >= other.kind && (self.authoritative || !other.authoritative)
    }
}

/// What [`SyncSchedule::finish`] says to do next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Finished {
    /// Start this one now (it is marked running).
    pub next: Option<SyncRequest>,
    /// Toast the finished sync's result (it or a request it covered asked for it).
    pub announce: bool,
}

/// The sync guard: pure state, no I/O (tested below).
#[derive(Debug, Default)]
pub struct SyncSchedule {
    running: Option<SyncRequest>,
    queued: Option<SyncRequest>,
}

impl SyncSchedule {
    pub fn running(&self) -> Option<SyncRequest> {
        self.running
    }

    /// What `trigger` should run, if anything; `auto` is the "sync automatically"
    /// setting (ArchiveTune's `YtmSyncKey`).
    pub fn plan(trigger: Trigger, auto: bool) -> Option<SyncRequest> {
        let (kind, authoritative, announce) = match trigger {
            Trigger::Manual => return Some(Self::request(SyncKind::Full, false, true)),
            Trigger::ManualLiked => return Some(Self::request(SyncKind::Liked, false, true)),
            Trigger::Startup => (SyncKind::Full, false, false),
            Trigger::SignIn => (SyncKind::Full, false, true),
            Trigger::AccountSwitch => (SyncKind::Full, true, true),
            Trigger::LikedPage => (SyncKind::Liked, false, false),
        };
        auto.then(|| Self::request(kind, authoritative, announce))
    }

    fn request(kind: SyncKind, authoritative: bool, announce: bool) -> SyncRequest {
        SyncRequest {
            kind,
            authoritative,
            announce,
        }
    }

    /// Marks `req` running and returns `true`, or (one is running) keeps it for
    /// later and returns `false`.
    pub fn begin(&mut self, req: SyncRequest) -> bool {
        if self.running.is_some() {
            self.queued = Some(self.queued.map_or(req, |q| q.merge(req)));
            return false;
        }
        self.running = Some(req);
        true
    }

    /// The running sync ended. A waiting request it covered is dropped (its toast
    /// moves to this result); another one is started.
    pub fn finish(&mut self) -> Finished {
        let Some(done) = self.running.take() else {
            return Finished {
                next: None,
                announce: false,
            };
        };
        let mut announce = done.announce;
        let next = match self.queued.take() {
            Some(q) if done.covers(q) => {
                announce |= q.announce;
                None
            }
            Some(q) => {
                self.running = Some(q);
                Some(q)
            }
            None => None,
        };
        Finished { next, announce }
    }

    /// Signed out: nothing waits; a sync still running finishes on its own.
    pub fn forget_queued(&mut self) {
        self.queued = None;
    }
}

/// Sync state kept with the account (`Account::yt`).
#[derive(Debug, Default)]
pub struct YtSync {
    pub schedule: SyncSchedule,
    last_retry: Option<Instant>,
    retrying: bool,
}

impl YtSync {
    /// Account switch / sign-out.
    pub fn forget_account(&mut self) {
        self.schedule.forget_queued();
    }
}

impl MusicApp {
    fn auto_sync_on(&self) -> bool {
        self.store.prefs.auto_sync
    }

    /// Starts the watcher that retries queued ratings.
    pub(crate) fn start_youtube_sync_watch(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let executor = cx.background_executor().clone();
        cx.spawn(async move |this, cx| {
            loop {
                executor.timer(TICK).await;
                let alive = this.update(cx, |this, cx| this.retry_queued_ratings(false, cx));
                if alive.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    /// Asks for a sync (see [`SyncSchedule::plan`]); it runs now, after the one
    /// running, or not at all (automatic syncs off, signed out).
    pub(crate) fn request_sync(&mut self, trigger: Trigger, cx: &mut Context<Self>) {
        let account = &self.store.account;
        if !account.is_signed_in() || self.store.library.is_none() {
            return;
        }
        let Some(req) = SyncSchedule::plan(trigger, self.auto_sync_on()) else {
            return;
        };
        if self.store.account.yt.schedule.begin(req) {
            self.run_sync(req, cx);
        }
    }

    /// The running sync finished: start what waited, if anything. Returns whether
    /// the result should be toasted.
    pub(crate) fn sync_finished(&mut self, cx: &mut Context<Self>) -> bool {
        let finished = self.store.account.yt.schedule.finish();
        if let Some(next) = finished.next {
            self.run_sync(next, cx);
        }
        finished.announce
    }

    /// Sends queued ratings to YouTube (every [`RETRY_EVERY`], or now with `force`).
    pub(crate) fn retry_queued_ratings(&mut self, force: bool, cx: &mut Context<Self>) {
        let yt = &self.store.account.yt;
        let due = force || yt.last_retry.is_none_or(|t| t.elapsed() >= RETRY_EVERY);
        // An expired sign-in pauses the queue until it works again
        // (`session_keeper.rs` sends it then).
        if !due || yt.retrying || yt.schedule.running().is_some() || self.store.account.expired {
            return;
        }
        let Some(library) = self.store.library.clone() else {
            return;
        };
        let client = self.account_client();
        if !client.is_signed_in() {
            return;
        }
        let yt = &mut self.store.account.yt;
        yt.last_retry = Some(Instant::now());
        yt.retrying = true;
        cx.spawn(async move |this, cx| {
            let result = off_thread(move || {
                if library.pending_ratings()?.is_empty() {
                    return Ok(None);
                }
                library.push_pending_ratings(&client, RETRY_BATCH).map(Some)
            })
            .await;
            this.update(cx, |this, _| {
                this.store.account.yt.retrying = false;
                match result {
                    Ok(Some(push)) if push.auth_failed => eprintln!(
                        "music-gpui: queued ratings: {} left, waiting for a working sign-in",
                        push.left
                    ),
                    Ok(Some(push)) if this.trace.is_some() || push.error.is_some() => eprintln!(
                        "music-gpui: queued ratings: {} sent, {} left, {} dropped{}",
                        push.sent,
                        push.left,
                        push.dropped,
                        push.error.map(|e| format!(" ({e})")).unwrap_or_default()
                    ),
                    Err(e) => eprintln!("music-gpui: queued ratings: {e}"),
                    _ => {}
                }
            })
            .ok();
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn liked(authoritative: bool, announce: bool) -> SyncRequest {
        SyncRequest {
            kind: SyncKind::Liked,
            authoritative,
            announce,
        }
    }

    fn full(authoritative: bool, announce: bool) -> SyncRequest {
        SyncRequest {
            kind: SyncKind::Full,
            authoritative,
            announce,
        }
    }

    /// ArchiveTune's triggers: only an account switch is authoritative.
    #[test]
    fn what_each_trigger_runs() {
        let plan = |t| SyncSchedule::plan(t, true);
        assert_eq!(plan(Trigger::Startup), Some(full(false, false)));
        assert_eq!(plan(Trigger::SignIn), Some(full(false, true)));
        assert_eq!(plan(Trigger::AccountSwitch), Some(full(true, true)));
        assert_eq!(plan(Trigger::Manual), Some(full(false, true)));
        assert_eq!(plan(Trigger::LikedPage), Some(liked(false, false)));
        assert_eq!(plan(Trigger::ManualLiked), Some(liked(false, true)));

        // "Sync automatically" off: only "Sync now".
        for t in [
            Trigger::Startup,
            Trigger::SignIn,
            Trigger::AccountSwitch,
            Trigger::LikedPage,
        ] {
            assert_eq!(SyncSchedule::plan(t, false), None, "{t:?}");
        }
        assert!(SyncSchedule::plan(Trigger::Manual, false).is_some());
        assert!(SyncSchedule::plan(Trigger::ManualLiked, false).is_some());
    }

    #[test]
    fn syncs_never_overlap() {
        let mut s = SyncSchedule::default();
        assert!(s.begin(liked(false, false)));
        assert_eq!(s.running(), Some(liked(false, false)));
        // Requests while it runs wait, merged into one.
        assert!(!s.begin(liked(false, false)));
        assert!(!s.begin(full(true, true)));
        assert!(!s.begin(liked(false, false)));
        let done = s.finish();
        assert_eq!(
            done.next,
            Some(full(true, true)),
            "the bigger one runs next"
        );
        assert!(!done.announce);
        assert_eq!(s.running(), Some(full(true, true)));
        let done = s.finish();
        assert_eq!(
            done,
            Finished {
                next: None,
                announce: true
            }
        );
        assert_eq!(s.running(), None);
        // Nothing running: finishing again does nothing.
        assert_eq!(s.finish().next, None);
    }

    #[test]
    fn a_covered_request_is_not_run_twice() {
        let mut s = SyncSchedule::default();
        assert!(s.begin(full(false, false)));
        // "Sync now" on the Liked tab while a full sync runs: covered, but toasted.
        assert!(!s.begin(liked(false, true)));
        assert_eq!(
            s.finish(),
            Finished {
                next: None,
                announce: true
            }
        );
        // A plain full sync doesn't cover an account switch's.
        assert!(s.begin(full(false, false)));
        assert!(!s.begin(full(true, true)));
        assert_eq!(s.finish().next, Some(full(true, true)));
        s.finish();
        // Signed out meanwhile: what waited is dropped.
        assert!(s.begin(liked(false, false)));
        assert!(!s.begin(full(true, true)));
        s.forget_queued();
        assert_eq!(s.finish().next, None);
    }
}
