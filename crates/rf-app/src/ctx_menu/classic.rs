//! Windows' classic right-click menu with rustyfiles' own menu in it. The rows are the very ones our menu would show (the file list's
//! and the sidebar's), turned into Windows' rows: the list this menu had of its own fell behind (no commands of the user's, no Convert,
//! no Sort), and a row that is in the one menu is in the other now. What a row does runs on the interface's thread; the menu itself,
//! with the other programs' handlers in it, is open on a shell thread.

use std::future::Future;
use std::path::PathBuf;
use std::sync::{Arc, Weak};
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::{Duration, Instant};

use futures::channel::oneshot;
use futures::future::{Either, select};
use gpui_kit::*;
use parking_lot::Mutex;
use rf_win::ctxmenu::{ExtraItem, MenuOutcome, Ours, ShellIcon, ShellItem, ShellTarget};

use super::{CommandOrigin, OwnProgram, Packaged};
use crate::fluent_menu::{Item, Menu, MenuIcon, Pending, Run, Sub, expand_sides, quick_into_rows};
use crate::settings::{MenuPrefs, ProgramCommands};
use crate::t;

/// How long the menu waits for what is read beside it: the packaged programs' commands, the user's own programs for the file.
const EXTRAS_WAIT: Duration = Duration::from_millis(1500);
/// How long a right click waits for Windows' menu before ours opens instead: a handler that hangs must not leave it unanswered.
const OPENS_WITHIN: Duration = Duration::from_secs(3);

/// The menu's way from the click: being built, open, given up (ours opened, or what was clicked is not there any more), or closed.
const WAITING: u8 = 0;
const OPEN: u8 = 1;
const GIVEN_UP: u8 = 2;
const CLOSED: u8 = 3;

thread_local! {
    /// The menu asked for last, and when; the interface's thread asks for all of them.
    static LAST: std::cell::RefCell<(Weak<AtomicU8>, Instant)> = std::cell::RefCell::new((Weak::new(), Instant::now()));
}

/// The one classic menu there may be. A second one, asked for while the first was being built or stood open, ran inside its message
/// loop and took the hook that fills the submenus with it: those of the first came up empty.
#[derive(Clone)]
pub(crate) struct Turn(Arc<AtomicU8>);

impl Turn {
    /// The turn for a menu, or none while another is being built or open. (One that a handler holds longer than a click waits is not
    /// waited for: it does not open any more.)
    pub(crate) fn take() -> Option<Turn> {
        LAST.with_borrow_mut(|(last, asked)| {
            if let Some(last) = last.upgrade().map(Turn) {
                if asked.elapsed() > OPENS_WITHIN {
                    last.give_up();
                }
                if matches!(last.0.load(Ordering::SeqCst), WAITING | OPEN) {
                    return None;
                }
            }
            let turn = Turn(Arc::new(AtomicU8::new(WAITING)));
            (*last, *asked) = (Arc::downgrade(&turn.0), Instant::now());
            Some(turn)
        })
    }

    /// The menu that is being built does not open any more; one that is open stays.
    pub(crate) fn give_up_waiting() {
        if let Some(last) = LAST.with_borrow(|(last, _)| last.upgrade()) {
            Turn(last).give_up();
        }
    }

    /// Whether the menu is given up; it cannot be once it is open.
    fn give_up(&self) -> bool {
        self.leave_waiting(GIVEN_UP) || self.0.load(Ordering::SeqCst) == GIVEN_UP
    }

    fn leave_waiting(&self, to: u8) -> bool {
        self.0.compare_exchange(WAITING, to, Ordering::SeqCst, Ordering::SeqCst).is_ok()
    }

    /// `menu`, opened in this turn and ending it when it closes.
    pub(crate) fn menu(self, menu: Ours) -> Ours {
        let closed = self.clone();
        Ours { may_open: Some(Box::new(move || self.leave_waiting(OPEN))), closed: Some(Box::new(move || closed.0.store(CLOSED, Ordering::SeqCst))), ..menu }
    }
}

type OpenIn = Box<dyn Fn(String, &mut Window, &mut App)>;

pub(crate) struct Ask {
    pub target: ShellTarget,
    /// The folder it is asked in.
    pub dir: PathBuf,
    /// Our own menu.
    pub menu: Menu,
    /// The user's own commands, there whatever Windows' menu has.
    pub commands: Vec<Item>,
    /// How a file is opened in one of the user's own programs for its kind; asked where our menu has "Open with".
    pub open_in: Option<OpenIn>,
    /// In the window, as the mouse's position is.
    pub at: Point<Pixels>,
    /// Windows' extended commands too, as with Shift held.
    pub extended: bool,
}

