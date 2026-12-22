//! The keyboard in the Dock (SPEC-0004). The islands are never activated, so a key reaches them only after Win+T
//! (`shell/keylayer.rs`, [`focus_dock`]): the island with the item takes the foreground and a ring marks the item. The arrows along the
//! dock's edge, Tab, Home and End walk the items of the three islands in the order they are drawn, on the monitor the pointer was on.
//!
//! ONE WALK. [`Keys`] is the only owner of where the keyboard is; the islands ask it what to mark ([`here`]) and hand it the keys
//! ([`root`]). The ring is on an item by its identity ([`Stop`]), not by its place: one that comes or goes moves the ring along, and
//! Enter always reaches the item the ring shows.
//!
//! OPENING. Enter and the Menu key first give the keyboard back to the window that had it, then do what a click does. The panels, the
//! menus and the input-language buttons all work on "the window in front", which must be the user's program and not an island.
//!
//! NOTHING IS STOLEN. The foreground is taken only here and only for a walk the user began. The walk ends, and leaves the foreground
//! where it is, when another window comes in front, for a full-screen program, and when the dock has nothing to walk any more.

use std::time::{Duration, Instant};

use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rf_win::dock::Place;
use rf_win::dock::panel as geo;
use rf_win::dock::status_order::Status;
use rf_win::dock::tray_strip::{self as ts, NavKey};

use super::host::{self, Kind, MonId};
use super::tray_source::IconKey;
use crate::t;

/// How often a walk looks at the foreground and at the items.
const LOOK_EVERY: Duration = Duration::from_millis(100);
/// How often the hand-back of the keyboard looks at the key that asked for it and at the window in front, and how many times at each.
const HAND_BACK_EVERY: Duration = Duration::from_millis(10);
const KEY_UP_LOOKS: usize = 100;
const HAND_BACK_LOOKS: usize = 15;

/// An item the keyboard can stand on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stop {
    Start,
    Search,
    /// A launcher of the left island, by its app's key.
    Launcher(String),
    /// An app of the middle island, by its key.
    App(String),
    Place(Place),
    Tray(IconKey),
    Chevron,
    Status(Status),
    Clock,
    Bell,
    ShowDesktop,
}

impl Stop {
    /// The island the item is in.
    fn kind(&self) -> Kind {
        match self {
            Stop::Start | Stop::Search | Stop::Launcher(_) => Kind::Left,
            Stop::App(_) | Stop::Place(_) => Kind::Middle,
            Stop::Tray(_) | Stop::Chevron | Stop::Status(_) | Stop::Clock | Stop::Bell | Stop::ShowDesktop => Kind::Right,
        }
    }
}

struct Walk {
    mon: MonId,
    /// The item the ring is on, and its place among the items when they were last looked at.
    on: Stop,
    at: usize,
    /// The window that had the keyboard before (0: none).
    previous: isize,
    /// The focus of the islands' windows while the walk is on.
    focus: FocusHandle,
    began: Instant,
    /// An island has been the window in front since the walk began.
    been_front: bool,
    _watch: Task<()>,
}

/// The walk that is on, if any.
#[derive(Default)]
struct Keys(Option<Walk>);

impl Global for Keys {}

fn walk(cx: &App) -> Option<&Walk> {
    cx.try_global::<Keys>()?.0.as_ref()
}

fn walk_mut(cx: &mut App) -> Option<&mut Walk> {
    cx.has_global::<Keys>().then(|| cx.global_mut::<Keys>().0.as_mut()).flatten()
}

/// The keyboard is in the dock.
pub fn is_on(cx: &App) -> bool {
    walk(cx).is_some()
}

/// The item the ring is on, when it is on this monitor's dock.
pub fn here(mon: MonId, cx: &App) -> Option<Stop> {
    walk(cx).filter(|w| w.mon == mon).map(|w| w.on.clone())
}

// ---------------------------------------------------------------- the rules

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Go {
    Next,
    Back,
    First,
    Last,
    Open,
    Menu,
    Leave,
}

/// What a key does. The arrows across the dock's edge do nothing.
fn go_of(key: NavKey, vertical: bool) -> Option<Go> {
    Some(match key {
        NavKey::Right if !vertical => Go::Next,
        NavKey::Left if !vertical => Go::Back,
        NavKey::Down if vertical => Go::Next,
        NavKey::Up if vertical => Go::Back,
        NavKey::Left | NavKey::Right | NavKey::Up | NavKey::Down => return None,
        NavKey::Tab => Go::Next,
        NavKey::ShiftTab => Go::Back,
        NavKey::Home => Go::First,
        NavKey::End => Go::Last,
        NavKey::Activate => Go::Open,
        NavKey::Menu => Go::Menu,
        NavKey::Escape => Go::Leave,
    })
}

