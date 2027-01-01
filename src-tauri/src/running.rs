//! What is running now, and what is lost when a window closes. The question on closing (`window.rs`) and the file that
//! `restart.mjs` reads (`status.rs`) both use this.
use crate::{db::Db, state::AppState, workbench::schedule};
use rusqlite::OptionalExtension;
use serde::Serialize;
use std::sync::{
    atomic::{AtomicUsize, Ordering::SeqCst},
    Mutex, MutexGuard,
};

#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Kind {
    Scheduled,
    /// Work on one task: what it made is in the database.
    Task,
    /// Finding outdated sentences, or proposals for them. Also in the database.
    Sentences,
    Five,
    /// A question to the AI.
    Ai,
    /// The visual editor is open: its text is not in the app yet.
    Visual,
    /// An edit or a message on its way to the wiki.
    Saving,
    /// Something else that keeps its result in the database.
    #[serde(rename = "other")]
    Kept,
    /// Something else, for the window that asked for it.
    Other,
}
impl Kind {
    /// Whether only the window that asked for it gets the result.
    fn for_window(self) -> bool {
        matches!(self, Kind::Five | Kind::Ai | Kind::Visual | Kind::Other)
    }
}

#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Work {
    pub kind: Kind,
    /// The schedule or the task; 0 is none.
    id: i64,
    /// The window that asked for it. `None` for the one long job that can run at a time: that window says so itself.
    window: Option<String>,
}

struct Begun {
    nr: usize,
    kind: Kind,
    window: Option<String>,
}
static BEGUN: Mutex<Vec<Begun>> = Mutex::new(Vec::new());
fn begun() -> MutexGuard<'static, Vec<Begun>> {
    BEGUN.lock().unwrap_or_else(|e| e.into_inner())
}
/// Until this disappears, the work counts as running.
pub(crate) struct Running(usize);
impl Drop for Running {
    fn drop(&mut self) {
        begun().retain(|b| b.nr != self.0);
    }
}
fn begin(kind: Kind, window: Option<String>) -> Running {
    static NUMBER: AtomicUsize = AtomicUsize::new(0);
    let nr = NUMBER.fetch_add(1, SeqCst);
    begun().push(Begun { nr, kind, window });
    Running(nr)
}
/// Says what the long job is that `AppState::start` began.
pub(crate) fn long(kind: Kind) -> Running {
    begin(kind, None)
}
/// Work beside the long job, which `AppState::start` does not know of. Its result goes to this window.
pub(crate) fn beside(kind: Kind, window: &str) -> Running {
    begin(kind, Some(window.into()))
}

/// Everything that says what is running, at one moment.
#[derive(Default)]
struct Seen {
    schedule: i64,
    busy: bool,
    task: i64,
    long: Vec<Kind>,
    beside: Vec<(Kind, String)>,
    saving: bool,
    windows: Vec<String>,
}
fn look(state: &AppState) -> Seen {
    let mut seen = Seen {
        schedule: schedule::running_id(),
        busy: state.busy.load(SeqCst),
        task: state.working.load(SeqCst),
        saving: state.saving.try_lock().is_err(),
        windows: crate::window::labels(),
        ..Default::default()
    };
    for b in begun().iter() {
        match &b.window {
            Some(w) => seen.beside.push((b.kind, w.clone())),
            None => seen.long.push(b.kind),
        }
    }
    seen
}
fn list(seen: Seen) -> Vec<Work> {
    let work = |kind, id| Work {
        kind,
        id,
        window: None,
    };
    let mut out = vec![];
    if seen.schedule != 0 {
        out.push(work(Kind::Scheduled, seen.schedule));
    } else if seen.busy && seen.task != 0 {
        out.push(work(Kind::Task, seen.task));
    } else if seen.busy {
        // Finding sentences also asks the AI, and so can a conversation beside it: the other name says more.
        let named = |k: &&Kind| **k != Kind::Ai;
        let kind = seen.long.iter().find(named).or(seen.long.first());
        let kind = kind.copied().unwrap_or(Kind::Other);
        out.push(work(kind, 0));
    }
    // Those two save as part of their work.
    if seen.saving && !out.iter().any(|w| w.id != 0) {
        out.push(work(Kind::Saving, 0));
    }
    // When its window is gone, nobody gets the result any more.
    let here = |w: &String| seen.windows.contains(w);
    let beside = seen.beside.into_iter().filter(|(_, w)| here(w));
    out.extend(beside.map(|(kind, w)| Work {
        kind,
        id: 0,
        window: Some(w),
    }));
    out
}