/// Opens the menu. `fresh` says whether what was clicked is still what the rows would work on; `ours` opens our own menu, for when
/// Windows' does not come; `done` is told once how it ended, before a chosen row of ours runs.
pub(crate) fn show(
    turn: Turn,
    ask: Ask,
    fresh: impl Fn(&App) -> bool + 'static,
    ours: impl FnOnce(&mut Window, &mut App) + 'static,
    done: impl FnOnce(&MenuOutcome, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let clicked = Instant::now();
    let Ask { target, dir, menu, commands, open_in, at, extended } = ask;
    let (at, icon_px) = (on_screen(window, at), (16. * window.scale_factor()).round() as u32);
    let (items, background) = match &target {
        ShellTarget::Items(items) => (items.clone(), false),
        ShellTarget::One(item) => (vec![item.clone()], false),
        ShellTarget::Background(_) => (Vec::new(), true),
    };
    let names = super::variable_names(&items, &dir);
    let only_new = cx.global::<crate::settings::Settings>().menu.program_commands == ProgramCommands::NewMenu;
    let (tx, packaged) = oneshot::channel::<Vec<Packaged>>();
    let asked_for = if background { vec![dir.clone()] } else { items.clone() };
    rf_win::sta::run_menu(move |_| {
        let _ = tx.send(super::packaged_commands(rf_win::pkgverbs::for_items(&asked_for, background)));
    });
    let file = items.into_iter().next().filter(|_| open_in.is_some());
    let read = cx.background_spawn(async move {
        let programs: Vec<OwnProgram> = file.map(|f| super::own_programs(&f)).unwrap_or_default();
        // (Windows' "Send to" is told by what is in it, asked only where the programs' commands beside it go)
        let send_to: Vec<String> = if only_new { super::send_to_targets().into_iter().map(|(t, _)| t.name).collect() } else { Vec::new() };
        (programs, send_to)
    });
    let handle = window.window_handle();
    cx.spawn(async move |cx| {
        let until = clicked + EXTRAS_WAIT;
        let packaged = before(until, async { packaged.await.unwrap_or_default() }, cx).await;
        let (programs, send_to) = before(until, read, cx).await;
        let seen = Arc::new(Mutex::new(Vec::new()));
        let (tx, mut answer) = oneshot::channel();
        let (runs, on_selection, rename) = cx.update(|cx| {
            let prefs = cx.global::<crate::settings::Settings>().menu.clone();
            let packaged = match super::with_packaged(packaged, Pending::Ready(Default::default()), &prefs, &names) {
                Pending::Ready(items) => items.to_vec(),
                Pending::Failed => Vec::new(),
            };
            let mut made = Rows { icon_px, runs: Vec::new() };
            let mut rows = made.of(&own_rows(menu, program_rows(programs, open_in)), false);
            let on_selection = made.runs.len();
            for (block, users) in [(commands, true), (packaged, false)] {
                rows.push(ExtraItem::line());
                rows.extend(made.of(&block, users));
            }
            let rename = rows.iter().find(|r| r.verb == "rename").map(|r| r.id);
            let filter = Filter { ours: rows.iter().map(|r| r.verb).filter(|v| !v.is_empty()).collect(), prefs, names: names.clone(), send_to, seen: seen.clone() };
            let opening = turn.clone();
            rf_win::sta::run_classic(move |owner| {
                if opening.0.load(Ordering::SeqCst) == GIVEN_UP {
                    return;
                }
                let menu = opening.menu(Ours { rows, keep: Some(Box::new(move |row| filter.keeps(row))), look_inside: only_new, ..Default::default() });
                let ended = rf_win::ctxmenu::show(owner, &target, at, extended, menu).map_err(|e| format!("{e:#}"));
                let shift = shift_held();
                // A command of Windows' own (a deletion, a new item) changes the folder behind our back: where no change notice comes (a
                // WSL distribution's folder, many network drives) the panes showing it are read again (asked here, off the UI thread).
                let touched = matches!(ended, Ok(MenuOutcome::Invoked(_) | MenuOutcome::NewFile(_))).then(|| crate::status_center::within(&[dir]));
                let _ = tx.send((ended, shift, touched));
            });
            (made.runs, on_selection, rename)
        });
        let answer = loop {
            let tick = cx.background_executor().timer(Duration::from_millis(50));
            match select(&mut answer, Box::pin(tick)).await {
                Either::Left((answer, _)) => break answer.ok(),
                Either::Right(_) => {
                    let still = cx.update(|cx| fresh(cx));
                    if (!still || clicked.elapsed() > OPENS_WITHIN) && turn.give_up() {
                        break None;
                    }
                }
            }
        };
        cx.update(|_| super::note_seen(std::mem::take(&mut *seen.lock()).into_iter(), CommandOrigin::Classic, &names));
        let (ended, shift, touched) = answer.unwrap_or_else(|| (Err("no answer".into()), false, None));
        if let Some(t) = &touched {
            cx.update(|cx| crate::workspace::reread_touched(t, cx));
        }
        let outcome = ended.unwrap_or_else(|e| {
            log::warn!("classic menu: {e}");
            MenuOutcome::Dismissed
        });
        let never_opened = matches!(turn.0.load(Ordering::SeqCst), WAITING | GIVEN_UP);
        let _ = handle.update(cx, |_, window, cx| {
            // The menu stood on the shell thread's own window, which stays in front after it: a rename box or a question of ours would
            // open in a window that is not active, with no caret.
            if in_our_window(&outcome) && !window.is_window_active() {
                window.activate_window();
            }
            done(&outcome, window, cx);
            let row = match outcome {
                MenuOutcome::Custom(id) => Some(id as usize),
                MenuOutcome::Rename => rename.map(|id| id as usize),
                _ => None,
            };
            match row {
                // Our menu's rows work on the selection: never on another one than the menu was opened for. (The user's commands and the
                // programs' have their items with them.)
                Some(id) if id <= on_selection && !fresh(cx) => log::warn!("classic menu: the selection changed under the menu, its row is not run"),
                Some(id) => {
                    if let Some(run) = id.checked_sub(1).and_then(|i| runs.get(i)) {
                        super::with_shift(shift, || run(window, cx));
                    }
                }
                None if never_opened && fresh(cx) => ours(window, cx),
                None => {}
            }
        });
    })
    .detach();
}

/// What `what` gives, or nothing of it past `until`.
async fn before<T: Default>(until: Instant, what: impl Future<Output = T>, cx: &AsyncApp) -> T {
    let limit = cx.background_executor().timer(until.saturating_duration_since(Instant::now()));
    match select(Box::pin(what), Box::pin(limit)).await {
        Either::Left((v, _)) => v,
        Either::Right(_) => {
            log::warn!("classic menu: opened without a part that was not read in time");
            T::default()
        }
    }
}

/// Whether the menu ended in something that goes on in our window: a row of ours, a rename, a new item whose name is typed next.
fn in_our_window(outcome: &MenuOutcome) -> bool {
    !matches!(outcome, MenuOutcome::Dismissed | MenuOutcome::Invoked(_))
}

#[cfg(windows)]
fn on_screen(window: &Window, at: Point<Pixels>) -> (i32, i32) {
    use windows::Win32::Foundation::{HWND, POINT};
    let scale = window.scale_factor();
    let mut pt = POINT { x: (f32::from(at.x) * scale).round() as i32, y: (f32::from(at.y) * scale).round() as i32 };
    // SAFETY: only reads where the window is; a window that is gone leaves the point as it was
    let _ = unsafe { windows::Win32::Graphics::Gdi::ClientToScreen(HWND(crate::look::window::hwnd_of(window) as *mut _), &mut pt) };
    (pt.x, pt.y)
}

#[cfg(not(windows))]
fn on_screen(_: &Window, _: Point<Pixels>) -> (i32, i32) {
    (0, 0)
}

/// Shift as it is on the keyboard now: the interface's thread has not seen the keys pressed while the menu was open.
#[cfg(windows)]
fn shift_held() -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_SHIFT};
    // SAFETY: reads the keyboard's state
    unsafe { GetAsyncKeyState(VK_SHIFT.0 as i32) < 0 }
}

