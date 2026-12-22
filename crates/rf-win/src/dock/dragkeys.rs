//! Questions the dock asks of the keyboard: is Escape down, while an icon is dragged (the dock's windows are not activated for that, so
//! no key event reaches them), and is a key still held that ended the keyboard's walk through the dock. Nothing is sent or hooked, only
//! read.

use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VIRTUAL_KEY, VK_APPS, VK_ESCAPE, VK_F10, VK_RETURN, VK_SPACE};

fn down(key: VIRTUAL_KEY) -> bool {
    (unsafe { GetAsyncKeyState(key.0 as i32) } as u16 & 0x8000) != 0
}

/// Whether Escape is held down at this moment.
pub fn escape_down() -> bool {
    down(VK_ESCAPE)
}

/// Whether one of the keys that end the keyboard's walk (Enter, Space, the Menu key, F10, Escape) is held down at this moment: its
/// repeats and its release would go to the window the keyboard is given back to.
pub fn walk_ending_key_down() -> bool {
    [VK_RETURN, VK_SPACE, VK_APPS, VK_F10, VK_ESCAPE].into_iter().any(down)
}
