//! The veil between the glass and a text: how strong it has to be for the text to read whatever the picture behind is.
//!
//! The wash the user chose ("surface") is right over calm pictures. Over a bright page the dark theme's text had 2 to 3.7 : 1 on it, and
//! with little tint the light theme's was no better over a dark one. The engine says how bright the picture is
//! (`rf_win::glass::backdrop_luma`) and what the glass makes of it (`graded`); the veil is the user's wash, or as much more as the text
//! needs, and no more. The window keeps its theme: turning it light over a light page, as an island of the Dock does, would change every
//! colour in it.
//!
//! The brightness is a mean, so a white patch in a dark picture can still lie under a word. Everything here is pure: colours,
//! brightness and time are arguments. The windows' measurements are kept in `glass`.

use std::time::{Duration, Instant};

use gpui_kit::{Hsla, Rgba};

use crate::theme::{Palette, contrast_ratio};

/// What a text needs against its ground (WCAG 2.2, 1.4.3).
pub const READABLE: f32 = 4.5;

/// The least alpha of `veil` over `under`, from `wash` up, that lets every one of `texts` read, on the veil alone and with `mark` (the
/// fill of a highlighted row) on it. A theme folder whose colours do not reach [`READABLE`] on the opaque veil either is asked for
/// nearly what they do reach: a veil cannot give more, and the glass must not end up opaque for it.
fn alpha(under: Rgba, veil: Hsla, wash: f32, mark: Hsla, texts: [Hsla; 2]) -> f32 {
    let on = |a: f32| {
        let ground = under.blend(veil.alpha(a).into());
        [ground, ground.blend(mark.into())].map(|g| texts.map(|t| contrast_ratio(g.blend(t.into()), g)))
    };
    let wanted = on(1.0).map(|row| row.map(|best| READABLE.min(best * 0.95)));
    let reads = |a: f32| on(a).iter().flatten().zip(wanted.iter().flatten()).all(|(got, want)| got >= want);
    if reads(wash) {
        return wash;
    }
    let (mut low, mut high) = (wash, 1.0);
    for _ in 0..10 {
        let middle = (low + high) / 2.0;
        if reads(middle) { high = middle } else { low = middle }
    }
    high
}

/// The alphas of a window's ground, of the content on it and of a bar on it, over a glass that shows `under`: `washes` (what the user's
/// setting gives, in this order) where the text reads on them, more where it does not. The sidebar and the tabs stand on the ground
/// itself; the content's rows can be selected.
pub fn window(p: &Palette, under: Rgba, washes: [f32; 3]) -> [f32; 3] {
    let texts = [p.text, p.text_secondary];
    let none = gpui_kit::transparent_black();
    let ground = alpha(under, p.window_bg, washes[0], none, texts);
    let on = under.blend(p.window_bg.alpha(ground).into());
    [ground, alpha(on, p.content_bg, washes[1], p.selection, texts), alpha(on, p.card_bg, washes[2], none, texts)]
}

/// The fill of a popup over a glass that shows `under`: `wash`, dense enough for a row of it that is highlighted too.
pub fn popup(p: &Palette, under: Rgba, wash: Hsla) -> Hsla {
    wash.alpha(alpha(under, wash, wash.a, crate::liquid::highlight_fill(p.dark), [p.text, p.text_secondary]))
}

/// A change of brightness up to this much moves nothing. The veil is made for the far end of the band ([`Backdrop::worst`]), so the
/// text reads all through it.
const BAND: f32 = 0.05;
/// How long the veil takes to follow a larger change.
const EASE: Duration = Duration::from_millis(300);

/// The brightness behind one window as its veil follows it: held inside [`BAND`], eased over [`EASE`] beyond it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Backdrop {
    from: f32,
    to: f32,
    since: Instant,
    /// What the last [`look`](Self::look) gave: the window was drawn for this.
    drawn: f32,
}

impl Backdrop {
    /// The first measurement: the veil is made for it at once, there is nothing to ease from.
    pub fn new(luma: f32, now: Instant) -> Backdrop {
        Backdrop { from: luma, to: luma, since: now, drawn: luma }
    }

    /// The brightness the veil is made for at `now`.
    pub fn at(&self, now: Instant) -> f32 {
        let t = now.saturating_duration_since(self.since).as_secs_f32() / EASE.as_secs_f32();
        self.from + (self.to - self.from) * crate::liquid::ease_out(t)
    }

    /// [`at`](Self::at), at the end of the band that is worse for the theme's text: brighter for light text, darker for dark text.
    pub fn worst(&self, dark: bool, now: Instant) -> f32 {
        (self.at(now) + if dark { BAND } else { -BAND }).clamp(0.0, 1.0)
    }

    /// Whether the veil is still on its way.
    pub fn moving(&self, now: Instant) -> bool {
        self.from != self.to && now.saturating_duration_since(self.since) < EASE
    }

