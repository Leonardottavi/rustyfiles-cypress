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
///
/// A path that [`reads_as_another`] is refused: the shell would take the other item, and copy, move or delete that one.
pub fn shell_name(s: impl AsRef<OsStr>) -> Result<Vec<u16>, ReadsAsAnother> {
    let path = Path::new(s.as_ref());
    if reads_as_another(path) {
        return Err(ReadsAsAnother { path: path.to_path_buf() });
    }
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
    Ok(w)
}

/// Whether `name` ends in a dot or a space, which Windows drops from a name in a plain path.
pub(crate) fn loses_its_end(name: &OsStr) -> bool {
    matches!(name.as_encoded_bytes().last(), Some(b'.' | b' '))
}

/// Whether Windows takes the path `p` for another item's: a name in it [`loses_its_end`], so `C:\x\data.` means `C:\x\data`. Such an
/// item can exist all the same (made by its `\\?\` name, or by another system), and only that name reaches it ([`verbatim`]). What the
/// shell names itself (a phone's item) and an address on a server are no paths on a disk. Reads no disk.
pub fn reads_as_another(p: &Path) -> bool {
    let s = p.to_string_lossy();
    let namespace = s.trim_start().starts_with("::") || s.get(..6).is_some_and(|w| w.eq_ignore_ascii_case("shell:"));
    // (`..` and the server of a share are no names here)
    !namespace && !crate::ftp::is_remote(p) && Path::new(&s.replace('/', "\\")).components().any(|c| matches!(c, Component::Normal(n) if loses_its_end(n)))
}

/// A path the shell was not given, because it [`reads_as_another`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadsAsAnother {
    pub path: PathBuf,
}

impl std::fmt::Display for ReadsAsAnother {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "a name in {:?} ends in a dot or a space, which Windows drops: it would have taken another item", self.path)
    }
}

impl std::error::Error for ReadsAsAnother {}

impl From<ReadsAsAnother> for windows::core::Error {
    fn from(e: ReadsAsAnother) -> Self {
        Self::new(windows::Win32::Foundation::ERROR_INVALID_NAME.to_hresult(), e.to_string())
    }
}

/// What a UTF-16 buffer holds before its NUL, if it has one.
pub fn until_nul(buf: &[u16]) -> &[u16] {
    &buf[..buf.iter().position(|&c| c == 0).unwrap_or(buf.len())]
}

/// UTF-16 buffer (possibly NUL-terminated) → String. Not for a path that is started: what is not valid Unicode becomes U+FFFD, and
/// that is another file's name ([`path_from_wide`]).
pub fn from_wide(buf: &[u16]) -> String {
    String::from_utf16_lossy(until_nul(buf))
}

/// UTF-16 buffer (possibly NUL-terminated) → the path exactly as it stands there.
pub fn path_from_wide(buf: &[u16]) -> PathBuf {
    std::ffi::OsString::from_wide(until_nul(buf)).into()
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

/// `p` in the `\\?\` form ([`long_path`]): names with a trailing dot or space, and long paths, mean what they say there.
pub fn verbatim(p: &Path) -> PathBuf {
    path_from_wide(&long_path(p))
}

/// An absolute path by its [`verbatim`] name, for a file call that has to reach the very item: the plain one drops a dot or a space at the
/// end of a name, and `data` was read, or deleted, for `data.`. `.` and `..`, which mean nothing in that form, are taken out first, by the
/// names alone, as Windows does. A relative path stays as it is.
pub fn as_written(p: &Path) -> PathBuf {
    if !p.is_absolute() || matches!(p.components().next(), Some(Component::Prefix(x)) if x.kind().is_verbatim()) {
        return p.to_path_buf();
    }
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            c => out.push(c),
        }
    }
    verbatim(&out)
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
        let text = |w: Result<Vec<u16>, ReadsAsAnother>| from_wide(&w.unwrap());
        assert_eq!(text(shell_name(r"ftp://192.168.1.5:2221\DCIM\a.jpg")), "ftp://192.168.1.5:2221/DCIM/a.jpg");
        assert_eq!(text(shell_name(r"FTP://h\x")), "FTP://h/x");
        assert_eq!(text(shell_name(r"C:\Users\x")), r"C:\Users\x");
        assert_eq!(text(shell_name(r"::{20D04FE0-3AEA-1069-A2D8-08002B30309D}\x")), r"::{20D04FE0-3AEA-1069-A2D8-08002B30309D}\x");
    }

    #[test]
    fn a_path_windows_reads_as_another_items_is_not_given_to_the_shell() {
        for p in [r"C:\x\data.", r"C:\x\data ", r"C:\x\a.txt. .", r"C:\x\p.\data", r"C:\x\p \data", "C:/x/p./data", r"C:\x\data.\", r"\\?\C:\x\data.", r"\\nas\share\data.", r"C:\x\...", r"data."] {
            assert_eq!(shell_name(p), Err(ReadsAsAnother { path: p.into() }));
        }
        for p in [r"C:\", r"C:\x\.data", r"C:\x\a. b\c", r"C:\x\..\y\.\z", r"\\nas.\share\x", r"::{20D04FE0-3AEA-1069-A2D8-08002B30309D}\photo.", "ftp://h/data.", r"sftp://h\data ", "shell:AppsFolder\\x."] {
            assert!(shell_name(p).is_ok(), "{p}");
        }
    }

    #[test]
    fn a_path_is_reached_as_it_is_written() {
        for (p, want) in [
            (r"C:\x\data.", r"\\?\C:\x\data."),
            ("C:/x/p /data", r"\\?\C:\x\p \data"),
            (r"C:\x.\..\y\.\data.\", r"\\?\C:\y\data."),
            (r"C:\..\x", r"\\?\C:\x"),
            (r"\\nas\share\data ", r"\\?\UNC\nas\share\data "),
            (r"\\?\C:\x\data.", r"\\?\C:\x\data."),
            (r"x\data", r"x\data"),
        ] {
            assert_eq!(as_written(Path::new(p)), Path::new(want));
        }
    }
}
