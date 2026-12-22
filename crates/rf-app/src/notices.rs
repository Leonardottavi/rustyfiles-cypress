//! Notices: something rustyfiles turned on by itself, said once in a strip at the window's foot, with a button that turns it off again.
//!
//! WHY A STRIP AND NOT A WINDOWS NOTIFICATION. The first notices were Windows notifications (toasts). With rustyfiles as the shell
//! there is no Explorer, and Windows did not put the notification on screen: Windows took it, the notice was marked as shown, and
//! nobody saw it (tried here, and a user asked in Discord what the "speckles" in the address bar were). A strip in the window is seen
//! by whoever opens a window, in shell mode or beside Explorer, with "Do not disturb" on or not.
//!
//! One notice at a time, before any tip (`suggest`), and never hidden by "Önerileri gösterme": a notice tells what changed, it does
//! not suggest anything. Each one is answered once (either button) and does not come back, but for the two that tell of something
//! still amiss (the old helper, the menu extensions left out): those are said again at the next start.

use std::sync::atomic::{AtomicBool, Ordering};

use gpui_kit::assets::IconName as L;
use gpui_kit::component::{Icon, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use parking_lot::Mutex;
use rf_win::shell_switch::FallbackReason;

use crate::settings::{self, Settings};
use crate::settings_nav::{Place, Sub};
use crate::t;
use crate::theme::{self, Palette};

/// A notice that waits to be seen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notice {
    /// The season's decorations are on (`seasonal`).
    Seasonal,
    /// An update turned running in the background on (`Settings::migrate`).
    Background,
    /// Live wallpaper support was turned on by itself because Wallpaper Engine or Lively runs (`shell::cover`).
    LiveWallpaper,
    /// The administrator helper set up for this user is older than this build and must be set up again (`admin_helper::OUTDATED`).
    /// Asked at every start until it is done or the switch is turned off: an old helper answers any program of the user.
    HelperUpdate,
    /// rustyfiles ended while other programs' menu extensions were asked, so the menus leave them out (`rf_win::menu_guard`). Said at
    /// every start until they are brought back.
    MenuExtensionsOff,
    /// The shell guard gave Explorer back (`rf_win::shell_switch::fallback_to_tell`).
    ShellFellBack(FallbackReason),
}

/// What waits because of the state the program found, not because of a setting.
#[derive(Clone, Copy, Default)]
pub struct Found {
    /// `admin_helper::OUTDATED`.
    pub helper_outdated: bool,
    pub menu_extensions_off: bool,
    pub shell_fell_back: Option<FallbackReason>,
}

/// "OK" on [`Notice::MenuExtensionsOff`]: not said again in this run.
static EXTENSIONS_READ: AtomicBool = AtomicBool::new(false);
/// The fall-back [`check`] found, until its notice is answered.
static FELL_BACK: Mutex<Option<FallbackReason>> = Mutex::new(None);

fn found() -> Found {
    Found {
        helper_outdated: crate::admin_helper::OUTDATED.load(Ordering::Relaxed),
        menu_extensions_off: rf_win::menu_guard::is_off() && !EXTENSIONS_READ.load(Ordering::Relaxed),
        shell_fell_back: *FELL_BACK.lock(),
    }
}

/// Looks, once at the start and off the interface's thread, for a run that ended inside a menu extension and for a fall-back of the
/// shell guard; the open windows are drawn again when there is something to say.
pub fn check(cx: &mut App) {
    let look = cx.background_spawn(async {
        rf_win::menu_guard::check();
        *FELL_BACK.lock() = rf_win::shell_switch::fallback_to_tell();
    });
    cx.spawn(async move |cx| {
        look.await;
        let found = found();
        if found.menu_extensions_off || found.shell_fell_back.is_some() {
            cx.update(|cx| cx.refresh_windows());
        }
    })
    .detach();
}

/// Whether the strip offers the season's decorations. Off since 2026-12-14: the decorations are off for everyone and only whoever
/// looks for them in Settings turns them on.
const OFFER_SEASONAL: bool = false;