/// The place after a move from `at` among `count` items (at least one); the ends join.
fn step(at: usize, count: usize, go: Go) -> usize {
    match go {
        Go::Next => (at + 1) % count,
        Go::Back => (at + count - 1) % count,
        Go::First => 0,
        Go::Last => count - 1,
        Go::Open | Go::Menu | Go::Leave => at,
    }
}

/// Where the ring is among the items as they are now: on its item, or, when that is gone, at the nearest place. `None`: no items.
fn settle<S: PartialEq>(stops: &[S], at: usize, on: &S) -> Option<usize> {
    if stops.get(at) == Some(on) {
        return Some(at);
    }
    stops.iter().position(|s| s == on).or_else(|| stops.len().checked_sub(1).map(|last| at.min(last)))
}

// ---------------------------------------------------------------- the walk

/// The items of this monitor's dock, in the order they are drawn.
fn stops(mon: MonId, cx: &App) -> Vec<Stop> {
    let mut all = host::left_island_on(mon, cx).map(|i| i.read(cx).key_stops(cx)).unwrap_or_default();
    all.extend(host::middle_island_on(mon, cx).map(|i| i.read(cx).key_stops()).unwrap_or_default());
    all.extend(host::right_island_on(mon, cx).map(|i| i.read(cx).key_stops(cx)).unwrap_or_default());
    all
}

/// Puts the keyboard on the first app of the dock on the pointer's monitor (its first item when it shows no app), or on the next item
/// when it is in the dock already, as Windows' taskbar does. False: there is nothing to focus, a full-screen program is in front, or a
/// panel or menu of the dock is open and has the keyboard.
pub fn focus_dock(cx: &mut App) -> bool {
    if is_on(cx) {
        go(Go::Next, cx);
        return true;
    }
    let mon = host::monitor_at_pointer(cx);
    let stops = stops(mon, cx);
    let at = stops.iter().position(|s| matches!(s, Stop::App(_))).unwrap_or(0);
    begin(mon, &stops, at, cx)
}

/// Puts the keyboard on the first tray icon (the made-up tray source tries the walk with it).
pub fn focus_tray(cx: &mut App) -> bool {
    let stops = stops(MonId::HOME, cx);
    let at = stops.iter().position(|s| matches!(s, Stop::Tray(_) | Stop::Chevron));
    at.is_some_and(|at| !is_on(cx) && begin(MonId::HOME, &stops, at, cx))
}

fn begin(mon: MonId, stops: &[Stop], at: usize, cx: &mut App) -> bool {
    let Some(on) = stops.get(at).cloned() else { return false };
    let popup = super::panel::is_open(cx) || super::app_menu::is_open(cx) || super::island_menu::is_open(cx) || super::sys_menu::is_open(cx);
    if popup || host::is_fullscreen_on(mon, cx) {
        return false;
    }
    let front = rf_win::dock::foreground_root();
    let previous = if host::is_island_window(front, cx) { 0 } else { front };
    host::set_active(mon, cx);
    host::bring_up(mon, cx);
    let watch = cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(LOOK_EVERY).await;
            if !cx.update(look) {
                break;
            }
        }
    });
    let focus = cx.focus_handle();
    cx.set_global(Keys(Some(Walk { mon, on, at, previous, focus, began: Instant::now(), been_front: false, _watch: watch })));
    changed(mon, cx);
    take_foreground(cx);
    true
}

/// The island with the ring takes the foreground and its window the walk's focus. From a task: Windows answers with messages that the
/// toolkit answers by updating the app.
fn take_foreground(cx: &mut App) {
    let Some(w) = walk(cx) else { return };
    let Some((handle, hwnd)) = host::island_window_on(w.mon, w.on.kind(), cx) else { return };
    let focus = w.focus.clone();
    cx.spawn(async move |cx| {
        // (left again before this ran)
        if !cx.update(|cx| walk(cx).is_some_and(|w| w.focus == focus)) {
            return;
        }
        if rf_win::dock::foreground_root() != hwnd && !ts::take_keyboard(hwnd) {
            log::info!("dock: Windows did not give an island the keyboard");
        }
        cx.update(|cx| {
            let _ = handle.update(cx, |_, window, cx| window.focus(&focus, cx));
        });
    })
    .detach();
}

