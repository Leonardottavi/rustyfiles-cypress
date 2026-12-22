//! Keeps a faulty menu extension of another program from ending rustyfiles at every right-click.
//!
//! WHY. The handlers of the shell's context menu run inside this process, and nothing can catch a fault in one (release builds end at
//! once on a panic as well). An extension that crashes on some file ended the app at each right-click on it, and at every start after
//! that, with no way out but finding and uninstalling the program it belongs to.
//!
//! Each process of the app keeps one mark file in `<settings folder>\shell-menu`, open with no sharing for as long as it lives. The
//! file holds one byte while handlers are being asked and is empty otherwise. Windows closes it with the process, so a mark that can be
//! opened belongs to a process that ended, and one with a byte in it to a process that ended inside a handler: another running
//! rustyfiles never looks like that. Then the file `off` is written, and no process of the app asks the handlers until the user brings
//! them back ([`bring_back`]).
//!
//! THREAD. Everything here that touches the disk belongs on the thread that asks the shell or on a background one; [`set_folder`] and
//! [`is_off`] do not touch it.

use std::fs::{File, OpenOptions};
use std::os::windows::fs::{FileExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use parking_lot::Mutex;

/// A question to the handlers that takes longer than this hangs; it did not crash (`sta::run_menu` leaves its thread behind).
const HUNG_AFTER: Duration = Duration::from_secs(3);

struct Marks {
    dir: PathBuf,
    /// This process's mark; `None` when it could not be made (the menus then work unguarded) and after [`Marks::close`].
    file: Option<File>,
    /// The questions running now: number and start.
    running: Vec<(u64, Instant)>,
    next: u64,
    /// A crash was found but `off` could not be written: off for this run at least.
    off_unsaved: bool,
}

impl Marks {
    fn off_file(dir: &Path) -> PathBuf {
        dir.join("off")
    }

    /// Looks at the marks of ended processes and makes this one's.
    fn open(dir: &Path) -> Marks {
        let mut ended = Vec::new();
        let mut crashed = false;
        for path in std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "mark")) {
            // (a living process shares its mark with nobody: opening it fails)
            let Ok(f) = OpenOptions::new().read(true).write(true).share_mode(0).open(&path) else { continue };
            crashed |= f.metadata().is_ok_and(|m| m.len() > 0);
            ended.push(path);
        }
        let mut off_unsaved = false;
        if crashed {
            log::warn!("menus: rustyfiles ended while other programs' menu extensions were asked; they are left out until they are turned on again");
            if let Err(e) = std::fs::write(Marks::off_file(dir), b"") {
                log::warn!("menus: {} could not be written: {e}", Marks::off_file(dir).display());
                off_unsaved = true;
            }
        }
        // (a crash that could not be written down keeps its mark: the next start finds it again)
        if !off_unsaved {
            for path in ended {
                let _ = std::fs::remove_file(path);
            }
        }
        let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        let path = dir.join(format!("{}-{since}.mark", std::process::id()));
        let file = std::fs::create_dir_all(dir).and_then(|()| OpenOptions::new().write(true).create_new(true).share_mode(0).open(&path));
        if let Err(e) = &file {
            log::warn!("menus: no mark can be kept in {}: {e}", dir.display());
        }
        Marks { dir: dir.to_path_buf(), file: file.ok(), running: Vec::new(), next: 0, off_unsaved }
    }

    fn is_off(&self) -> bool {
        self.off_unsaved || Marks::off_file(&self.dir).exists()
    }

    /// `None`: the handlers are not to be asked.
    fn begin(&mut self, now: Instant) -> Option<u64> {
        if self.is_off() {
            return None;
        }
        self.running.retain(|(_, at)| now.saturating_duration_since(*at) <= HUNG_AFTER);
        if self.running.is_empty() && let Some(f) = &self.file {
            // (not flushed: Windows keeps what a process wrote when the process ends, and a flush would cost milliseconds)
            let _ = f.seek_write(b"1", 0);
        }
        self.next += 1;
        self.running.push((self.next, now));
        Some(self.next)
    }

    fn end(&mut self, id: u64) {
        self.running.retain(|(n, _)| *n != id);
        if self.running.is_empty() && let Some(f) = &self.file {
            let _ = f.set_len(0);
        }
    }

    fn bring_back(&mut self) {
        self.off_unsaved = false;
        if let Err(e) = std::fs::remove_file(Marks::off_file(&self.dir))
            && e.kind() != std::io::ErrorKind::NotFound
        {
            log::warn!("menus: the extensions could not be turned on again: {e}");
        }
    }

    /// The process ends in the ordinary way, whatever still runs.
    fn close(&mut self) {
        if let Some(f) = self.file.take() {
            let _ = f.set_len(0);
        }
    }
}