/// The stamp of the season whose notice was answered (`Settings::seasonal_strip_seen`).
fn season_stamp() -> Option<String> {
    crate::seasonal::season_now().map(|s| format!("{}-{:02}-{:02}", s.first.0, s.first.1, s.first.2))
}

/// The notice that waits, if any.
pub fn due(s: &Settings, found: Found) -> Option<Notice> {
    if found.helper_outdated {
        return Some(Notice::HelperUpdate);
    }
    if found.menu_extensions_off {
        return Some(Notice::MenuExtensionsOff);
    }
    if let Some(reason) = found.shell_fell_back {
        return Some(Notice::ShellFellBack(reason));
    }
    if s.live_wallpaper_notice_due {
        return Some(Notice::LiveWallpaper);
    }
    if s.background_notice_due {
        return Some(Notice::Background);
    }
    // (the decorations are off by default: the strip offers them once a season)
    if OFFER_SEASONAL && !s.seasonal_decor && season_stamp().is_some_and(|stamp| s.seasonal_strip_seen != stamp) {
        return Some(Notice::Seasonal);
    }
    None
}

/// Why Explorer is the shell again, in a sentence or two.
fn fell_back_text(reason: FallbackReason) -> &'static str {
    match reason {
        FallbackReason::SafeMode => t!("Bu oturumda kabuk Explorer: Windows Güvenli Mod'da başladı. rustyfiles kabuğu bir sonraki normal oturumda geri gelir."),
        FallbackReason::UserSkip => t!("Bu oturumda kabuk Explorer: oturum açılırken Shift basılıydı. rustyfiles kabuğu bir sonraki oturumda geri gelir."),
        FallbackReason::Panic => t!("Explorer yeniden Windows kabuğu: rustyfiles kabuğu acil durum komutuyla kapatıldı."),
        FallbackReason::SelfTestFailed => t!("Explorer yeniden Windows kabuğu: rustyfiles kabuğu bu bilgisayarda başlatılamadı."),
        FallbackReason::UserExit => t!("Explorer yeniden Windows kabuğu: rustyfiles kabuğundan çıkıldı."),
        FallbackReason::Escape => t!("Explorer yeniden Windows kabuğu: rustyfiles kabuğu acil çıkış kısayoluyla kapatıldı."),
        FallbackReason::CrashLoop => t!("Explorer yeniden Windows kabuğu: rustyfiles kabuğu art arda beklenmedik biçimde kapandı."),
    }
}

impl Notice {
    /// Its icon, its text, and the label of its own button: the one that turns the thing off (for the seasonal offer and the menu
    /// extensions: on). Empty: it has none.
    fn texts(self) -> (L, &'static str, &'static str) {
        match self {
            Notice::HelperUpdate => (
                L::ShieldCheck,
                t!("Yönetici yardımcısı için bir güvenlik güncellemesi var. Güncellemek için Windows bir kez izin soracak."),
                t!("Yardımcıyı kapat"),
            ),
            Notice::MenuExtensionsOff => (
                L::Puzzle,
                t!("Diğer programlar sağ tık menüsüne komutlarını eklerken rustyfiles beklenmedik biçimde kapandı. Bu komutlar şimdilik gösterilmiyor."),
                t!("Geri getir"),
            ),
            Notice::ShellFellBack(reason) => (L::Monitor, fell_back_text(reason), ""),
            Notice::Seasonal => (L::Sparkles, t!("Yılbaşı süsleri hazır: Dock'ta kar, arama kutularında buz. Açmak ister misin?"), t!("Süsleri aç")),
            Notice::Background => (
                L::Zap,
                t!("rustyfiles artık pencere kapanınca arka planda hazır bekliyor, böylece klasörler birkaç kat hızlı açılıyor. Bildirim alanında simgesi durur."),
                t!("Arka planı kapat"),
            ),
            Notice::LiveWallpaper => (
                L::Layers,
                t!("Canlı duvar kâğıdı programı çalıştığı için canlı duvar kâğıdı desteği açıldı: duvar kâğıdı simgelerin arkasında görünür."),
                t!("Desteği kapat"),
            ),
        }
    }