/// Everything that is running, in all windows.
pub(crate) fn now(state: &AppState) -> Vec<Work> {
    list(look(state))
}
/// What stops, or loses its result, when this window closes. `last`: the app ends with it.
/// `busy`: this window waits for the long job.
pub(crate) fn lost(all: Vec<Work>, window: &str, last: bool, busy: bool) -> Vec<Work> {
    let own = |w: &Work| w.kind.for_window() && w.window.as_deref().map_or(busy, |l| l == window);
    all.into_iter().filter(|w| last || own(w)).collect()
}
/// Whether the long job is of no use to anybody once the window that waits for it has closed.
pub(crate) fn only_for_window(all: &[Work]) -> bool {
    all.iter()
        .any(|w| w.window.is_none() && w.kind.for_window())
}

/// What the user called it; empty if it has no name.
pub(crate) fn name(db: &Db, work: &Work) -> String {
    let sql = match work.kind {
        Kind::Scheduled => {
            "SELECT t.name FROM schedule s JOIN task t ON t.id=s.task_id WHERE s.id=?1"
        }
        Kind::Task => "SELECT name FROM task WHERE id=?1",
        _ => return String::new(),
    };
    let found = db.0.query_row(sql, [work.id], |r| r.get(0)).optional();
    found.ok().flatten().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn seen() -> Seen {
        Seen {
            windows: vec!["main".into(), "window-1".into()],
            ..Default::default()
        }
    }
    fn kinds(w: &[Work]) -> Vec<Kind> {
        w.iter().map(|w| w.kind).collect()
    }
    #[test]
    fn says_what_is_running() {
        assert!(list(seen()).is_empty());
        let of = |s: Seen| kinds(&list(s));
        let busy = || Seen {
            busy: true,
            ..seen()
        };
        assert_eq!(of(busy()), [Kind::Other]);
        assert_eq!(of(Seen { task: 3, ..busy() }), [Kind::Task]);
        // A scheduled task works on a task too, and saves by itself.
        let scheduled = Seen {
            schedule: 2,
            task: 3,
            saving: true,
            ..busy()
        };
        assert_eq!(of(scheduled), [Kind::Scheduled]);
        let sentences = Seen {
            long: vec![Kind::Ai, Kind::Sentences],
            saving: true,
            ..busy()
        };
        assert_eq!(of(sentences), [Kind::Sentences, Kind::Saving]);
        // The name of a job that just ended says nothing.
        let ended = Seen {
            long: vec![Kind::Five],
            ..seen()
        };
        assert!(of(ended).is_empty());
    }
    #[test]
    fn an_answer_for_a_closed_window_does_not_count() {
        let s = Seen {
            beside: vec![(Kind::Ai, "window-7".into()), (Kind::Ai, "main".into())],
            ..seen()
        };
        let all = list(s);
        assert_eq!(all.len(), 1);
        assert_eq!(lost(all.clone(), "main", false, false).len(), 1);
        assert!(lost(all.clone(), "window-1", false, true).is_empty());
        assert_eq!(lost(all, "window-1", true, false).len(), 1);
    }
    #[test]
    fn a_task_goes_on_in_another_window() {
        for (s, stays) in [
            (
                Seen {
                    schedule: 1,
                    ..seen()
                },
                true,
            ),
            (
                Seen {
                    busy: true,
                    task: 1,
                    ..seen()
                },
                true,
            ),
            (
                Seen {
                    saving: true,
                    ..seen()
                },
                true,
            ),
            (
                Seen {
                    busy: true,
                    long: vec![Kind::Kept],
                    ..seen()
                },
                true,
            ),
            (
                Seen {
                    busy: true,
                    long: vec![Kind::Five],
                    ..seen()
                },
                false,
            ),
            (
                Seen {
                    busy: true,
                    ..seen()
                },
                false,
            ),
        ] {
            let all = list(s);
            assert_eq!(lost(all.clone(), "main", false, true).is_empty(), stays);
            // Another window than the one that waits for it.
            assert!(lost(all.clone(), "main", false, false).is_empty());
            assert_eq!(only_for_window(&all), !stays);
            assert_eq!(lost(all, "main", true, false).len(), 1);
        }
    }
    #[test]
    fn work_ends_when_it_is_dropped() {
        let there = || {
            let all = begun();
            all.iter().any(|b| b.window.as_deref() == Some("test"))
        };
        let work = beside(Kind::Ai, "test");
        assert!(there());
        drop(work);
        assert!(!there());
    }
}
