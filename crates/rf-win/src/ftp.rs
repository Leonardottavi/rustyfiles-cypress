//! FTP browsing and transfers through WinINet (built into Windows: no extra dependency, uses
//! the system proxy settings). Locations are `ftp://[user[:pass]@]host[:port]/path` strings;
//! inside the app they travel as `PathBuf`s, so backslashes that `Path::join` adds are
//! normalized here. Blocking: call off the UI thread.

use std::path::Path;

use rf_core::Entry;
use windows::Win32::Networking::WinInet::{
    FTP_FLAGS, FTP_TRANSFER_TYPE_BINARY, FtpCommandW, FtpCreateDirectoryW, FtpDeleteFileW, FtpFindFirstFileW, FtpGetFileSize, FtpGetFileW, FtpOpenFileW, FtpPutFileW,
    FtpRemoveDirectoryW, FtpRenameFileW, FtpSetCurrentDirectoryW, INTERNET_DEFAULT_FTP_PORT,
    INTERNET_FLAG_NO_CACHE_WRITE, INTERNET_FLAG_PASSIVE, INTERNET_FLAG_RELOAD, INTERNET_OPEN_TYPE_PRECONFIG,
    INTERNET_SERVICE_FTP, InternetCloseHandle, InternetConnectW, InternetFindNextFileW, InternetGetLastResponseInfoW, InternetOpenW,
    InternetReadFile,
};
use windows::Win32::Foundation::{ERROR_NO_MORE_FILES, GENERIC_READ};
use windows::Win32::Globalization::{CP_ACP, MULTI_BYTE_TO_WIDE_CHAR_FLAGS, MultiByteToWideChar, WideCharToMultiByte};
use windows::Win32::Storage::FileSystem::WIN32_FIND_DATAW;
use windows::core::{PCSTR, PCWSTR, PWSTR};

use crate::sftp::{Fetched, local_name};
use crate::wide::{as_written, wide};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FtpUrl {
    pub host: String,
    pub port: u16,
    pub user: Option<String>,
    pub pass: Option<String>,
    /// Always starts with '/', no trailing '/' except for the root.
    pub path: String,
}

pub fn is_ftp(p: &Path) -> bool {
    // byte-safe: never slice inside a multi-byte character (C:\Öğrenci)
    p.to_str().is_some_and(|s| s.len() > 6 && s.as_bytes()[..6].eq_ignore_ascii_case(b"ftp://"))
}

/// An FTP or SFTP server's location: one that is not on this PC's disks, whose items Windows' own file calls cannot reach.
pub fn is_remote(p: &Path) -> bool {
    is_ftp(p) || crate::sftp::is_sftp(p)
}

impl FtpUrl {
    pub fn parse(s: &str) -> Option<FtpUrl> {
        let s = s.replace('\\', "/");
        let rest = s.get(..6).filter(|p| p.eq_ignore_ascii_case("ftp://")).map(|_| &s[6..])?;
        let (authority, path) = match rest.find('/') {
            Some(i) => (&rest[..i], &rest[i..]),
            None => (rest, "/"),
        };
        let (cred, hostport) = match authority.rfind('@') {
            Some(i) => (Some(&authority[..i]), &authority[i + 1..]),
            None => (None, authority),
        };
        let (user, pass) = match cred {
            Some(c) => match c.split_once(':') {
                Some((u, p)) => (Some(u.to_string()), Some(p.to_string())),
                None => (Some(c.to_string()), None),
            },
            None => (None, None),
        };
        let (host, port) = match hostport.rsplit_once(':') {
            Some((h, p)) if p.chars().all(|c| c.is_ascii_digit()) && !p.is_empty() => (h, p.parse().ok()?),
            _ => (hostport, INTERNET_DEFAULT_FTP_PORT),
        };
        if host.is_empty() {
            return None;
        }
        let mut path = path.replace("//", "/");
        while path.len() > 1 && path.ends_with('/') {
            path.pop();
        }
        Some(FtpUrl { host: host.to_string(), port, user, pass, path })
    }
}

struct Handle(*mut core::ffi::c_void);
impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let _ = InternetCloseHandle(self.0);
            }
        }
    }
}

/// WinINet codes live in wininet.dll's message table, which `io::Error` cannot format.
fn wininet_message(code: i32) -> Option<&'static str> {
    Some(match code {
        12002 => crate::tr::tr("zaman aşımı"),
        12007 => crate::tr::tr("sunucu adı çözülemedi"),
        12013 => crate::tr::tr("kullanıcı adı yanlış"),
        12014 => crate::tr::tr("parola yanlış"),
        12015 => crate::tr::tr("oturum açılamadı"),
        12029 => crate::tr::tr("sunucuya bağlanılamadı"),
        12030 => crate::tr::tr("bağlantı kesildi"),
        12031 => crate::tr::tr("bağlantı sunucu tarafından sıfırlandı"),
        12003 => crate::tr::tr("sunucu isteği reddetti"),
        12111 => crate::tr::tr("FTP oturumu iptal edildi"),
        _ => return None,
    })
}

fn describe(e: std::io::Error) -> String {
    match e.raw_os_error().and_then(wininet_message) {
        Some(m) => m.to_string(),
        None => e.to_string(),
    }
}

fn last_err(what: &str) -> std::io::Error {
    let e = std::io::Error::last_os_error();
    std::io::Error::new(e.kind(), format!("{what}: {}", describe(e)))
}