#[cfg(not(windows))]
fn shift_held() -> bool {
    false
}

/// Which rows of Windows' and of other programs stay in the menu.
struct Filter {
    /// The commands of Windows' that rows of ours stand for.
    ours: Vec<&'static str>,
    prefs: MenuPrefs,
    names: Vec<String>,
    /// The entries of "Send to"; read only where the classic menu's commands are left out.
    send_to: Vec<String>,
    /// The programs' commands met, for Settings › Menu › "Hidden commands".
    seen: Arc<Mutex<Vec<String>>>,
}

impl Filter {
    fn keeps(&self, row: &ShellItem) -> bool {
        let is = |row: &ShellItem, verb: &str| row.verb.eq_ignore_ascii_case(verb);
        let windows_own = super::HIDDEN_VERBS.iter().chain(&self.ours).any(|verb| is(row, verb))
            || row.children.iter().any(|c| is(c, "openas") || is(c, "NewFolder"))
            || super::is_shells_send_to(row, &self.send_to);
        // (a row of ours the user switched off does not come back as Windows' own)
        if !self.ours.iter().any(|verb| is(row, verb)) && switched_off(&self.prefs).any(|verb| is(row, verb)) {
            return false;
        }
        if windows_own {
            return true;
        }
        self.seen.lock().push(row.label.clone());
        self.prefs.program_commands != ProgramCommands::NewMenu && !self.prefs.hidden_commands.contains(&super::command_key(&row.label, &self.names).0)
    }
}