/// One look of the walk at the foreground and at the items. False: the walk is over.
fn look(cx: &mut App) -> bool {
    let Some(w) = walk(cx) else { return false };
    let (mon, at, on) = (w.mon, w.at, w.on.clone());
    let front = rf_win::dock::foreground_root();
    let ours = host::is_island_window(front, cx);
    // (an island in front is the walk's, whichever of the three it is: the ring may just have moved on to the next one)
    let island = if ours { front } else { host::island_window_on(mon, on.kind(), cx).map_or(0, |(_, hwnd)| hwnd) };
    if host::is_fullscreen_on(mon, cx) || geo::lost_foreground(island, front, w.been_front, w.began.elapsed().as_millis() as u64) {
        end(cx);
        return false;
    }
    let stops = stops(mon, cx);
    let Some(now) = settle(&stops, at, &on) else {
        leave(cx);
        return false;
    };
    if let Some(w) = walk_mut(cx) {
        w.been_front |= ours;
    }
    if now != at || stops[now] != on {
        put(now, stops[now].clone(), cx);
    }
    true
}

/// The ring goes to this item.
fn put(at: usize, on: Stop, cx: &mut App) {
    let Some(w) = walk_mut(cx) else { return };
    (w.at, w.on) = (at, on);
    let mon = w.mon;
    changed(mon, cx);
    take_foreground(cx);
}

/// The walk began, moved or ended: the islands draw it, and no tip opens over it.
fn changed(mon: MonId, cx: &mut App) {
    if let Some(i) = host::left_island_on(mon, cx) {
        i.update(cx, |_, cx| cx.notify());
    }
    if let Some(i) = host::middle_island_on(mon, cx) {
        i.update(cx, |_, cx| cx.notify());
    }
    if let Some(i) = host::right_island_on(mon, cx) {
        i.update(cx, |_, cx| cx.notify());
    }
    super::tray_strip::sync_tip_block(cx);
}

/// The walk is over; the foreground is left as it is.
fn end(cx: &mut App) -> Option<Walk> {
    let w = cx.has_global::<Keys>().then(|| cx.global_mut::<Keys>().0.take()).flatten()?;
    changed(w.mon, cx);
    Some(w)
}

/// The walk is over and the keyboard goes back to the window that had it, unless somebody else has it by now. Returns the dock's monitor
/// once that window is in front (or after a moment, when it does not come). The key that ended the walk is waited for first: its repeats
/// and its release belong to the dock, and in the user's program they would type a line or open that program's own menu.
async fn hand_back(cx: &mut AsyncApp) -> Option<MonId> {
    let Walk { mon, previous, .. } = cx.update(end)?;
    for _ in 0..KEY_UP_LOOKS {
        if !rf_win::dock::dragkeys::walk_ending_key_down() {
            break;
        }
        cx.background_executor().timer(HAND_BACK_EVERY).await;
    }
    let front = rf_win::dock::foreground_root();
    let front = if cx.update(|cx| host::is_island_window(front, cx)) { 0 } else { front };
    if let Some(window) = geo::restore_to(previous, front, 0, geo::exists(previous)) {
        geo::give_back(window);
        for _ in 0..HAND_BACK_LOOKS {
            if rf_win::dock::foreground_root() == window {
                break;
            }
            cx.background_executor().timer(HAND_BACK_EVERY).await;
        }
    }
    Some(mon)
}

/// Escape: the keyboard goes back to the window that had it.
fn leave(cx: &mut App) {
    cx.spawn(async move |cx| {
        hand_back(cx).await;
    })
    .detach();
}

/// Enter or the Menu key on this item (see OPENING at the top).
fn open(on: Stop, menu: bool, cx: &mut App) {
    cx.spawn(async move |cx| {
        let Some(mon) = hand_back(cx).await else { return };
        cx.update(|cx| match on.kind() {
            Kind::Left => super::left::key_press(mon, &on, menu, cx),
            Kind::Middle => {
                if let Some(i) = host::middle_island_on(mon, cx) {
                    i.update(cx, |i, cx| i.key_press(&on, menu, cx));
                }
            }
            Kind::Right => super::right::key_press(mon, &on, menu, cx),
        });
    })
    .detach();
}