    /// Where its switch is in Settings, when it has one.
    fn place(self) -> Option<Place> {
        Some(Place::sub(match self {
            Notice::Seasonal => Sub::GeneralSeasonal,
            Notice::Background => Sub::GeneralStartup,
            Notice::LiveWallpaper => Sub::Desktop,
            Notice::HelperUpdate => Sub::Admin,
            Notice::ShellFellBack(_) => Sub::Integration,
            Notice::MenuExtensionsOff => return None,
        }))
    }

    /// Answered: it does not come back. `off`: its own button was pressed (the thing it tells about is turned off; the seasonal
    /// decorations, which it offers, are turned on).
    fn answer(self, off: bool, s: &mut Settings) {
        match self {
            Notice::Seasonal => {
                if let Some(stamp) = season_stamp() {
                    s.seasonal_strip_seen = stamp;
                }
                if off {
                    s.seasonal_decor = true;
                }
            }
            Notice::Background => {
                s.background_notice_due = false;
                if off {
                    s.run_in_background = false;
                    // (the tip that offers it would ask again otherwise)
                    if !s.tips_done.iter().any(|t| t == "background") {
                        s.tips_done.push("background".into());
                    }
                }
            }
            Notice::LiveWallpaper => {
                s.live_wallpaper_notice_due = false;
                if off {
                    s.desktop_live_wallpaper = false;
                }
            }
            // (not settings: see `act_on_helper` and `answered`)
            Notice::HelperUpdate | Notice::MenuExtensionsOff | Notice::ShellFellBack(_) => {}
        }
    }
}

/// An answered notice: the settings' ones are written there, the others where their state is. `own`: its own button was pressed.
fn answered(notice: Notice, own: bool, cx: &mut App) {
    match notice {
        Notice::MenuExtensionsOff if own => {
            cx.spawn(async move |cx| {
                cx.background_spawn(async { rf_win::menu_guard::bring_back() }).await;
                cx.update(|cx| cx.refresh_windows());
            })
            .detach();
        }
        Notice::MenuExtensionsOff => {
            EXTENSIONS_READ.store(true, Ordering::Relaxed);
            cx.refresh_windows();
        }
        Notice::ShellFellBack(_) => {
            *FELL_BACK.lock() = None;
            cx.background_spawn(async { rf_win::shell_switch::fallback_told() }).detach();
            cx.refresh_windows();
        }
        _ => settings::update(cx, |s| notice.answer(own, s)),
    }
}

/// What a button of the helper's notice does: "Güncelle" sets the helper up again, its off button removes it (both through Windows'
/// prompt); it is not asked again in this run either way (a declined prompt asks at the next start).
fn act_on_helper(update: bool, cx: &mut App) {
    crate::admin_helper::OUTDATED.store(false, Ordering::Relaxed);
    if !crate::admin_helper::busy() {
        crate::admin_helper::toggle(update, cx);
    }
}

/// The notice's strip at the window's foot, when one waits.
pub fn strip(p: &Palette, cx: &mut App) -> Option<AnyElement> {
    let p = *p;
    let notice = due(cx.global::<Settings>(), found())?;
    let (icon, text, off_label) = notice.texts();
    if notice == Notice::HelperUpdate {
        return Some(
            h_flex()
                .flex_shrink_0()
                .px_3()
                .py_1()
                .gap_2()
                .items_center()
                .border_t_1()
                .border_color(p.divider)
                .text_xs()
                .text_color(p.text_secondary)
                .child(Icon::new(icon).size(px(12.)).text_color(p.accent))
                .child(div().flex_1().min_w_0().child(text))
                .child(notice_button("helper-update", t!("Güncelle"), true, p).on_click(|_, _, cx| act_on_helper(true, cx)))
                .child(notice_button("helper-off", off_label, false, p).on_click(|_, _, cx| act_on_helper(false, cx)))
                .into_any_element(),
        );
    }
    let button = move |id: &'static str, label: &'static str, accent: bool| notice_button(id, label, accent, p);
    // (these two offer something: their own button comes first and stands out)
    let offers = matches!(notice, Notice::Seasonal | Notice::MenuExtensionsOff);
    Some(
        h_flex()
            .flex_shrink_0()
            .px_3()
            .py_1()
            .gap_2()
            .items_center()
            .border_t_1()
            .border_color(p.divider)
            .text_xs()
            .text_color(p.text_secondary)
            .child(Icon::new(icon).size(px(12.)).text_color(p.accent))
            .child(div().flex_1().min_w_0().child(text))
            .when(offers, |d| d.child(button("notice-offer", off_label, true).on_click(move |_, _, cx| answered(notice, true, cx))))
            .child(button("notice-ok", t!("Tamam"), !offers).on_click(move |_, _, cx| answered(notice, false, cx)))
            .when_some(notice.place(), |d, place| {
                d.child(button("notice-settings", t!("Ayarlar"), false).on_click(move |_, _, cx| {
                    answered(notice, false, cx);
                    crate::settings_view::open_place(place, cx);
                }))
            })
            .when(!offers && !off_label.is_empty(), |d| d.child(button("notice-off", off_label, false).on_click(move |_, _, cx| answered(notice, true, cx))))
            .into_any_element(),
    )
}