/// (session, connection) — the session must outlive the connection; keep both.
fn connect(u: &FtpUrl) -> std::io::Result<(Handle, Handle)> {
    let agent = wide("rustyfiles");
    let session = Handle(unsafe { InternetOpenW(PCWSTR(agent.as_ptr()), INTERNET_OPEN_TYPE_PRECONFIG.0, PCWSTR::null(), PCWSTR::null(), 0) });
    if session.0.is_null() {
        return Err(last_err("InternetOpen"));
    }
    let host = wide(&u.host);
    let user = u.user.as_deref().map(wide);
    let pass = u.pass.as_deref().map(wide);
    let p = |w: &Option<Vec<u16>>| w.as_ref().map_or(PCWSTR::null(), |w| PCWSTR(w.as_ptr()));
    let conn = Handle(unsafe {
        InternetConnectW(session.0, PCWSTR(host.as_ptr()), u.port, p(&user), p(&pass), INTERNET_SERVICE_FTP, INTERNET_FLAG_PASSIVE, None)
    });
    if conn.0.is_null() {
        return Err(last_err(crate::tr::tr("FTP bağlantısı")));
    }
    Ok((session, conn))
}

/// Lists a remote directory.
pub fn list(url: &str) -> std::io::Result<Vec<Entry>> {
    let u = parsed(url)?;
    let (_s, conn) = connect(&u)?;
    list_on(&conn, &u.path)
}

fn parsed(url: &str) -> std::io::Result<FtpUrl> {
    FtpUrl::parse(url).ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidInput, crate::tr::tr("geçersiz FTP adresi")))
}

/// `name` inside the remote directory `dir` (a path on the server).
fn join(dir: &str, name: &str) -> String {
    if dir == "/" { format!("/{name}") } else { format!("{dir}/{name}") }
}

/// The address of `name` inside the directory at `dir_url`, with slashes whatever `dir_url` had (`Path::join` adds backslashes).
pub fn child_url(dir_url: &str, name: &str) -> String {
    format!("{}/{name}", dir_url.replace('\\', "/").trim_end_matches('/'))
}

/// `path` for a call that makes or writes it on the server. WinINet sends names in the system's code page and puts `?`, or a letter that
/// looks alike, for what that lacks: `日.txt` and `月.txt` both went up as `?.txt`, one over the other. Such a name is refused.
fn to_server(path: &str) -> std::io::Result<Vec<u16>> {
    if survives(CP_ACP, path) {
        return Ok(wide(path));
    }
    let msg = crate::tr::tr("FTP: {path}: bu ad olduğu gibi gönderilemez, çünkü Windows'un FTP'si yalnızca sistem dilinin karakterlerini gönderir");
    Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, msg.replace("{path}", path)))
}

/// Whether `text` is the same after a way through the code page `cp`.
fn survives(cp: u32, text: &str) -> bool {
    let wide: Vec<u16> = text.encode_utf16().collect();
    let mut bytes = vec![0; wide.len() * 4];
    let mut back = vec![0; wide.len() + 1];
    unsafe {
        let n = WideCharToMultiByte(cp, 0, &wide, Some(&mut bytes), PCSTR::null(), None);
        let n = MultiByteToWideChar(cp, MULTI_BYTE_TO_WIDE_CHAR_FLAGS(0), &bytes[..n as usize], Some(&mut back));
        back[..n as usize] == wide
    }
}

fn failed(what: &str, e: windows::core::Error) -> std::io::Error {
    std::io::Error::other(format!("{what}: {}", describe(std::io::Error::from_raw_os_error(e.code().0 & 0xFFFF))))
}

/// Deletes `url`: a file, or a directory with all it holds (the server's own delete; Windows' FTP folder cannot be asked: its delete
/// through the shell's engine answers "No such interface supported", issue 223).
///
/// Only what the listing said is a directory is emptied: a server that answers a file's listing with its folder's must not have the
/// file's neighbours deleted.
pub fn delete(url: &str, is_dir: bool) -> std::io::Result<()> {
    let u = parsed(url)?;
    let (_s, conn) = connect(&u)?;
    delete_on(&conn, &u.path, is_dir, 0)
}

fn delete_on(conn: &Handle, path: &str, is_dir: bool, depth: u32) -> std::io::Result<()> {
    if !is_dir {
        return remove(conn, path, false);
    }
    // emptied first (the listing is read whole before anything is deleted: one search at a time on a connection)
    if depth > 64 {
        return Err(std::io::Error::other(crate::tr::tr("FTP silme: klasörler çok derin")));
    }
    for e in list_on(conn, path)? {
        delete_on(conn, &join(path, &e.name), e.is_dir(), depth + 1)?;
    }
    remove(conn, path, true)
}

/// One file, or one directory emptied before.
fn remove(conn: &Handle, path: &str, is_dir: bool) -> std::io::Result<()> {
    let w = wide(path);
    unsafe { if is_dir { FtpRemoveDirectoryW(conn.0, PCWSTR(w.as_ptr())) } else { FtpDeleteFileW(conn.0, PCWSTR(w.as_ptr())) } }
        .map_err(|e| failed(crate::tr::tr("FTP silme"), e))
}

