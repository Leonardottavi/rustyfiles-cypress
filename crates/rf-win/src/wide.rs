use std::ffi::OsStr;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Component, Path, PathBuf};

/// NUL-terminated UTF-16.
pub fn wide(s: impl AsRef<OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain(std::iter::once(0)).collect()
}

/// [`wide`] for a name given to the shell (`SHParseDisplayName`, `SHCreateItemFromParsingName`): an FTP address with its backslashes
/// turned into slashes. `Path::join` puts a backslash before each name it adds, and the shell refuses `ftp://host:port\DCIM` with
/// "The parameter is incorrect" (0x80070057), so dragging, copying and the menu failed on FTP while the list worked (issue 223).
pub fn shell_name(s: impl AsRef<OsStr>) -> Vec<u16> {
    let mut w: Vec<u16> = s.as_ref().encode_wide().collect();
    let ftp: Vec<u16> = "ftp://".encode_utf16().collect();
    let is_ftp = w.len() > ftp.len() && w[..ftp.len()].iter().zip(&ftp).all(|(a, b)| char::from_u32(u32::from(*a)).is_some_and(|c| c.to_ascii_lowercase() as u32 == u32::from(*b)));
    if is_ftp {
        for c in w.iter_mut() {
            if *c == u16::from(b'\\') {
                *c = u16::from(b'/');
            }
        }
    }
    w.push(0);
    w
}

/// UTF-16 buffer (possibly NUL-terminated) → String.
pub fn from_wide(buf: &[u16]) -> String {
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..len])
}

/// Adds the `\\?\` prefix so paths longer than MAX_PATH work. With that prefix Windows
/// takes the path literally, so `/` separators are turned into backslashes first.
pub fn long_path(p: &Path) -> Vec<u16> {
    let s = p.as_os_str();
    let mut raw: Vec<u16> = s.encode_wide().collect();
    for c in raw.iter_mut() {
        if *c == u16::from(b'/') {
            *c = u16::from(b'\\');
        }
    }
    let has_prefix = raw.starts_with(&[b'\\' as u16, b'\\' as u16, b'?' as u16, b'\\' as u16]);
    let is_unc = raw.starts_with(&[b'\\' as u16, b'\\' as u16]);
    let mut out: Vec<u16> = Vec::with_capacity(raw.len() + 9);
    if !has_prefix {
        if is_unc {
            out.extend(r"\\?\UNC".encode_utf16());
            out.extend_from_slice(&raw[1..]); // keep one leading backslash
        } else {
            out.extend(r"\\?\".encode_utf16());
            out.extend_from_slice(&raw);
        }
    } else {
        out.extend_from_slice(&raw);
    }
    out.push(0);
    out
}

/// Whether Windows takes the path `p` for another item's: it drops a dot or a space at the end of a name in a plain path, so
/// `C:\x\a.txt.` means `C:\x\a.txt`. Such an item can exist all the same (made by its `\\?\` name, or by another system), and only
/// [`as_written`] reaches it. What the shell names itself (a phone's item) and a server's address are no paths on a disk. Reads no disk.
pub fn reads_as_another(p: &Path) -> bool {
    p.is_absolute() && p.components().any(|c| matches!(c, Component::Normal(n) if matches!(n.as_encoded_bytes().last(), Some(b'.' | b' '))))
}

/// An absolute path in the `\\?\` form ([`long_path`]), for a file call that must reach the very item ([`reads_as_another`]). `..` means
/// nothing in that form and is taken out by the names alone, as Windows does. A relative path stays as it is.
pub fn as_written(p: &Path) -> PathBuf {
    if !p.is_absolute() || matches!(p.components().next(), Some(Component::Prefix(x)) if x.kind().is_verbatim()) {
        return p.to_path_buf();
    }
    let mut out = PathBuf::new();
    for c in p.components() {
        if c == Component::ParentDir {
            out.pop();
        } else {
            out.push(c);
        }
    }
    let mut w = long_path(&out);
    w.pop(); // NUL
    std::ffi::OsString::from_wide(&w).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_windows_would_cut_is_known_and_reached_as_written() {
        for (p, want) in [(r"C:\x\a.txt.", r"\\?\C:\x\a.txt."), ("C:/x/up /a", r"\\?\C:\x\up \a"), (r"\\nas\share\a ", r"\\?\UNC\nas\share\a "), (r"C:\x\..\y.\a", r"\\?\C:\y.\a"), (r"\\?\C:\a.", r"\\?\C:\a.")] {
            assert!(reads_as_another(Path::new(p)), "{p}");
            assert_eq!(as_written(Path::new(p)), Path::new(want));
        }
        for p in [r"C:\", r"C:\x\.a", r"C:\x\a. b", r"C:\x\..\y\.\z", r"::{20D04FE0-3AEA-1069-A2D8-08002B30309D}\photo.", "ftp://h/a."] {
            assert!(!reads_as_another(Path::new(p)), "{p}");
        }
    }

    #[test]
    fn an_ftp_address_reaches_the_shell_with_slashes_and_a_path_as_it_is() {
        let text = |w: Vec<u16>| from_wide(&w);
        assert_eq!(text(shell_name(r"ftp://192.168.1.5:2221\DCIM\a.jpg")), "ftp://192.168.1.5:2221/DCIM/a.jpg");
        assert_eq!(text(shell_name(r"FTP://h\x")), "FTP://h/x");
        assert_eq!(text(shell_name(r"C:\Users\x")), r"C:\Users\x");
        assert_eq!(text(shell_name(r"::{20D04FE0-3AEA-1069-A2D8-08002B30309D}\x")), r"::{20D04FE0-3AEA-1069-A2D8-08002B30309D}\x");
    }
}