/// The commands of Windows' whose row of ours is switched off in Settings › Menu. Not Print, which that switch only brings up from the
/// longer menu.
fn switched_off(prefs: &MenuPrefs) -> impl Iterator<Item = &'static str> {
    [
        (prefs.open, "open"),
        (prefs.open_in_new_tab, "opennewtab"),
        (prefs.open_in_new_window, "opennewwindow"),
        (prefs.copy_path, "copyaspath"),
        (prefs.create_shortcut, "link"),
        (prefs.properties, "properties"),
    ]
    .into_iter()
    .filter_map(|(shown, verb)| (!shown).then_some(verb))
}

/// The user's own programs for the file, as rows.
fn program_rows(programs: Vec<OwnProgram>, open_in: Option<OpenIn>) -> Vec<Item> {
    let Some(open_in) = open_in.map(std::rc::Rc::new) else { return Vec::new() };
    programs
        .into_iter()
        .map(|(program, picture)| {
            let picture = picture.as_ref().and_then(crate::image_cache::to_render_image).map_or(MenuIcon::None, MenuIcon::Image);
            let open_in = open_in.clone();
            Item::action(rf_core::openrules::program_label(&program), picture, move |w, cx| open_in(program.clone(), w, cx))
        })
        .collect()
}

/// Our menu as plain rows, for a menu that has neither a row of buttons nor buttons in its rows. What Windows' menu brings itself is
/// left out: "Send to", "Open with" but for the user's own `programs`, "Show more options"; and "New" but for our own rows.
fn own_rows(menu: Menu, programs: Vec<Item>) -> Vec<Item> {
    let mut items = Vec::with_capacity(menu.items.len());
    for item in menu.items {
        match item {
            Item::Sub { items: Sub::Pending { key: "openwith", .. }, .. } => {
                if !programs.is_empty() {
                    items.push(Item::sub(t!("Programlarımla aç"), MenuIcon::None, programs.clone()));
                }
            }
            Item::Sub { items: Sub::Pending { fallback, .. }, .. } => items.extend(fallback.iter().flat_map(|rows| rows.iter().cloned()).map(named_alone)),
            other => items.push(other),
        }
    }
    expand_sides(quick_into_rows(Menu { quick: menu.quick, items }).items)
}

/// A row of "New" with a name that says so outside that submenu.
fn named_alone(mut item: Item) -> Item {
    if let Item::Action { label, .. } = &mut item {
        for (inside, alone) in [(t!("Klasör"), t!("Yeni klasör")), (t!("Metin belgesi"), t!("Yeni metin belgesi"))] {
            if *label == inside {
                *label = alone.into();
                break;
            }
        }
    }
    item
}

struct Rows {
    icon_px: u32,
    /// What each row does, by its id less one.
    runs: Vec<Run>,
}