/// Deletes of the item at `url` what [`download_checked`] brought down (its `arrived`) and nothing else: a cut deletes only after the
/// paste, and what was put into a folder on the server since then is nowhere else. A folder that still lists something stays (asked
/// first, as some phones' servers remove a folder with all it holds).
pub fn delete_fetched(url: &str, arrived: &[(String, bool)]) -> std::io::Result<()> {
    let u = parsed(url)?;
    let (_s, conn) = connect(&u)?;
    for (path, is_dir) in arrived {
        if *is_dir && !list_on(&conn, path)?.is_empty() {
            log::info!("ftp move: {path} holds something that did not come down, so it stays");
            continue;
        }
        remove(&conn, path, *is_dir)?;
    }
    Ok(())
}

/// Renames `url` to `new_name` in the same directory.
pub fn rename(url: &str, new_name: &str) -> std::io::Result<()> {
    let u = parsed(url)?;
    let (_s, conn) = connect(&u)?;
    let parent = u.path.rsplit_once('/').map_or("/", |(p, _)| if p.is_empty() { "/" } else { p }).to_string();
    let (from, to) = (wide(&u.path), to_server(&join(&parent, new_name))?);
    unsafe { FtpRenameFileW(conn.0, PCWSTR(from.as_ptr()), PCWSTR(to.as_ptr())) }.map_err(|e| failed(crate::tr::tr("FTP yeniden adlandırma"), e))
}

/// Makes the directory `name` inside `dir_url`.
pub fn make_dir(dir_url: &str, name: &str) -> std::io::Result<()> {
    let u = parsed(dir_url)?;
    let w = to_server(&join(&u.path, name))?;
    let (_s, conn) = connect(&u)?;
    unsafe { FtpCreateDirectoryW(conn.0, PCWSTR(w.as_ptr())) }.map_err(|e| failed(crate::tr::tr("FTP klasör oluşturma"), e))
}

/// Whether the directory `name` is inside `dir_url`; no when the server cannot be asked. Changed into first, as a listing may leave out
/// names that start with a dot; else looked for in the listing, as a server may refuse the change.
fn dir_there(dir_url: &str, name: &str) -> bool {
    let Ok(u) = parsed(dir_url) else { return false };
    let Ok((_s, conn)) = connect(&u) else { return false };
    let path = wide(join(&u.path, name));
    unsafe { FtpSetCurrentDirectoryW(conn.0, PCWSTR(path.as_ptr())) }.is_ok()
        || list_on(&conn, &u.path).is_ok_and(|l| l.iter().any(|e| e.is_dir() && *e.name == *name))
}

/// Downloads `url` into the local folder `dest_dir` under its own name, a file or a directory with all it holds, by the rules of
/// [`crate::sftp::download_checked`]: nothing is written over, and what did not come down is said, since a cut deletes the rest.
pub fn download_checked(url: &str, is_dir: bool, dest_dir: &Path) -> std::io::Result<Fetched> {
    let u = parsed(url)?;
    let name = u.path.rsplit('/').next().filter(|n| !n.is_empty()).unwrap_or("ftp");
    let local = crate::sftp::landing_place(name, dest_dir)?;
    let (_s, conn) = connect(&u)?;
    let mut got = Fetched { path: local.clone(), left_out: Vec::new(), arrived: Vec::new() };
    fetch(&conn, &u.path, is_dir, None, &local, 0, &mut got)?;
    Ok(got)
}

/// `listed`: the file's size in its folder's listing, where that was read.
fn fetch(conn: &Handle, path: &str, is_dir: bool, listed: Option<u64>, local: &Path, depth: u32, got: &mut Fetched) -> std::io::Result<()> {
    if !is_dir {
        let (came, said) = get(conn, path, local)?;
        // (a server that does not tell a file's size may still list it)
        match said.or(listed).or_else(|| listed_size(conn, path)) {
            Some(size) if came < size => {
                let msg = format!("{}: {path}: {}", crate::tr::tr("FTP indirme"), crate::tr::tr("bağlantı kesildi"));
                return Err(std::io::Error::new(std::io::ErrorKind::UnexpectedEof, msg));
            }
            Some(_) => got.arrived.push((path.to_string(), false)),
            None => got.left_out.push(path.to_string()),
        }
        return Ok(());
    }
    if depth > 64 {
        return Err(std::io::Error::other(crate::tr::tr("FTP indirme: klasörler çok derin")));
    }
    std::fs::create_dir(local)?;
    let mut taken = std::collections::HashSet::new();
    for e in list_on(conn, path)? {
        let inner = join(path, &e.name);
        // a name that could step out of the folder, that Windows cannot make or that it takes for one already here is left out, the
        // rest is still downloaded (one odd name on a Linux server, like "notes:1" or "aux.c", used to stop the whole download)
        if !crate::sftp::comes_down(&e.name, &mut taken) {
            log::warn!("ftp download: left out {inner:?}");
            got.left_out.push(inner);
            continue;
        }
        fetch(conn, &inner, e.is_dir(), Some(e.size), &local.join(&*e.name), depth + 1, got)?;
    }
    got.arrived.push((path.to_string(), true));
    Ok(())
}