    /// Takes a new measurement; true when the window has to be drawn again.
    pub fn look(&mut self, luma: f32, now: Instant, animate: bool) -> bool {
        if (luma - self.to).abs() > BAND {
            self.from = if animate { self.at(now) } else { luma };
            self.to = luma;
            self.since = now;
        }
        let at = self.at(now);
        std::mem::replace(&mut self.drawn, at) != at
    }
}

// (Windows: the glass is there only)
#[cfg(all(test, windows))]
mod tests {
    use super::{BAND, Backdrop, EASE, READABLE, popup, window};
    use crate::glass_watch::panel_fill;
    use crate::theme::{Palette, contrast_ratio, glass_bar_wash, glass_washes};
    use gpui_kit::{Hsla, Rgba, hsla};
    use std::time::{Duration, Instant};

    /// The contrast of the fainter of the two texts on `ground`.
    fn worst_text(p: &Palette, ground: Rgba) -> f32 {
        let on = |t: Hsla| contrast_ratio(ground.blend(t.into()), ground);
        on(p.text).min(on(p.text_secondary))
    }

    fn washes(dark: bool, surface: u8) -> [f32; 3] {
        let (ground, content) = glass_washes(dark, surface);
        [ground, content, glass_bar_wash(surface)]
    }

    /// The numbers of the shipped look: 2.1 on the sidebar and 2.8 on the files of a dark window over a white page before.
    #[test]
    fn a_text_reads_over_every_brightness_and_a_calm_picture_changes_nothing() {
        for p in [Palette::light(), Palette::dark()] {
            for surface in [0, 50, 100] {
                let washes = washes(p.dark, surface);
                let wash = panel_fill(p.dark, false);
                for step in 0..=20 {
                    let [r, g, b] = rf_win::glass::graded(p.dark, step as f32 / 20.);
                    let under = Rgba { r, g, b, a: 1. };
                    let [ground, content, bar] = window(&p, under, washes);
                    let on = under.blend(p.window_bg.alpha(ground).into());
                    let files = on.blend(p.content_bg.alpha(content).into());
                    let menu = popup(&p, under, wash);
                    let menu_ground = under.blend(menu.into());
                    for (what, shown) in [
                        ("ground", on),
                        ("content", files),
                        ("selected row", files.blend(p.selection.into())),
                        ("bar", on.blend(p.card_bg.alpha(bar).into())),
                        ("popup", menu_ground),
                        ("highlighted row", menu_ground.blend(crate::liquid::highlight_fill(p.dark).into())),
                    ] {
                        let got = worst_text(&p, shown);
                        assert!(got >= READABLE - 0.01, "dark={} surface={surface} brightness={step}/20: {got:.2} on the {what}", p.dark);
                    }
                    assert!(ground >= washes[0] && content >= washes[1] && bar >= washes[2] && menu.a >= wash.a, "never under the user's wash");
                    assert!(ground < 0.7 && menu.a < 0.7, "still glass: {ground} {}", menu.a);
                }
                // the picture the theme is made for
                let [r, g, b] = rf_win::glass::graded(p.dark, if p.dark { 0.2 } else { 0.8 });
                let calm = Rgba { r, g, b, a: 1. };
                assert_eq!(popup(&p, calm, wash), wash);
                if surface == 50 {
                    assert_eq!(window(&p, calm, washes), washes);
                }
            }
        }
    }

    #[test]
    fn a_theme_whose_text_is_faint_everywhere_keeps_its_glass() {
        let faint = Palette { text_secondary: hsla(0., 0., 1., 0.35), ..Palette::dark() };
        let [ground, ..] = window(&faint, Rgba { r: 0.8, g: 0.8, b: 0.8, a: 1. }, washes(true, 50));
        assert!(ground < 0.98, "{ground}");
    }

    #[test]
    fn a_wandering_brightness_moves_nothing_and_a_new_page_is_followed_without_a_jump() {
        let t0 = Instant::now();
        let ms = |n| t0 + Duration::from_millis(n);
        let mut b = Backdrop::new(0.5, t0);
        for (i, luma) in [0.52, 0.46, 0.549, 0.451].into_iter().enumerate() {
            assert!(!b.look(luma, ms(500 * i as u64), true), "{luma}");
            assert!((b.worst(true, t0) >= luma) && (b.worst(false, t0) <= luma), "the veil is made for {luma} too");
        }
        // a bright page: from where it is, to the end, and then quiet
        assert!(!b.look(0.9, ms(3000), true), "the ease starts where the veil was");
        assert!(b.moving(ms(3001)));
        assert!(b.look(0.9, ms(3100), true));
        assert!(b.at(ms(3100)) > 0.5 && b.at(ms(3100)) < 0.9);
        assert!(b.look(0.9, ms(3000) + EASE, true), "the last step is drawn too");
        assert_eq!(b.at(ms(3000) + EASE), 0.9);
        assert!(!b.moving(ms(3000) + EASE) && !b.look(0.9 - BAND / 2., ms(4000), true));
        // animations off: at once
        assert!(b.look(0.1, ms(5000), false));
        assert!(b.at(ms(5000)) == 0.1 && !b.moving(ms(5000)));
    }
}