static FOLDER: OnceLock<PathBuf> = OnceLock::new();
static MARKS: Mutex<Option<Marks>> = Mutex::new(None);
/// What the last look at the disk said, for the interface.
static OFF: AtomicBool = AtomicBool::new(false);

/// Runs `f` on this process's marks, made at the first use. `None` before [`set_folder`] (tests, tools, the dialog DLL).
fn with_marks<T>(f: impl FnOnce(&mut Marks) -> T) -> Option<T> {
    let dir = FOLDER.get()?;
    let mut marks = MARKS.lock();
    let m = marks.get_or_insert_with(|| Marks::open(dir));
    let out = f(m);
    OFF.store(m.is_off(), Ordering::Relaxed);
    Some(out)
}

/// Turns the guard on, with its files under the app's settings folder.
pub fn set_folder(settings: &Path) {
    let _ = FOLDER.set(settings.join("shell-menu"));
}

/// Looks for a run that ended inside a handler (at the start, on a background thread); [`is_off`] says what was found.
pub fn check() {
    with_marks(|_| ());
}

/// Whether other programs' menu extensions are left out.
pub fn is_off() -> bool {
    OFF.load(Ordering::Relaxed)
}

/// The user wants the extensions in the menus again.
pub fn bring_back() {
    with_marks(Marks::bring_back);
}

/// The app quits: a handler that still hangs is not taken for a crash at the next start.
pub fn finish() {
    // (never waits long: a menu thread holds this for a few file calls at most)
    if let Some(mut marks) = MARKS.try_lock_for(Duration::from_millis(200))
        && let Some(m) = marks.as_mut()
    {
        m.close();
    }
}

/// Handlers of other programs are being asked for as long as this lives.
#[must_use]
pub struct Query(Option<u64>);

/// To hold while handlers of other programs run. `None`: they ended the app before and are not to be asked.
pub fn enter() -> Option<Query> {
    match with_marks(|m| m.begin(Instant::now())) {
        Some(Some(id)) => Some(Query(Some(id))),
        Some(None) => None,
        None => Some(Query(None)),
    }
}

impl Drop for Query {
    fn drop(&mut self) {
        if let Some(id) = self.0
            && let Some(m) = MARKS.lock().as_mut()
        {
            m.end(id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rf-menu-guard-test-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    /// (dropping `Marks` is what the end of its process does: the file is closed as it stands)
    #[test]
    fn an_end_inside_a_query_turns_the_extensions_off_until_brought_back() {
        let d = temp("crash");
        let now = Instant::now();
        let mut first = Marks::open(&d);
        assert!(first.begin(now).is_some());
        let mut beside = Marks::open(&d);
        drop(first);
        let mut second = Marks::open(&d);
        assert_eq!(second.begin(now), None, "the run after the crash");
        assert_eq!(beside.begin(now), None, "a process that was running all along follows");
        drop(second);
        let mut third = Marks::open(&d);
        assert!(third.is_off(), "and every later run");
        third.bring_back();
        assert!(third.begin(now).is_some() && beside.begin(now).is_some());
        drop((third, beside));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn live_idle_and_hung_processes_raise_no_alarm() {
        let d = temp("alive");
        let now = Instant::now();
        let mut busy = Marks::open(&d);
        let id = busy.begin(now).unwrap();
        assert!(!Marks::open(&d).is_off(), "another process is inside a handler right now");
        let nested = busy.begin(now).unwrap();
        busy.end(id);
        busy.end(nested);
        drop(busy);
        assert!(!Marks::open(&d).is_off(), "it ended between two menus");

        let mut hung = Marks::open(&d);
        hung.begin(now).unwrap();
        let later = hung.begin(now + HUNG_AFTER * 2).unwrap();
        hung.end(later);
        drop(hung);
        assert!(!Marks::open(&d).is_off(), "a handler that never came back is no crash");

        let mut quit = Marks::open(&d);
        quit.begin(now).unwrap();
        quit.close();
        drop(quit);
        assert!(!Marks::open(&d).is_off(), "the user quit while a handler hung");
        assert_eq!(std::fs::read_dir(&d).map_or(0, |r| r.count()), 1, "only the last one's own mark is left");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// What the guard adds to a right-click. Measures this machine's disk: run it alone.
    #[test]
    #[ignore = "measures time"]
    fn a_mark_costs_well_under_a_millisecond() {
        let d = temp("cost");
        let mut m = Marks::open(&d);
        let n = 1000;
        let at = Instant::now();
        for _ in 0..n {
            let id = m.begin(Instant::now()).unwrap();
            m.end(id);
        }
        let each = at.elapsed() / n;
        println!("one mark, set and cleared: {each:?}");
        drop(m);
        let _ = std::fs::remove_dir_all(&d);
        assert!(each < Duration::from_millis(1), "{each:?}");
    }
}