/// Downloads one file into the new file `local`: the bytes that came, and how many the server said there are, if it did. WHY not
/// `FtpGetFileW`: it calls a file that the server broke off half way (426, 451) a success, and a cut then deleted the whole one.
fn get(conn: &Handle, path: &str, local: &Path) -> std::io::Result<(u64, Option<u64>)> {
    let mut to = std::fs::File::create_new(as_written(local))?;
    let remote = wide(path);
    let from = Handle(unsafe { FtpOpenFileW(conn.0, PCWSTR(remote.as_ptr()), GENERIC_READ.0, FTP_FLAGS(FTP_TRANSFER_TYPE_BINARY.0 | INTERNET_FLAG_RELOAD), None) });
    if from.0.is_null() {
        return Err(last_err(crate::tr::tr("FTP indirme")));
    }
    let mut high = 0;
    let low = unsafe { FtpGetFileSize(from.0, Some(&mut high)) };
    let said = (low != u32::MAX).then(|| u64::from(high) << 32 | u64::from(low));
    let mut buf = vec![0u8; 256 * 1024];
    let mut came = 0;
    loop {
        let mut n = 0;
        unsafe { InternetReadFile(from.0, buf.as_mut_ptr().cast(), buf.len() as u32, &mut n) }.map_err(|e| failed(crate::tr::tr("FTP indirme"), e))?;
        if n == 0 {
            return Ok((came, said));
        }
        std::io::Write::write_all(&mut to, &buf[..n as usize])?;
        came += u64::from(n);
    }
}

/// The size of the file `path` in its folder's listing.
fn listed_size(conn: &Handle, path: &str) -> Option<u64> {
    let (dir, name) = path.rsplit_once('/')?;
    list_on(conn, if dir.is_empty() { "/" } else { dir }).ok()?.iter().find(|e| *e.name == *name).map(|e| e.size)
}

/// What the server answered last on this connection: its last line, as `552 quota exceeded`. Empty when nothing is known.
fn last_reply() -> String {
    let (mut error, mut buf) = (0, vec![0u16; 8192]);
    let mut len = buf.len() as u32;
    let read = unsafe { InternetGetLastResponseInfoW(&mut error, Some(PWSTR(buf.as_mut_ptr())), &mut len) };
    let text = if read.is_ok() { String::from_utf16_lossy(&buf[..len as usize]) } else { String::new() };
    text.trim_end().lines().last().unwrap_or_default().to_string()
}

/// The size of the file `path` as the server tells it now: asked for, else read from its folder's listing.
fn size_there(conn: &Handle, path: &str) -> Option<u64> {
    let ask = wide(format!("SIZE {path}"));
    let told = unsafe { FtpCommandW(conn.0, false, FTP_TRANSFER_TYPE_BINARY, PCWSTR(ask.as_ptr()), None, None) }.is_ok();
    told.then(last_reply).and_then(|r| r.strip_prefix("213 ")?.trim().parse().ok()).or_else(|| listed_size(conn, path))
}

/// Uploads the local file or folder `local` into the remote directory `dir_url` (a folder with all it holds; one that is already
/// there is written into).
pub fn upload_tree(local: &Path, dir_url: &str) -> std::io::Result<()> {
    upload_tree_as(local, dir_url, &local_name(local)?)
}

/// [`upload_tree`] under the name `name` (a copy kept beside an item of the same name: "name (2).txt").
pub fn upload_tree_as(local: &Path, dir_url: &str, name: &str) -> std::io::Result<()> {
    if name.is_empty() || name == "." || name == ".." || name.contains(['/', '\\']) {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, format!("FTP upload: {name}: not a name in one folder")));
    }
    if !local.is_dir() {
        return upload_as(local, dir_url, name);
    }
    to_server(&join(&parsed(dir_url)?.path, name))?;
    if let Err(e) = make_dir(dir_url, name) {
        // (already there: written into; anything else is an error here, since an empty folder has no file that would fail after it)
        if !dir_there(dir_url, name) {
            return Err(e);
        }
        log::debug!("ftp mkdir {name}: {e}");
    }
    let inner = child_url(dir_url, name);
    for e in std::fs::read_dir(local)? {
        upload_tree(&e?.path(), &inner)?;
    }
    Ok(())
}

/// What to hand WinINet to list the folder at `path`: the folder to change into first (if any) and the search pattern. A folder
/// whose name has a space is listed through `FtpSetCurrentDirectoryW` and the pattern `*` (issue 3243: `"{path}/*"` with a space in
/// it came back as ERROR_NO_MORE_FILES, which `list_on` took for an empty folder, though the server had the files).
fn list_plan(path: &str) -> (Option<&str>, String) {
    if path == "/" {
        (None, "/*".to_string())
    } else if path.contains(' ') {
        (Some(path), "*".to_string())
    } else {
        (None, format!("{path}/*"))
    }
}

fn list_on(conn: &Handle, path: &str) -> std::io::Result<Vec<Entry>> {
    let (cd, pattern) = list_plan(path);
    // (if the change fails the old way is tried, so that a server that refuses CWD for this folder lists as it did before)
    let pattern = match cd.map(|dir| wide(dir)) {
        Some(dir) if unsafe { FtpSetCurrentDirectoryW(conn.0, PCWSTR(dir.as_ptr())) }.is_ok() => wide(pattern),
        Some(_) => wide(format!("{path}/*")),
        None => wide(pattern),
    };
    let mut data = WIN32_FIND_DATAW::default();
    let find = Handle(unsafe {
        FtpFindFirstFileW(conn.0, PCWSTR(pattern.as_ptr()), Some(&mut data), INTERNET_FLAG_RELOAD | INTERNET_FLAG_NO_CACHE_WRITE, None)
    });
    let mut out = Vec::new();
    if find.0.is_null() {
        let e = std::io::Error::last_os_error();
        // ERROR_NO_MORE_FILES (18): empty directory
        if e.raw_os_error() == Some(18) {
            return Ok(out);
        }
        return Err(std::io::Error::new(e.kind(), crate::tr::tr("FTP listeleme: {error}").replace("{error}", &describe(e))));
    }
    loop {
        if let Some(e) = crate::listing::to_entry(&data) {
            out.push(e);
        }
        match unsafe { InternetFindNextFileW(find.0, &mut data as *mut _ as *mut _) } {
            Ok(()) => {}
            Err(e) if e.code() == ERROR_NO_MORE_FILES.to_hresult() => return Ok(out),
            // (a list that broke off is no whole one: a cut would take the folder for one that came down whole)
            Err(e) => return Err(failed(crate::tr::tr("FTP listeleme"), e)),
        }
    }
}

