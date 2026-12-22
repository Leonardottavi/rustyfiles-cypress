//! Read-only Windows system parameters the UI follows.

use std::sync::atomic::{AtomicU16, Ordering};

use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::Graphics::Gdi::{COLOR_GRAYTEXT, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT, COLOR_WINDOW, COLOR_WINDOWTEXT, ClientToScreen, GetSysColor, SYS_COLOR_INDEX};
use windows::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
use windows::Win32::UI::WindowsAndMessaging::{SPI_GETCLIENTAREAANIMATION, SPI_GETHIGHCONTRAST, SPI_GETSNAPTODEFBUTTON, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SetCursorPos, SystemParametersInfoW};

/// Windows' "Animation effects" (Settings → Accessibility → Visual effects). True when it can't
/// be read (the Windows default).
pub fn client_area_animation() -> bool {
    // a Win32 BOOL
    let mut on: i32 = 1;
    unsafe {
        if SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut on as *mut i32 as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)).is_err() {
            return true;
        }
    }
    on != 0
}

/// Windows' "Snap To" (Mouse settings → Pointer Options: "Automatically move pointer to the default button in a dialog box"). False
/// when it can't be read (the Windows default).
pub fn snap_to_default_button() -> bool {
    let mut on: i32 = 0;
    unsafe {
        if SystemParametersInfoW(SPI_GETSNAPTODEFBUTTON, 0, Some(&mut on as *mut i32 as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)).is_err() {
            return false;
        }
    }
    on != 0
}

/// The colours of a Windows contrast theme (Settings → Accessibility → Contrast themes), as 0xRRGGBB.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContrastColors {
    pub window: u32,
    pub text: u32,
    pub disabled_text: u32,
    pub highlight: u32,
    pub highlight_text: u32,
}

/// The current-user keys that change when a contrast theme is switched or edited, and when "Text size" is moved.
pub const CONTRAST_KEYS: [&str; 2] = [r"Control Panel\Accessibility\HighContrast", r"Control Panel\Colors"];
pub const TEXT_SCALE_KEY: &str = r"Software\Microsoft\Accessibility";

/// A Win32 `COLORREF` (0x00BBGGRR) as 0xRRGGBB.
fn rgb_of(colorref: u32) -> u32 {
    (colorref & 0xFF) << 16 | (colorref & 0xFF00) | (colorref >> 16) & 0xFF
}

/// The colours of the contrast theme that is on; `None` when none is (or it can't be read).
pub fn contrast_colors() -> Option<ContrastColors> {
    let mut hc = HIGHCONTRASTW { cbSize: std::mem::size_of::<HIGHCONTRASTW>() as u32, ..Default::default() };
    unsafe { SystemParametersInfoW(SPI_GETHIGHCONTRAST, hc.cbSize, Some(&mut hc as *mut HIGHCONTRASTW as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) }.ok()?;
    if !hc.dwFlags.contains(HCF_HIGHCONTRASTON) {
        return None;
    }
    let color = |ix: SYS_COLOR_INDEX| rgb_of(unsafe { GetSysColor(ix) });
    Some(ContrastColors {
        window: color(COLOR_WINDOW),
        text: color(COLOR_WINDOWTEXT),
        disabled_text: color(COLOR_GRAYTEXT),
        highlight: color(COLOR_HIGHLIGHT),
        highlight_text: color(COLOR_HIGHLIGHTTEXT),
    })
}

/// Windows' "Text size" (Settings → Accessibility → Text size) in percent, as last read ([`reread_text_scale`]).
static TEXT_SCALE: AtomicU16 = AtomicU16::new(100);

/// What the registry's `TextScaleFactor` means: Windows offers 100 to 225, and a missing value is 100.
fn text_scale_percent(value: Option<u32>) -> u16 {
    value.map_or(100, |v| v.clamp(100, 225) as u16)
}

/// Reads Windows' "Text size" again; true when it is not the one [`text_scale`] gave.
pub fn reread_text_scale() -> bool {
    let now = text_scale_percent(windows_registry::CURRENT_USER.open(TEXT_SCALE_KEY).and_then(|k| k.get_u32("TextScaleFactor")).ok());
    TEXT_SCALE.swap(now, Ordering::Relaxed) != now
}

/// Windows' "Text size" as a factor of the usual (1.0 to 2.25). It reads nothing itself, so a window may ask while it draws.
pub fn text_scale() -> f32 {
    f32::from(TEXT_SCALE.load(Ordering::Relaxed)) / 100.0
}

/// Puts the pointer on a point of a window's client area (device px), as Windows' own dialogs do for "Snap To" (issue 148).
pub fn put_pointer_in(hwnd: isize, x: i32, y: i32) -> bool {
    let mut p = POINT { x, y };
    unsafe { ClientToScreen(HWND(hwnd as *mut _), &mut p).as_bool() && SetCursorPos(p.x, p.y).is_ok() }
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_animation_effects() {
        // whatever the machine says, the call must not fail or panic
        let _ = super::client_area_animation();
        let _ = super::snap_to_default_button();
        let _ = super::contrast_colors();
    }

    #[test]
    fn a_system_colour_keeps_its_red_and_blue_apart() {
        assert_eq!(super::rgb_of(0x00_11_22_33), 0x33_22_11);
    }

    #[test]
    fn text_size_is_the_usual_without_a_value_and_stays_in_windows_range() {
        for (value, percent) in [(None, 100), (Some(0), 100), (Some(150), 150), (Some(225), 225), (Some(100_000), 225)] {
            assert_eq!(super::text_scale_percent(value), percent, "{value:?}");
        }
    }
}