fn go(go: Go, cx: &mut App) {
    let Some(w) = walk(cx) else { return };
    let (mon, at, on) = (w.mon, w.at, w.on.clone());
    let stops = stops(mon, cx);
    let Some(at) = settle(&stops, at, &on) else { return leave(cx) };
    match go {
        Go::Leave => leave(cx),
        // (its item has just gone: the ring moves on first, and the next press is for what it shows then)
        Go::Open | Go::Menu if stops[at] != on => put(at, stops[at].clone(), cx),
        // (the apps' menus are switched off in Settings)
        Go::Menu if on.kind() == Kind::Middle && !cx.global::<crate::settings::Settings>().dock_app_menu => {}
        Go::Open | Go::Menu => open(on, go == Go::Menu, cx),
        Go::Next | Go::Back | Go::First | Go::Last => {
            let to = step(at, stops.len(), go);
            put(to, stops[to].clone(), cx);
        }
    }
}

// ---------------------------------------------------------------- what the islands draw

/// An island's root: it takes the walk's keys, and assistive technology is told what it is.
pub fn root(island: Div, mon: MonId, cx: &App) -> Stateful<Div> {
    let focus = walk(cx).filter(|w| w.mon == mon).map(|w| w.focus.clone());
    island.id("dock-island").role(Role::Toolbar).aria_label(t!("Dock")).when_some(focus, |d, focus| {
        d.track_focus(&focus).on_key_down(|ev, _, cx| {
            let m = ev.keystroke.modifiers;
            let what = ts::nav_key(&ev.keystroke.key, m.shift, m.control, m.alt).and_then(|key| go_of(key, host::vertical(cx)));
            if let Some(what) = what {
                cx.stop_propagation();
                go(what, cx);
            }
        })
    })
}

/// An item of an island: a button with a name, and with the ring in the accent colour when the keyboard is `on` it. The ring is inside
/// the item's own box, because the window shows nothing outside the glass and the icons; `el` must be positioned (relative or absolute).
pub fn item(el: Stateful<Div>, name: impl Into<SharedString>, on: bool, radius: Pixels, cx: &App) -> Stateful<Div> {
    el.role(Role::Button).aria_label(name).when(on, |d| {
        let accent = gpui_kit::rgb(cx.try_global::<super::look::Env>().map_or(0x0078D4, |e| e.accent));
        d.aria_active_descendant().child(div().absolute().inset_0().rounded(radius).border_2().border_color(accent))
    })
}

#[cfg(test)]
mod tests {
    // (not `super::*`: that would bring in the toolkit's own `test` attribute, which shadows the standard one)
    use super::{Go, NavKey, go_of, settle, step};

    #[test]
    fn the_arrows_follow_the_docks_axis() {
        for (key, bottom, side) in [
            (NavKey::Right, Some(Go::Next), None),
            (NavKey::Left, Some(Go::Back), None),
            (NavKey::Down, None, Some(Go::Next)),
            (NavKey::Up, None, Some(Go::Back)),
            (NavKey::Tab, Some(Go::Next), Some(Go::Next)),
            (NavKey::ShiftTab, Some(Go::Back), Some(Go::Back)),
            (NavKey::Home, Some(Go::First), Some(Go::First)),
            (NavKey::End, Some(Go::Last), Some(Go::Last)),
            (NavKey::Activate, Some(Go::Open), Some(Go::Open)),
            (NavKey::Menu, Some(Go::Menu), Some(Go::Menu)),
            (NavKey::Escape, Some(Go::Leave), Some(Go::Leave)),
        ] {
            assert_eq!((go_of(key, false), go_of(key, true)), (bottom, side), "{key:?}");
        }
        // three items, and the ends join
        assert_eq!([0, 1, 2].map(|at| step(at, 3, Go::Next)), [1, 2, 0]);
        assert_eq!([0, 1, 2].map(|at| step(at, 3, Go::Back)), [2, 0, 1]);
        assert_eq!((step(1, 3, Go::First), step(1, 3, Go::Last)), (0, 2));
    }

    #[test]
    fn the_ring_stays_on_its_item() {
        assert_eq!(settle(&["a", "b", "c"], 1, &"b"), Some(1));
        assert_eq!(settle(&["new", "a", "b", "c"], 1, &"b"), Some(2), "one came before it");
        assert_eq!(settle(&["b", "c"], 1, &"b"), Some(0), "one before it went");
        assert_eq!(settle(&["a", "c"], 1, &"b"), Some(1), "it went: the nearest place");
        assert_eq!(settle(&["a"], 2, &"c"), Some(0), "it was the last one");
        assert_eq!(settle(&["b", "b"], 1, &"b"), Some(1), "of two that look the same, the one the ring is on");
        assert_eq!(settle(&[], 0, &"a"), None, "nothing left to be on");
    }
}