/// Downloads `url` (a file) to `dest`.
pub fn download(url: &str, dest: &Path) -> std::io::Result<()> {
    let u = FtpUrl::parse(url).ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidInput, crate::tr::tr("geçersiz FTP adresi")))?;
    let (_s, conn) = connect(&u)?;
    let remote = wide(&u.path);
    let local = wide(dest);
    unsafe {
        FtpGetFileW(
            conn.0,
            PCWSTR(remote.as_ptr()),
            PCWSTR(local.as_ptr()),
            false,
            0,
            FTP_TRANSFER_TYPE_BINARY.0 | INTERNET_FLAG_RELOAD,
            None,
        )
    }
    .map_err(|e| std::io::Error::other(format!("FTP indirme: {}", describe(std::io::Error::from_raw_os_error(e.code().0 & 0xFFFF)))))
}

/// Uploads a local file into the remote directory `dir_url`.
pub fn upload(local: &Path, dir_url: &str) -> std::io::Result<()> {
    upload_as(local, dir_url, &local_name(local)?)
}

/// Uploads a local file into the remote directory `dir_url` under the name `name`. It is up only when the server says so and has all of
/// it, since a move then deletes the file here. WHY both are asked: `FtpPutFileW` calls an upload a success that the server cut off (552,
/// 426, a connection that dropped), and a server that writes to a file of its own first still has the old one, of whatever size.
fn upload_as(local: &Path, dir_url: &str, name: &str) -> std::io::Result<()> {
    let u = parsed(dir_url)?;
    let path = join(&u.path, name);
    let remote = to_server(&path)?;
    let (_s, conn) = connect(&u)?;
    let l = wide(local);
    unsafe { FtpPutFileW(conn.0, PCWSTR(l.as_ptr()), PCWSTR(remote.as_ptr()), FTP_TRANSFER_TYPE_BINARY, None) }
        .map_err(|e| not_up(&describe(std::io::Error::from_raw_os_error(e.code().0 & 0xFFFF))))?;
    let reply = last_reply();
    if !reply.is_empty() && !reply.starts_with('2') {
        return Err(not_up(&reply));
    }
    // (read after the upload: a file that grew meanwhile is not whole there)
    if size_there(&conn, &path) != Some(std::fs::metadata(local)?.len()) {
        return Err(not_up(&crate::tr::tr("{path}: sunucudaki dosya tam değil veya boyutu okunamadı").replace("{path}", &path)));
    }
    Ok(())
}