/// A text button of a notice strip.
fn notice_button(id: &'static str, label: &'static str, accent: bool, p: Palette) -> Stateful<Div> {
    div()
        .id(id)
        .px_2()
        .py_0p5()
        .flex_shrink_0()
        .rounded(theme::RADIUS_SM)
        .cursor_pointer()
        .when(accent, |d| d.text_color(p.accent))
        .hover(|st| st.bg(p.hover))
        .child(label)
}

#[cfg(test)]
mod tests {
    use super::{Found, Notice, due};
    use crate::settings::Settings;

    #[test]
    fn a_notice_waits_until_it_is_answered_and_the_live_wallpaper_one_comes_first() {
        let mut s = Settings::default();
        // (the seasonal offer answered, whatever today is)
        s.seasonal_strip_seen = super::season_stamp().unwrap_or_default();
        assert_eq!(due(&s, Found::default()), None);
        s.background_notice_due = true;
        s.live_wallpaper_notice_due = true;
        assert_eq!(due(&s, Found::default()), Some(Notice::LiveWallpaper));
        Notice::LiveWallpaper.answer(true, &mut s);
        assert!(!s.desktop_live_wallpaper, "its off button turns the support off");
        assert_eq!(due(&s, Found::default()), Some(Notice::Background));
        Notice::Background.answer(false, &mut s);
        assert_eq!(due(&s, Found::default()), None);
        assert!(s.run_in_background, "Tamam keeps what was turned on");
    }

    #[test]
    fn turning_the_background_off_from_its_notice_settles_the_tip_too() {
        let mut s = Settings::default();
        s.background_notice_due = true;
        Notice::Background.answer(true, &mut s);
        assert!(!s.run_in_background);
        assert!(s.tips_done.iter().any(|t| t == "background"));
    }

    /// The decorations are off by default; while the strip offers them, it does so once a season, and its own button turns them on.
    #[test]
    fn the_seasonal_strip_offers_the_decorations_once() {
        let mut s = Settings::default();
        assert!(!s.seasonal_decor);
        if !super::OFFER_SEASONAL || super::season_stamp().is_none() {
            assert_eq!(due(&s, Found::default()), None, "no offer");
            return;
        }
        assert_eq!(due(&s, Found::default()), Some(Notice::Seasonal));
        Notice::Seasonal.answer(true, &mut s);
        assert!(s.seasonal_decor);
        assert_eq!(due(&s, Found::default()), None);
        let mut s = Settings::default();
        Notice::Seasonal.answer(false, &mut s);
        assert!(!s.seasonal_decor, "Tamam leaves them off");
        assert_eq!(due(&s, Found::default()), None);
    }

    #[test]
    fn an_outdated_helper_comes_before_every_other_notice() {
        let mut s = Settings::default();
        s.live_wallpaper_notice_due = true;
        assert_eq!(due(&s, Found { helper_outdated: true, ..Found::default() }), Some(Notice::HelperUpdate));
        assert_eq!(due(&s, Found::default()), Some(Notice::LiveWallpaper));
    }
}