impl Rows {
    /// `users`: commands the user made, never left out for a row of the same name.
    fn of(&mut self, items: &[Item], users: bool) -> Vec<ExtraItem> {
        let mut rows = Vec::with_capacity(items.len());
        for item in items {
            match item {
                Item::Separator => rows.push(ExtraItem::line()),
                Item::Action { label, icon, hint, mnemonic, enabled, checked, run, verb, .. } => {
                    rows.push(ExtraItem { enabled: *enabled, checked: *checked, key: *mnemonic, verb, ..self.row(label, hint.as_ref(), icon, Some(run), users) });
                }
                Item::Sub { label, icon, hint, mnemonic, items: Sub::Items(inside), click } => {
                    let mut children = Vec::new();
                    // (a click on such a row only opens it here: what it would do is the first row in it, and a double click's)
                    if let Some(run) = click {
                        children.push(ExtraItem { main: true, ..self.row(label, None, &MenuIcon::None, Some(run), users) });
                        children.push(ExtraItem::line());
                    }
                    children.extend(self.of(inside, users));
                    if !children.is_empty() {
                        rows.push(ExtraItem { key: *mnemonic, children, ..self.row(label, hint.as_ref(), icon, None, users) });
                    }
                }
                // (`own_rows` leaves neither)
                Item::Sub { .. } | Item::Pair { .. } => {}
            }
        }
        rows
    }

    fn row(&mut self, label: &str, hint: Option<&SharedString>, icon: &MenuIcon, run: Option<&Run>, users: bool) -> ExtraItem {
        self.runs.extend(run.cloned());
        ExtraItem {
            id: run.map_or(0, |_| self.runs.len() as u32),
            label: match hint.filter(|h| !h.is_empty()) {
                Some(hint) => format!("{label}\t{hint}"),
                None => label.to_string(),
            },
            enabled: true,
            icon: picture(icon, self.icon_px),
            always: users,
            ..Default::default()
        }
    }
}

/// A row's picture as a menu holds one, `px` big: a program's icon or a tag's colour. Not our line icons, which no classic menu has.
fn picture(icon: &MenuIcon, px: u32) -> Option<ShellIcon> {
    let picture = match icon {
        MenuIcon::Image(image) => {
            let size = image.size(0);
            // (the picture's bytes are blue first; the scaling does not mind)
            let mut picture = image::RgbaImage::from_raw(size.width.0 as u32, size.height.0 as u32, image.as_bytes(0)?.to_vec())?;
            premultiply(&mut picture);
            if picture.dimensions() == (px, px) { picture } else { image::imageops::resize(&picture, px, px, image::imageops::FilterType::Triangle) }
        }
        MenuIcon::Dot(color) => {
            let c = Rgba::from(*color);
            let (centre, radius) = (px as f32 / 2., px as f32 * 0.3);
            let mut dot = image::RgbaImage::from_fn(px, px, |x, y| {
                let far = (x as f32 + 0.5 - centre).hypot(y as f32 + 0.5 - centre);
                image::Rgba([c.b, c.g, c.r, c.a * (radius + 0.5 - far).clamp(0., 1.)].map(|v| (v * 255.).round() as u8))
            });
            premultiply(&mut dot);
            dot
        }
        _ => return None,
    };
    Some(ShellIcon { width: picture.width(), height: picture.height(), bgra: picture.into_raw(), monochrome: false })
}