fn not_up(error: &str) -> std::io::Error {
    std::io::Error::other(crate::tr::tr("FTP yükleme: {error}").replace("{error}", error))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_child_address_has_slashes_whatever_the_folder_had() {
        assert_eq!(child_url(r"ftp://h:21\DCIM", "a b.jpg"), "ftp://h:21/DCIM/a b.jpg");
        assert_eq!(child_url("ftp://h/", "x"), "ftp://h/x");
        assert_eq!(join("/", "x"), "/x");
        assert_eq!(join("/a", "x"), "/a/x");
    }

    #[test]
    fn a_folder_with_a_space_is_listed_from_inside_it() {
        // issue 3243
        assert_eq!(list_plan("/"), (None, "/*".to_string()));
        assert_eq!(list_plan("/IMPRESSORAS"), (None, "/IMPRESSORAS/*".to_string()));
        assert_eq!(list_plan("/_MODULOS/CAIXA TOTEM ANDROID"), (Some("/_MODULOS/CAIXA TOTEM ANDROID"), "*".to_string()));
    }

    #[test]
    fn parse_urls() {
        let u = FtpUrl::parse("ftp://user:pw@example.com:2121/pub/dir/").unwrap();
        assert_eq!((u.host.as_str(), u.port, u.user.as_deref(), u.pass.as_deref(), u.path.as_str()), ("example.com", 2121, Some("user"), Some("pw"), "/pub/dir"));
        let u = FtpUrl::parse(r"ftp://example.com\pub\x").unwrap();
        assert_eq!((u.port, u.path.as_str(), u.user), (21, "/pub/x", None));
        assert_eq!(FtpUrl::parse("ftp://h").unwrap().path, "/");
        assert!(FtpUrl::parse("http://h").is_none());
        assert!(is_ftp(Path::new("FTP://h/x")));
        assert!(!is_ftp(Path::new(r"C:\Öğrenci")));
        assert!(!is_ftp(Path::new(r"C:\aaç")));
    }

    #[test]
    fn a_name_with_traversal_or_reserved_is_not_downloaded() {
        use crate::sftp::local_name_ok;
        assert!(local_name_ok("report.pdf"));
        assert!(local_name_ok("my folder"));
        for bad in ["", ".", "..", "a/b", r"a\b", r"..\..\evil", "C:evil", "CON", "nul.txt", "foo.", "foo ", "a\0b"] {
            assert!(!local_name_ok(bad), "expected {bad:?} to be rejected");
        }
    }

    type Held = std::sync::Mutex<std::collections::BTreeMap<String, String>>;

    /// An FTP server on this PC for one test, holding `items` (path, what is in it; a folder's path ends in a slash). It tells names apart
    /// by case, sends only half of a file named `cut…` and says so, tells no size of a `…nosize` one but in its listing, and removes a
    /// folder with all it holds, as some phones' servers do. How it takes an upload: see its `STOR`. It makes no folder `denied`, and shows
    /// a folder `unlisted` only to who changes into it, the one folder it lets anyone change into.
    fn server(items: &[(&str, &str)]) -> (String, std::sync::Arc<Held>) {
        let held = std::sync::Arc::new(Held::new(items.iter().map(|(p, b)| (p.to_string(), b.to_string())).collect()));
        let door = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("ftp://{}", door.local_addr().unwrap());
        let shared = held.clone();
        std::thread::spawn(move || {
            for c in door.incoming().flatten() {
                let held = shared.clone();
                std::thread::spawn(move || serve(c, &held));
            }
        });
        (url, held)
    }

    fn serve(mut c: std::net::TcpStream, held: &Held) {
        use std::io::{BufRead, BufReader, Write};
        let lines = BufReader::new(c.try_clone().unwrap()).lines();
        let mut data: Option<std::net::TcpListener> = None;
        c.write_all(b"220 ready\r\n").unwrap();
        for l in lines.map_while(Result::ok) {
            let (cmd, arg) = l.split_once(' ').unwrap_or((&l, ""));
            let folder = format!("{}/", arg.trim_end_matches('/'));
            let mut held = held.lock().unwrap();
            let mut send = |body: &str| {
                c.write_all(b"150 here it comes\r\n").unwrap();
                data.take().unwrap().accept().unwrap().0.write_all(body.as_bytes()).unwrap();
            };
            let answer = match cmd {
                "USER" => "331 password".to_string(),
                "PASS" => "230 in".into(),
                "TYPE" => "200 ok".into(),
                "PASV" => {
                    let d = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
                    let port = d.local_addr().unwrap().port();
                    data = Some(d);
                    format!("227 Entering Passive Mode (127,0,0,1,{},{})", port >> 8, port & 255)
                }
                "LIST" => {
                    let inside = held.iter().filter_map(|(p, b)| Some((p.strip_prefix(&folder)?, b.len())));
                    let own = inside.filter(|(n, _)| !n.is_empty() && *n != "unlisted/" && !n.trim_end_matches('/').contains('/'));
                    let line = |(n, len): (&str, usize)| format!("{}rw-r--r-- 1 u g {len} Dec 01 10:00 {}\r\n", if n.ends_with('/') { 'd' } else { '-' }, n.trim_end_matches('/'));
                    send(&own.map(line).collect::<String>());
                    "226 sent".into()
                }
                "SIZE" if arg.ends_with("nosize") => "502 not here".into(),
                "SIZE" => held.get(arg).map_or("550 no such file".into(), |b| format!("213 {}", b.len())),
                "RETR" if arg.contains("/cut") => {
                    send(&held[arg][..held[arg].len() / 2]);
                    "451 read error".into()
                }
                "RETR" => {
                    send(&held[arg]);
                    "226 sent".into()
                }
                "STOR" => {
                    c.write_all(b"150 send it\r\n").unwrap();
                    let mut body = String::new();
                    std::io::Read::read_to_string(&mut data.take().unwrap().accept().unwrap().0, &mut body).unwrap();
                    let name = arg.rsplit('/').next().unwrap();
                    let half = body[..body.len() / 2].to_string();
                    match name.split(['.', '-']).next().unwrap() {
                        // (one that writes to a file of its own first: what was there stays)
                        "kept" => "552 quota exceeded".into(),
                        "unlisted" => "226 stored".into(),
                        how @ ("full" | "aborted" | "dropped" | "short") => {
                            held.insert(arg.into(), half);
                            match how {
                                "full" => "552 quota exceeded, file truncated".into(),
                                "aborted" => "426 connection closed, transfer aborted".into(),
                                "dropped" => return,
                                _ => "226 stored".into(),
                            }
                        }
                        _ => {
                            held.insert(arg.into(), body);
                            "226 stored".into()
                        }
                    }
                }
                "CWD" if arg.ends_with("/unlisted") && held.contains_key(&folder) => "250 there".into(),
                "MKD" if arg.ends_with("/denied") => "550 permission denied".into(),
                "MKD" if held.contains_key(&folder) || held.contains_key(arg) => "550 already exists".into(),
                "MKD" => {
                    held.insert(folder, String::new());
                    "257 made".into()
                }
                "RNFR" => "350 and to?".into(),
                "RNTO" => {
                    held.insert(arg.into(), "renamed".into());
                    "250 renamed".into()
                }
                "DELE" => held.remove(arg).map_or("550 no such file", |_| "250 gone").into(),
                "RMD" => {
                    held.retain(|p, _| !p.starts_with(&folder));
                    "250 gone".into()
                }
                _ => "502 not here".into(),
            };
            c.write_all(format!("{answer}\r\n").as_bytes()).unwrap();
        }
    }

    /// An empty folder of this test's own to download into.
    fn landing(test: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("rf-ftp-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn fetched(url: &str, is_dir: bool, dest: &Path) -> std::io::Result<crate::sftp::Fetched> {
        crate::remote::download_checked(url, is_dir, dest, &|| false)
    }

    /// A cut deletes on the server what this says came down whole: a name left out, or written over by its twin, was lost.
    #[test]
    fn a_folder_says_what_of_it_did_not_come_down() {
        let (url, _) = server(&[("/d/", ""), ("/d/File.txt", "upper"), ("/d/aux.c", "device"), ("/d/file.txt", "lower!"), ("/d/sub/", ""), ("/d/sub/in.txt", "in"), ("/d/sub/nul", "device")]);
        let dest = landing("left-out");
        let got = fetched(&format!("{url}/d"), true, &dest).unwrap();
        assert_eq!(got.left_out, ["/d/aux.c", "/d/file.txt", "/d/sub/nul"]);
        assert_eq!(std::fs::read(dest.join("d/File.txt")).unwrap(), b"upper", "not written over by its twin");
        assert_eq!(std::fs::read(dest.join("d/sub/in.txt")).unwrap(), b"in");
        assert_eq!(std::fs::read_dir(dest.join("d")).unwrap().count(), 2);
        let _ = std::fs::remove_dir_all(&dest);
    }

    /// `File.txt` and `file.txt` cut together: the second is refused, so it stays on the server, and the first is not written over.
    #[test]
    fn an_item_does_not_land_on_one_already_there() {
        let (url, _) = server(&[("/File.txt", "upper"), ("/file.txt", "lower!"), ("/D/", ""), ("/d/", "")]);
        let dest = landing("twins");
        for (first, second, is_dir) in [("File.txt", "file.txt", false), ("D", "d", true)] {
            assert!(fetched(&format!("{url}/{first}"), is_dir, &dest).unwrap().left_out.is_empty());
            let e = fetched(&format!("{url}/{second}"), is_dir, &dest).err().expect("a name already there");
            assert_eq!(e.kind(), std::io::ErrorKind::AlreadyExists, "{e}");
        }
        assert_eq!(std::fs::read(dest.join("File.txt")).unwrap(), b"upper");
        let _ = std::fs::remove_dir_all(&dest);
    }

    /// WinINet's own download calls a file the server broke off half way a success.
    #[test]
    fn a_file_broken_off_half_way_has_not_come_down() {
        let (url, _) = server(&[("/cut.bin", "0123456789"), ("/cut-nosize", "0123456789"), ("/d/", ""), ("/d/cut.bin", "0123456789")]);
        let dest = landing("cut");
        for (item, is_dir) in [("cut.bin", false), ("cut-nosize", false), ("d", true)] {
            assert!(fetched(&format!("{url}/{item}"), is_dir, &dest).is_err(), "{item}");
        }
        let _ = std::fs::remove_dir_all(&dest);
    }

    /// The paste, and with it the delete, comes up to an hour after the download.
    #[test]
    fn a_cut_deletes_only_what_came_down() {
        let (url, held) = server(&[("/d/", ""), ("/d/a.txt", "a"), ("/d/sub/", ""), ("/d/sub/b.txt", "b"), ("/e/", ""), ("/e/c.txt", "c"), ("/f-nosize", "f"), ("/other.txt", "o")]);
        let dest = landing("delete");
        let got = [("d", true), ("e", true), ("f-nosize", false)].map(|(n, is_dir)| (format!("{url}/{n}"), is_dir, fetched(&format!("{url}/{n}"), is_dir, &dest).unwrap()));
        held.lock().unwrap().insert("/d/sub/new.txt".into(), "since".into());
        for (item, is_dir, got) in &got {
            crate::remote::delete_fetched(item, *is_dir, &got.arrived).unwrap();
        }
        let left: Vec<String> = held.lock().unwrap().keys().cloned().collect();
        assert_eq!(left, ["/d/", "/d/sub/", "/d/sub/new.txt", "/other.txt"]);
        let _ = std::fs::remove_dir_all(&dest);
    }

    /// WinINet's own upload calls a file the server cut off (552, 426, a connection that dropped) a success, and a move then deleted the
    /// one here. Asked on every way an upload is started.
    #[test]
    fn an_upload_the_server_did_not_take_whole_is_an_error() {
        let dir = landing("up");
        let body = "0123456789";
        let send = |url: &str, name: &str| {
            let (file, folder) = (dir.join(name), dir.join("in").join(name).join("d"));
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(&file, body).unwrap();
            std::fs::write(folder.join(name), body).unwrap();
            [
                crate::remote::upload(&file, url),
                crate::remote::upload_tree(&file, url),
                crate::remote::upload_tree_as(&dir.join("other.txt"), url, name),
                crate::remote::upload_tree(&folder, url),
            ]
        };
        std::fs::write(dir.join("other.txt"), body).unwrap();
        // (an older file of the same size as the new one, where the server keeps it)
        let (url, held) = server(&[("/kept.txt", "9876543210"), ("/d/", ""), ("/d/kept.txt", "9876543210")]);
        for name in ["full.txt", "aborted.txt", "dropped.txt", "short.txt", "short-nosize", "unlisted-nosize", "kept.txt"] {
            for (way, sent) in send(&url, name).into_iter().enumerate() {
                assert!(sent.is_err(), "{name}, way {way}");
            }
        }
        let refused = send(&url, "full.txt").into_iter().next().unwrap().unwrap_err().to_string();
        assert!(refused.contains("552 quota exceeded, file truncated"), "the server's own words: {refused}");
        for name in ["a b.txt", "whole-nosize"] {
            assert!(send(&url, name).iter().all(Result::is_ok), "{name}");
            assert_eq!(held.lock().unwrap()[&format!("/d/{name}")], body);
        }
        crate::remote::new_file(&url, "empty.txt").unwrap();
        assert_eq!(held.lock().unwrap()["/empty.txt"], "");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A folder the server refused was only logged: an empty one has no file to fail after it, so it counted as up, and a move then
    /// deleted the one here.
    #[test]
    fn an_empty_folder_the_server_did_not_make_is_an_error() {
        let dir = landing("mkd");
        for d in ["denied", "holder/denied", "file", "there", "unlisted", "new"] {
            std::fs::create_dir_all(dir.join(d)).unwrap();
        }
        let (url, held) = server(&[("/file", "a file"), ("/there/", ""), ("/unlisted/", "")]);
        for d in ["denied", "holder", "file"] {
            assert!(crate::remote::upload_tree(&dir.join(d), &url).is_err(), "{d}");
        }
        for d in ["there", "unlisted", "new"] {
            crate::remote::upload_tree(&dir.join(d), &url).unwrap_or_else(|e| panic!("{d}: {e}"));
        }
        assert_eq!(held.lock().unwrap().keys().collect::<Vec<_>>(), ["/file", "/holder/", "/new/", "/there/", "/unlisted/"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// WinINet sends a name in the system's code page: `日.txt` and `月.txt` both went up as `?.txt`, one over the other, and a move then
    /// deleted both here.
    #[test]
    fn a_name_that_would_arrive_as_another_is_not_sent() {
        if unsafe { windows::Win32::Globalization::GetACP() } == windows::Win32::Globalization::CP_UTF8 {
            return; // every name arrives there
        }
        // (no other code page of Windows has both)
        let odd = "\u{e01}\u{65e5}";
        let dir = landing("names");
        let (file, folder, holder) = (dir.join(format!("{odd}.txt")), dir.join(odd), dir.join("holder"));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::create_dir_all(&holder).unwrap();
        for f in [&file, &folder.join("in.txt"), &holder.join(format!("{odd}.txt")), &dir.join("plain.txt")] {
            std::fs::write(f, "x").unwrap();
        }
        let (url, held) = server(&[]);
        assert!(crate::remote::upload(&file, &url).is_err());
        assert!(crate::remote::upload_tree(&file, &url).is_err());
        assert!(crate::remote::upload_tree(&folder, &url).is_err());
        std::fs::remove_file(folder.join("in.txt")).unwrap();
        assert!(crate::remote::upload_tree(&folder, &url).is_err(), "an empty folder");
        assert!(crate::remote::upload_tree_as(&dir.join("plain.txt"), &url, &format!("{odd}.txt")).is_err());
        assert!(crate::remote::upload(&dir.join("plain.txt"), &format!("{url}/{odd}")).is_err(), "the folder's name");
        assert!(crate::remote::new_file(&url, odd).is_err());
        assert!(crate::remote::make_dir(&url, odd).is_err());
        assert!(crate::remote::rename(&format!("{url}/a.txt"), odd).is_err());
        assert!(held.lock().unwrap().is_empty(), "nothing was sent: {held:?}");
        assert!(crate::remote::upload_tree(&holder, &url).is_err(), "inside a folder");
        assert_eq!(held.lock().unwrap().keys().collect::<Vec<_>>(), ["/holder/"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_name_survives_only_a_code_page_that_has_all_of_it() {
        for (cp, name, whole) in [
            (1252, "/d/ä b.txt", true),
            (1252, "日.txt", false),
            // (Windows sends the plain letter for these)
            (1252, "ā.txt", false),
            (1252, "\u{ff41}.txt", false),
            // (a name of a server that writes UTF-8, as its listing shows it here)
            (1252, "Ã\u{81}Å\u{9d}.txt", true),
            (932, "日.txt", true),
            (1254, "Şirket ığ.txt", true),
            (65001, "日 \u{e01} \u{1f600}.txt", true),
        ] {
            assert_eq!(survives(cp, name), whole, "{cp} {name}");
        }
    }

    /// Needs a local server: `python -m pyftpdlib -p 2121 -d <dir>` and RF_FTP_TEST=ftp://127.0.0.1:2121
    #[test]
    fn live_server() {
        let Ok(base) = std::env::var("RF_FTP_TEST") else { return };
        let entries = list(&base).expect("list");
        eprintln!("{:?}", entries.iter().map(|e| e.name.to_string()).collect::<Vec<_>>());
        assert!(!entries.is_empty());
        let file = entries.iter().find(|e| !e.is_dir()).expect("a file");
        let dest = std::env::temp_dir().join(format!("rf-ftp-{}", file.name));
        download(&format!("{base}/{}", file.name), &dest).expect("download");
        assert_eq!(std::fs::metadata(&dest).unwrap().len(), file.size);
        let _ = std::fs::remove_file(dest);
    }
}