fn premultiply(picture: &mut image::RgbaImage) {
    for p in picture.pixels_mut() {
        let a = p.0[3] as u32;
        for c in &mut p.0[..3] {
            *c = ((*c as u32 * a + 127) / 255) as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Filter, Rows, Turn, in_our_window, own_rows, picture};
    use crate::fluent_menu::{Item, Menu, MenuIcon, Quick, Sub};
    use crate::settings::{MenuPrefs, ProgramCommands};
    use crate::t;
    use gpui_kit::assets::IconName as L;
    use rf_win::ctxmenu::{ExtraItem, MenuOutcome, ShellItem};
    use std::rc::Rc;

    fn row(label: &str) -> Item {
        Item::action(label.to_string(), MenuIcon::None, |_, _| {})
    }

    fn waiting(label: &str, key: &'static str, fallback: Option<Vec<Item>>) -> Item {
        Item::Sub { hint: None, mnemonic: None, label: label.to_string().into(), icon: MenuIcon::None, items: Sub::Pending { key, fallback: fallback.map(Rc::new) }, click: None }
    }

    fn texts(rows: &[ExtraItem]) -> Vec<String> {
        rows.iter().map(|r| r.label.clone()).collect()
    }

    /// Every row of our menu is in Windows', with what it does; what Windows' menu has itself (Send to, its own commands) is not
    /// brought along, and only a row of ours is taken for a command of Windows'.
    #[test]
    fn our_menu_is_whole_in_windows_menu() {
        let menu = Menu {
            quick: vec![Quick::new(L::Trash, format!("{}  (Del)", t!("Sil")), true, |_, _| {}).key('d').verb("delete")],
            items: vec![
                row(t!("Aç")).verb("open").side(L::SquarePlus, t!("Yeni sekmede aç"), false, |_, _| {}).side_verb("opennewtab"),
                waiting(t!("Şununla aç"), "openwith", None),
                waiting(t!("Gönder"), "sendto", None),
                waiting(t!("Yeni"), "new", Some(vec![row(t!("Klasör")).hint("Ctrl+Shift+N"), row(t!("Listeden klasörler…"))])),
                Item::sub_click(t!("Sıkıştır"), MenuIcon::None, vec![row("ZIP").checked(true), Item::Separator, row("7z").enabled(false)], |_, _| {}),
                waiting(t!("Diğer seçenekleri göster"), "more", None),
            ],
        };
        let mut made = Rows { icon_px: 16, runs: Vec::new() };
        let rows = made.of(&own_rows(menu, vec![row("Paint")]), false);
        assert_eq!(
            texts(&rows),
            [
                format!("{}\tDel", t!("Sil")),
                "-".into(),
                t!("Aç").into(),
                t!("Yeni sekmede aç").into(),
                t!("Programlarımla aç").into(),
                format!("{}\tCtrl+Shift+N", t!("Yeni klasör")),
                t!("Listeden klasörler…").into(),
                t!("Sıkıştır").into(),
            ]
        );
        assert_eq!((rows[0].verb, rows[0].key, rows[2].verb, rows[3].verb), ("delete", Some('d'), "open", "opennewtab"));
        assert_eq!(texts(&rows[4].children), ["Paint"]);
        let compress = &rows[7].children;
        assert_eq!(texts(compress), [t!("Sıkıştır"), "-", "ZIP", "-", "7z"], "what a click on the submenu's row does comes first in it");
        assert!(compress[0].main && compress[2].checked && !compress[4].enabled);

        let own = made.of(&[row(t!("Sil")), Item::sub("Tools", MenuIcon::None, vec![row("A & B")])], true);
        assert!(own.iter().all(|r| r.always && r.verb.is_empty()), "a command named like one of Windows' is still the user's");
        assert_eq!(texts(&own[1].children), ["A & B"]);
        let mut ids: Vec<u32> = rows.iter().chain(&own).flat_map(|r| std::iter::once(r).chain(&r.children)).filter(|r| r.label != "-" && r.children.is_empty()).map(|r| r.id).collect();
        ids.sort_unstable();
        assert_eq!(ids, (1..=made.runs.len() as u32).collect::<Vec<_>>(), "each row has what it does");
    }

    /// In every language the row of ours is known as Windows' command, whatever the two are called: known by their words, a deletion went
    /// past our question and Rename did nothing where the button and the row are translated differently.
    #[test]
    fn our_rows_are_known_as_windows_commands_in_every_language() {
        for lang in rf_i18n::Lang::all() {
            rf_i18n::set(lang);
            let menu = Menu { quick: crate::folder_view::FolderView::quick_clipboard(&gpui_kit::WeakEntity::new_invalid(), true), items: Vec::new() };
            let verbs: Vec<_> = Rows { icon_px: 16, runs: Vec::new() }.of(&own_rows(menu, Vec::new()), false).iter().map(|r| r.verb).collect();
            assert_eq!(verbs, ["cut", "copy", "paste", "rename", "Windows.ModernShare", "delete", "properties"], "{}", lang.code());
        }
        rf_i18n::set(rf_i18n::Lang::Tr);
    }

    /// The choices of Settings › Menu hold here: a hidden command is left out, and with "Only the new menu" the programs' classic ones
    /// are, never Windows' own New, Open with and Send to or a command a row of ours stands for.
    #[test]
    fn hidden_commands_stay_hidden_and_windows_own_rows_stay() {
        let item = |label: &str, verb: &str, children: Vec<ShellItem>| ShellItem {
            id: 1,
            label: label.into(),
            hint: None,
            mnemonic: None,
            verb: verb.into(),
            icon: None,
            enabled: true,
            separator: false,
            children,
            deferred: None,
        };
        let filter = |prefs: MenuPrefs| Filter { ours: vec!["print"], prefs, names: vec!["song".into()], send_to: vec!["Documents".into(), "Mail".into()], seen: Default::default() };
        let hidden = filter(MenuPrefs { hidden_commands: vec!["hashes".into()], ..MenuPrefs::default() });
        assert!(!hidden.keeps(&item("Hashes...", "", vec![])));
        assert!(hidden.keeps(&item("Compress to song.zip", "", vec![])) && hidden.keeps(&item("Open", "open", vec![])));
        assert_eq!(*hidden.seen.lock(), ["Hashes...", "Compress to song.zip"], "listed in Settings, without Windows' own");

        let off = filter(MenuPrefs { open: false, open_in_new_window: false, ..MenuPrefs::default() });
        assert!(!off.keeps(&item("Open", "open", vec![])) && !off.keeps(&item("Open in new window", "opennewwindow", vec![])), "a row switched off comes back as Windows' own");
        assert!(off.keeps(&item("Cut", "cut", vec![])) && off.seen.lock().is_empty());
        assert!(Filter { ours: vec!["open"], ..off }.keeps(&item("Open", "open", vec![])), "the sidebar's menu has its Open whatever the switch says");

        let new = filter(MenuPrefs { program_commands: ProgramCommands::NewMenu, ..MenuPrefs::default() });
        assert!(!new.keeps(&item("Hashes", "", vec![])));
        for own in [
            item("Delete", "delete", vec![]),
            item("Print", "Print", vec![]),
            item("New", "", vec![item("Folder", "NewFolder", vec![])]),
            item("Open with", "", vec![item("Choose", "openas", vec![])]),
            item("Send to", "", vec![item("Documents", "", vec![]), item("Mail", "", vec![])]),
        ] {
            assert!(new.keeps(&own), "{}", own.label);
        }
    }

    /// A second right click while a menu is built or open opened one inside the other, and the first one's submenus came up empty.
    #[test]
    fn one_classic_menu_at_a_time() {
        let first = Turn::take().unwrap();
        assert!(Turn::take().is_none(), "one is being built");
        let menu = first.clone().menu(Default::default());
        assert!(menu.may_open.unwrap()());
        Turn::give_up_waiting();
        assert!(Turn::take().is_none(), "one is open");
        menu.closed.unwrap()();
        let second = Turn::take().expect("the first is closed, though its command may still run");
        Turn::give_up_waiting();
        let third = Turn::take().unwrap();
        assert!(!second.menu(Default::default()).may_open.unwrap()(), "given up, it does not open after the third");
        drop(third);
        assert!(Turn::take().is_some(), "one that ended without a menu holds nobody");
    }

    /// The selection is a set: in another order it is the same one, and the row chosen for it runs.
    #[test]
    fn the_same_selection_in_another_order_is_the_same() {
        let of = |names: &[&str], dir: &str| (names.iter().map(std::path::PathBuf::from).collect(), std::path::PathBuf::from(dir));
        let same = crate::ctx_menu::same_subject;
        assert!(same(&of(&["a", "b"], "d"), &of(&["b", "a"], "d")));
        assert!(!same(&of(&["a", "b"], "d"), &of(&["a", "c"], "d")) && !same(&of(&["a", "b"], "d"), &of(&["a"], "d")) && !same(&of(&["a"], "d"), &of(&["a"], "e")));
    }

    /// A row of ours, a rename and a new item go on in our window, which has to come back to the front for them.
    #[test]
    fn what_goes_on_in_our_window_brings_it_back() {
        assert!([MenuOutcome::Rename, MenuOutcome::NewFolder, MenuOutcome::NewFile("a.txt".into()), MenuOutcome::Custom(1)].iter().all(in_our_window));
        assert!(!in_our_window(&MenuOutcome::Dismissed) && !in_our_window(&MenuOutcome::Invoked("open".into())));
    }

    /// A menu holds premultiplied pixels; a picture handed over as it is shows a bright rim.
    #[test]
    fn a_picture_is_made_for_a_menu() {
        let red = crate::image_cache::to_render_image(&rf_win::thumbs::Bgra { width: 32, height: 32, data: [0, 0, 200, 128].repeat(32 * 32) }).unwrap();
        let made = picture(&MenuIcon::Image(red), 16).unwrap();
        assert_eq!((made.width, made.height, &made.bgra[..4]), (16, 16, &[0, 0, 100, 128][..]));
        assert!(picture(&MenuIcon::Lucide(L::Trash), 16).is_none());
    }
}
