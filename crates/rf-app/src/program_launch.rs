//! Shared Windows launch path for toolbar commands and file drops.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use gpui_kit::{App, Window};

use crate::i18n::tx;

#[cfg(windows)]
pub(crate) fn split_arguments(text: &str) -> anyhow::Result<Vec<OsString>> {
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    use windows::Win32::Foundation::{HLOCAL, LocalFree};
    use windows::Win32::UI::Shell::CommandLineToArgvW;
    use windows::core::PCWSTR;

    // Windows parses argv[0] differently, so supply a dummy executable name.
    anyhow::ensure!(!text.contains('\0'), "Invalid command arguments");
    let line = format!("program {text}");
    let wide: Vec<u16> = OsStr::new(&line).encode_wide().chain([0]).collect();
    let mut count = 0;
    unsafe {
        let argv = CommandLineToArgvW(PCWSTR(wide.as_ptr()), &mut count);
        if argv.is_null() {
            return Err(std::io::Error::last_os_error().into());
        }
        let args = std::slice::from_raw_parts(argv, count as usize).iter().skip(1)
            .map(|p| OsString::from_wide(p.as_wide())).collect();
        let _ = LocalFree(Some(HLOCAL(argv.cast())));
        Ok(args)
    }
}

#[cfg(not(windows))]
pub(crate) fn split_arguments(text: &str) -> anyhow::Result<Vec<OsString>> {
    anyhow::ensure!(!text.contains('\0'), "Invalid command arguments");
    let mut args = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    for ch in text.chars() {
        match quote {
            Some(q) if ch == q => quote = None,
            Some(_) => cur.push(ch),
            None if ch == '"' || ch == '\'' => quote = Some(ch),
            None if ch.is_whitespace() => {
                if !cur.is_empty() {
                    args.push(OsString::from(std::mem::take(&mut cur)));
                }
            }
            None => cur.push(ch),
        }
    }
    if !cur.is_empty() {
        args.push(OsString::from(cur));
    }
    Ok(args)
}

/// One argument for [`launch`]: text the user wrote in the command, a path rustyfiles put in (a selected file, the folder), or the
/// user's text with the folder put into it (`--dir={folder}`), which [`refusal`] needs both ways.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Arg {
    Text(OsString),
    Path(OsString),
    Mixed { text: OsString, filled: OsString },
}

impl Arg {
    /// What the program gets.
    fn value(&self) -> &OsString {
        match self {
            Arg::Text(value) | Arg::Path(value) | Arg::Mixed { filled: value, .. } => value,
        }
    }
}

/// With whose rights a program is started. No bare bool: every caller says which.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Rights {
    /// Files dropped on a program: never as administrator.
    AsUser,
    /// The user's, and Windows asks when the program demands more (error 740).
    AskIfNeeded,
    Administrator,
}

/// The folders a program may be started in.
#[derive(Clone, Debug, Default)]
pub(crate) struct Folders {
    /// The command's own field; it is this one or nothing starts.
    pub chosen: Option<PathBuf>,
    /// The shortcut's.
    pub shortcut: Option<PathBuf>,
    /// The one open in the window.
    pub open: Option<PathBuf>,
}

impl Folders {
    /// Where `exe` runs. As administrator never in the open folder unless the command says so: cmd looks for a program there before
    /// `PATH`, so a `robocopy.bat` lying in Downloads would run with those rights. A shortcut's relative folder is passed over then: it
    /// would be looked for in whatever folder rustyfiles runs in.
    fn pick(&self, exe: &Path, elevated: bool) -> anyhow::Result<PathBuf> {
        if let Some(dir) = &self.chosen {
            anyhow::ensure!(dir.is_absolute() && dir.is_dir(), "{} {}", tx("Çalışma klasörü bulunamadı:", "The working folder was not found:"), dir.display());
            return Ok(dir.clone());
        }
        let open = self.open.as_ref().filter(|_| !elevated);
        Ok(self.shortcut.as_ref().filter(|p| p.is_dir() && (!elevated || p.is_absolute())).or(open).cloned().unwrap_or_else(|| exe.parent().unwrap_or(exe).to_path_buf()))
    }
}

/// A path for cmd.exe, in double quotes: inside them `(`, `)` and spaces are plain characters (issue 1290: "a(bc).txt" was refused).
/// The characters that would still end the quoted text or reach cmd's own parsing inside it are refused before this (`"`, `%`, `!`,
/// `^`, `&`, `|`, `<`, `>`, line breaks). Backslashes at its end (a drive root, `C:\`) are doubled, so that a program cmd starts with
/// it does not read `\"` as an escaped quote.
#[cfg(windows)]
fn quoted_for_cmd(path: &OsStr) -> OsString {
    let mut q = OsString::from("\"");
    q.push(path);
    let text = path.to_string_lossy();
    q.push("\\".repeat(text.len() - text.trim_end_matches('\\').len()));
    q.push("\"");
    q
}

/// Whether a C program's own splitting of its command line is still inside quotes at the end of `text`. It differs from Windows'
/// (`CommandLineToArgvW`) in one rule: two quotes in a row inside quotes are one plain quote, and the quoted text goes on.
#[cfg(windows)]
fn quote_open_for_c(text: &str) -> bool {
    let (mut open, mut slashes) = (false, 0);
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' {
            slashes += 1;
            continue;
        }
        // (an odd number of backslashes before it makes a quote plain text)
        if c == '"' && slashes % 2 == 0 && !(open && chars.next_if_eq(&'"').is_some()) {
            open = !open;
        }
        slashes = 0;
    }
    open
}

/// A shortcut's own arguments with a quote they leave open closed at their end, so that what is put after them is not read as a part of
/// the last one. Which way the program splits its command line is not known: a text that Windows' splitting and a C program's do not
/// both see closed (`"a""`, where a dropped name's spaces then made arguments of their own) is refused.
#[cfg(windows)]
fn closed(own: &str) -> anyhow::Result<String> {
    let apart = |text: &str| -> anyhow::Result<bool> {
        let (alone, followed) = (split_arguments(text)?, split_arguments(&format!("{text} next"))?);
        Ok(!quote_open_for_c(text) && followed.len() == alone.len() + 1 && followed.last().is_some_and(|a| a == "next"))
    };
    if apart(own)? {
        return Ok(own.to_string());
    }
    // (backslashes right before a quote are doubled, or they would escape it)
    let slashes = own.len() - own.trim_end_matches('\\').len();
    let text = format!("{own}{}\"", "\\".repeat(slashes));
    anyhow::ensure!(apart(&text)?, "Invalid command arguments");
    Ok(text)
}

/// [`closed`] for a text cmd reads, where every quote opens or closes and a backslash before it means nothing. Not so a quote after a
/// caret: [`cmd_keeps_quotes`] tells.
#[cfg(windows)]
fn closed_for_cmd(own: &str) -> String {
    if own.matches('"').count() % 2 == 1 { format!("{own}\"") } else { own.to_string() }
}

/// Whether quotes put after `read`, a text cmd reads, are sure to hold what is between them: none is open at its end, and none stands
/// after a caret, which makes it plain text to cmd outside quotes and does nothing inside them (`echo 5^" & rd /s /q old`). cmd drops
/// a CR first, but not from a `%NAME%`. No variable may change them either ([`variables_change_quotes`]).
#[cfg(windows)]
fn cmd_keeps_quotes(read: &str) -> bool {
    let without_breaks = read.replace(['\r', '\n'], "");
    read.matches('"').count() % 2 == 0 && !without_breaks.contains("^\"")
        && !variables_change_quotes(read, '%') && !variables_change_quotes(&without_breaks, '!')
}

/// Whether what cmd puts in for the variables of `read`, each between two of `mark`, can change which quotes open and which close. A
/// substitution takes the quote written in it away (`echo %PATH:"=% & rd /s /q old`), so no `:` is let through; a value may hold a
/// quote, or a caret that undoes the next one. `!NAME!` counts too: with `/v:on`, or the registry's switch for it, `rd /s /q old!Q!`
/// did the same. A caret in a name is gone by the time `call` or `!` reads it.
/// WHAT THIS DOES NOT SEE: the values are those of this process. Windows makes an administrator's program an environment of its own, and
/// the command can set a variable itself before it uses it.
#[cfg(windows)]
fn variables_change_quotes(read: &str, mark: char) -> bool {
    let mut rest = read;
    while let Some((_, after)) = rest.split_once(mark)
        && let Some((written, next)) = after.split_once(mark)
    {
        let name = written.replace('^', "");
        let value = std::env::var_os(&name);
        // (cmd's own `%CMDCMDLINE%` is its whole line, quotes and all)
        if name.contains(':') || name.eq_ignore_ascii_case("cmdcmdline") || value.as_ref().is_some_and(|v| v.to_string_lossy().contains(['"', '^'])) {
            return true;
        }
        // cmd leaves a name it does not know as it stands, and the mark at its end may begin the next one
        rest = if value.is_some() && name == written { next } else { after };
    }
    false
}

/// Where in `text`, arguments for cmd, the switch is that starts a command (`/r` is `/c`). Switches may be written together (`/d/c`).
#[cfg(windows)]
fn command_switch(text: &str) -> Option<usize> {
    text.match_indices('/').map(|(i, _)| i).find(|&i| {
        let token = text[..i].rfind(char::is_whitespace).map_or(0, |space| space + 1);
        text[token..].starts_with('/') && text[i + 1..].starts_with(['c', 'C', 'k', 'K', 'r', 'R'])
    })
}

/// Whether cmd, running in `dir`, takes `name` in quotes as a program's name and not as a command line.
#[cfg(windows)]
fn names_a_program(name: &str, dir: &Path) -> bool {
    let line = rf_core::addrcmd::CommandLine { program: name.to_string(), args: String::new() };
    name.contains(['\\', '/', ' ']) && rf_win::runfind::find(&[line], dir).is_some()
}

/// `command` as cmd reads it when it takes the first and the last quote of a command line away.
#[cfg(windows)]
fn without_outer_quotes(command: &str) -> String {
    let rest = command.strip_prefix('"').unwrap_or(command);
    rest.rfind('"').map_or_else(|| rest.to_string(), |last| format!("{}{}", &rest[..last], &rest[last + 1..]))
}

/// Where `read`, a text cmd reads, has the folder it starts in put in: at the mark of a `%CD%`, a `%__CD__%` (that folder with a
/// backslash) or a `%=C:%` (the folder of a drive), whole or a part of it (`%CD:~3%`), and the same between two `!`. A caret and a line
/// break in the name do not count: `call` and `!` read it without them.
#[cfg(windows)]
fn start_folder_in(read: &str) -> Vec<usize> {
    read.match_indices(['%', '!']).filter(|(at, mark)| {
        let name = read[at + 1..].chars().filter(|c| !matches!(c, '^' | '\r' | '\n')).take(7).collect::<String>().to_lowercase();
        let named = ["cd", "__cd__"].iter().filter_map(|n| name.strip_prefix(n)).any(|after| after.starts_with(mark) || after.starts_with(':'));
        named || name.starts_with('=') && name.chars().nth(2) == Some(':')
    }).map(|(at, _)| at).collect()
}

/// Whether quotes are sure to hold the start folder wherever `line`, the arguments cmd gets, puts it in ([`start_folder_in`]). `batch`:
/// the arguments of a batch file, which are not a command and lose no quotes.
#[cfg(windows)]
fn start_folder_is_quoted(line: &str, batch: bool) -> bool {
    let read = match command_switch(line) {
        _ if batch => line.to_string(),
        Some(at) => match line[at + 2..].trim() {
            command if command.starts_with('"') => without_outer_quotes(command),
            command => command.to_string(),
        },
        // (cmd knows its switch in more spellings than we do: `x/c`)
        None => return false,
    };
    let places = start_folder_in(&read);
    places.len() == start_folder_in(line).len() && places.iter().all(|&at| {
        // (the quote that closes it is still to come; a substitution can bring one of its own: `%CD: ="%`)
        let written = read[at + 1..].split(&read[at..at + 1]).next().unwrap_or_default();
        !written.contains('"') && cmd_keeps_quotes(&format!("{}\"", &read[..at]))
    })
}

/// Refuses `line`, the arguments made for `exe`, when cmd reads it and puts in the name of the folder it starts in, `dir`, where that
/// name would be run or split. The name is held to what [`refusal`] asks of a path in the same place: a character cmd acts on is refused
/// in quotes too, since `start "" "%CD%\x.bat"` and `/c "%CD%\x.bat"` in a folder `a&md x` ran `md` (tried).
/// WHAT THIS DOES NOT SEE: a folder the command goes to itself, or one it reads another way (`for %i in (.) do del %~fi`).
#[cfg(windows)]
fn check_start_folder(exe: &Path, own: &str, arguments: &[Arg], dir: &Path, line: &[Piece]) -> anyhow::Result<()> {
    let (existing, batch) = (split_arguments(own)?, is_batch(exe));
    let by_another = cmd_by_another(exe, &command_text(&existing, arguments));
    if !(is_cmd(exe) || batch || by_another) {
        return Ok(());
    }
    // (the standard library escapes the `%` of a batch file's arguments: only the shortcut's own are read)
    let read = line.iter().filter_map(|piece| match piece {
        Piece::Written(text) => Some(text.to_string_lossy().into_owned()),
        Piece::Argument(_) if batch && !by_another => None,
        Piece::Argument(value) => Some(quoted_by_std(&value.to_string_lossy())),
    }).collect::<Vec<_>>().join(" ");
    if start_folder_in(&read).is_empty() {
        return Ok(());
    }
    let folder = std::path::absolute(dir)?;
    let name = folder.to_string_lossy();
    if plain_to_shells(&name) {
        return Ok(());
    }
    let with_folder: Vec<Arg> = arguments.iter().cloned().chain([Arg::Path(folder.clone().into())]).collect();
    let held = !splits_for_cmd(&name) || start_folder_is_quoted(&read, batch);
    anyhow::ensure!(held && refusal(exe, &existing, &with_folder).is_none(), Refused::StartFolder);
    Ok(())
}

/// The arguments of a shortcut to cmd (`own`) as they go before the dropped files, when they have a command to run (`/c`, `/k`): what
/// comes up to the command, and the command. The line then ends with one more quote. Of a command that begins with a quote and holds
/// more than one pair cmd takes the first and the last away, so `/c "C:\a b\x.bat"` with a file behind it ran nothing. With `/s` it
/// takes away exactly the outer pair put here, and the command inside stays what it was. `dir`: where the command runs.
#[cfg(windows)]
fn cmd_with_files(own: &str, dir: &Path) -> Option<(String, String)> {
    let at = command_switch(own)?;
    let (before, switch, command) = (&own[..at], &own[at..at + 2], own[at + 2..].trim());
    // what cmd would make of the command alone: a program's name in quotes keeps them, else the first and the last quote go
    let quoted = command.strip_prefix('"').map(|rest| rest.split('"').next().unwrap_or_default());
    let command = match quoted {
        Some(name) if !names_a_program(name, dir) => without_outer_quotes(command),
        _ => command.to_string(),
    };
    Some((format!("{before} /s {switch} \""), closed_for_cmd(&command)))
}

/// [`cmd_with_files`] for the arguments typed in a custom command, already split: `/c "C:\a b\x.bat" {selection}` ran `C:\a`. The word
/// after the switch stays in quotes when it is a program's name; else it is a command line (`"del /q"`) and stands without them.
/// `None` when no command is started.
#[cfg(windows)]
fn cmd_as_typed(arguments: &[Arg], dir: &Path) -> anyhow::Result<Option<Vec<Piece>>> {
    let Some((at, text, switch)) = arguments.iter().enumerate().find_map(|(i, a)| match a {
        Arg::Text(t) => t.to_str().and_then(|t| Some((i, t, command_switch(t)?))),
        _ => None,
    }) else { return Ok(None) };
    let attached = text[switch + 2..].trim();
    let mut rest = &arguments[at + 1..];
    let mut word = attached;
    if attached.is_empty() {
        match rest {
            [] => return Ok(None),
            [Arg::Text(first), after @ ..] => {
                let Some(first) = first.to_str() else { return Ok(None) };
                (word, rest) = (first, after);
            }
            _ => {}
        }
    }
    let command = if names_a_program(word, dir) { format!("\"{word}\"") } else { closed_for_cmd(word) };
    let mut line: Vec<Piece> = arguments[..at].iter().map(piece_for_cmd).collect();
    line.push(Piece::Written(format!("{} /s {} \"", &text[..switch], &text[switch..switch + 2]).into()));
    let files = pieces_for_cmd(&command, rest)?;
    if !command.is_empty() {
        line.push(Piece::Written(command.into()));
    }
    line.extend(files);
    line.push(Piece::Written("\"".into()));
    Ok(Some(line))
}

pub(crate) fn accepts_program(path: &Path) -> bool {
    path.extension().is_some_and(|e| ["exe", "com", "bat", "cmd", "lnk"].iter().any(|ext| e.eq_ignore_ascii_case(ext)))
}

fn is_shortcut(path: &Path) -> bool {
    path.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk"))
}

/// Whether files dropped on `path` go to its type's drop handler, as Explorer gives them (a Python script runs with them, a zip takes
/// them in; issue 865). Programs and shortcuts are not asked here: [`accepts_program`] starts them itself. Remembered per extension
/// for a minute: every row of the list asks while it is drawn, and a type installed meanwhile is seen soon enough.
pub(crate) fn takes_drops(path: &Path) -> bool {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    use std::time::{Duration, Instant};
    static SEEN: OnceLock<Mutex<HashMap<String, (bool, Instant)>>> = OnceLock::new();
    let Some(ext) = path.extension().map(|e| e.to_string_lossy().to_lowercase()) else { return false };
    let mut seen = SEEN.get_or_init(Default::default).lock().unwrap_or_else(|p| p.into_inner());
    if let Some(&(yes, at)) = seen.get(&ext)
        && at.elapsed() < Duration::from_secs(60)
    {
        return yes;
    }
    let yes = rf_win::fileactions::has_drop_handler(path);
    seen.insert(ext, (yes, Instant::now()));
    yes
}

/// Why a program is not given the paths: its own command line would run a part of a file's name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refused {
    Cmd,
    PowerShell,
    /// Windows Terminal, WSL or Bash.
    OtherShell,
    /// The folder inside a longer argument of a command a shell reads: a space in its name is enough to change what the command does.
    FolderInText,
    /// The folder the command starts in, which cmd puts into the line itself (`%CD%`).
    StartFolder,
    /// The same folder where Bash reads its name from `$PWD` and splits it.
    StartFolderInSh,
    /// A character cmd acts on, in what an administrator's batch file would get.
    ElevatedBatch,
    /// The folder the command starts in is one cmd leaves for Windows' own ([`cmd_leaves`]); of custom commands only.
    NetworkFolder,
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Refused::Cmd => tx("Bu bağımsız değişkenleri doğrudan bir .bat veya .cmd dosyasına verin.", "Pass these arguments directly to a .bat or .cmd file."),
            Refused::PowerShell => tx("Dosya yollarını geçirmek için PowerShell -File kullanın.", "Use PowerShell -File to pass file paths."),
            Refused::OtherShell => tx(
                "Bir adda veya yolda Windows Terminal, WSL veya Bash'in komut sayabileceği bir karakter var (; $ ` & |).",
                "A name or path has a character that Windows Terminal, WSL or Bash could take as a command (; $ ` & |).",
            ),
            Refused::FolderInText => tx(
                "Bu komutu bir kabuk okuyor; {folder} daha uzun bir metnin içinde kullanılamaz. Çalışma klasörünü kullanın veya {folder} değerini ayrı bir bağımsız değişken yapın.",
                "A shell reads this command, so {folder} cannot be part of a longer text. Use the working folder, or {folder} as an argument of its own.",
            ),
            Refused::StartFolder => tx(
                "Komut %CD% kullanıyor ve başlayacağı klasörün adında cmd'nin komut sayabileceği veya metni böleceği bir karakter var. Boşluk için \"%CD%\" değerini tırnak içine alın; & | < > ^ % ! için komutu başka bir klasörde başlatın.",
                "The command uses %CD%, and the folder it starts in has a character in its name that cmd could take as a command or split at. For a space, put \"%CD%\" in quotes; for & | < > ^ % ! start the command in another folder.",
            ),
            Refused::StartFolderInSh => tx(
                "Komut $PWD (veya pwd) kullanıyor ve başlayacağı klasörün adında Bash, sh veya WSL'nin metni böleceği bir karakter var; komut başka bir klasörde çalışabilirdi. Bash'in kendisinde \"$PWD\" değerini tırnak içine alın; WSL için veya Bash'i başka bir program başlatıyorsa komutu başka bir klasörde başlatın.",
                "The command uses $PWD (or pwd), and the folder it starts in has a character in its name that Bash, sh or WSL could split at, so the command could act on another folder. For Bash itself, put \"$PWD\" in quotes; for WSL, or where another program or shell comes between, start the command in another folder.",
            ),
            Refused::ElevatedBatch => tx(
                "Yönetici olarak çalışan bir toplu iş dosyasına şu karakterleri içeren bir ad, yol veya metin verilemez: & | < > ^ % ! \"",
                "A batch file that runs as administrator cannot be given a name, path or text with one of these characters: & | < > ^ % ! \"",
            ),
            Refused::NetworkFolder => tx(
                "cmd ve toplu iş dosyaları bir ağ klasöründe (\\\\sunucu\\paylaşım) başlayamaz; komut onun yerine Windows klasöründe çalışırdı. Ağ klasörüne bir sürücü harfi verin veya komuta başka bir çalışma klasörü seçin.",
                "cmd and batch files cannot start in a network folder (\\\\server\\share); the command would run in the Windows folder instead. Give the network folder a drive letter, or choose another working folder for the command.",
            ),
        })
    }
}

impl std::error::Error for Refused {}

fn is_cmd(exe: &Path) -> bool {
    exe.file_stem().is_some_and(|s| s.eq_ignore_ascii_case("cmd")) && !is_batch(exe)
}

/// A batch file, which cmd runs: the standard library quotes and escapes the arguments it gets one by one.
fn is_batch(exe: &Path) -> bool {
    exe.extension().is_some_and(|e| e.eq_ignore_ascii_case("bat") || e.eq_ignore_ascii_case("cmd"))
}

/// Whether cmd, started in `dir`, runs in `C:\Windows` instead: it takes every folder that begins with two slashes for a network folder,
/// `\\?\C:\x` too, and only prints that it does.
fn cmd_leaves(dir: &Path) -> bool {
    dir.to_string_lossy().chars().take_while(|c| matches!(c, '\\' | '/')).count() > 1
}

/// The characters of a path that cmd acts on, some of them even in quotes.
const FOR_CMD: &[char] = &['&', '|', '<', '>', '^', '%', '!', '"', '\r', '\n'];
/// Those a Unix shell acts on besides, in double quotes too, and the one that ends a command (for Windows Terminal as well).
const FOR_BASH: &[char] = &['$', '`', ';'];

/// Whether cmd splits its line at a character of `path` that stands in no quotes: a space of any kind (U+00A0 and U+3000 were tried
/// too), or one of `,;=()`.
fn splits_for_cmd(path: &str) -> bool {
    path.contains(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '=' | '(' | ')'))
}

/// Whether no shell acts on `path` or splits it, however often it is read.
fn plain_to_shells(path: &str) -> bool {
    path.chars().all(|c| c.is_alphanumeric() || matches!(c, '\\' | '/' | ':' | '.' | '-' | '_' | '~'))
}

fn is_powershell(name: &str) -> bool {
    matches!(name, "powershell" | "pwsh" | "pwsh-preview")
}

/// The shells, and the programs that start one, that `text` names (lower case, without quotes and carets), each with what follows it.
/// A folder (`cmd\x`), another file (`run.cmd`) or a longer word (`--cmd-line`) is not one.
fn shells_in(text: &str) -> Vec<(&'static str, &str)> {
    const NAMES: [&str; 9] = ["cmd", "comspec", "conhost", "wt", "wsl", "bash", "powershell", "pwsh", "pwsh-preview"];
    NAMES.into_iter().flat_map(|name| places_of(name, text).into_iter().map(move |after| (name, after))).collect()
}

/// What follows each place where `text` names the program `name`, read as [`shells_in`] says.
fn places_of<'a>(name: &str, text: &'a str) -> Vec<&'a str> {
    let in_word = |c: char| c.is_alphanumeric() || matches!(c, '_' | '-' | '.');
    text.match_indices(name).filter_map(|(at, _)| {
        let (before, after) = (&text[..at], &text[at + name.len()..]);
        let after = after.strip_prefix(".exe").unwrap_or(after);
        // (cmd takes a command written against its switch: `/cpowershell`)
        let starts = !before.ends_with(in_word) || ["/c", "/k", "/r"].iter().any(|switch| before.ends_with(switch));
        (starts && !after.starts_with(|c| in_word(c) || c == '\\')).then_some(after)
    }).collect()
}

/// `text` as [`shells_in`] reads it; cmd drops quotes and carets inside a name (`p^ower"shell"`).
fn plain_text(text: &OsStr) -> String {
    text.to_string_lossy().to_lowercase().replace(['"', '^'], "")
}

/// The text of the command line for [`shells_in`], a word in place of each path.
fn command_text(existing: &[OsString], arguments: &[Arg]) -> String {
    let words = existing.iter().map(|t| plain_text(t)).chain(arguments.iter().map(|a| match a {
        Arg::Text(text) | Arg::Mixed { text, .. } => plain_text(text),
        Arg::Path(_) => "{path}".to_string(),
    }));
    words.collect::<Vec<_>>().join(" ")
}

/// Whether `exe` starts cmd with `text` ([`command_text`]) as its arguments: it is named there, or conhost or Windows Terminal is given a
/// batch file, which cmd runs.
fn cmd_by_another(exe: &Path, text: &str) -> bool {
    let named = shells_in(text);
    let stem = exe.file_stem().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
    let runs = |shell: &str| stem == shell || named.iter().any(|(name, _)| *name == shell);
    named.iter().any(|(name, _)| matches!(*name, "cmd" | "comspec"))
        || (runs("wt") || runs("conhost")) && (text.contains(".bat") || text.contains(".cmd"))
}

/// Whether `text` may name the folder a Unix shell starts in: `$PWD`, `${PWD}`, `$OLDPWD`, `$DIRSTACK`, `$(pwd)`. Asked where nobody
/// can tell how the text is read, so quotes, carets and joined lines do not hide it.
fn may_name_start_folder(text: &str) -> bool {
    let text = text.replace("\\\n", "").replace(['"', '^', '\r'], "");
    text.contains("DIRSTACK") || text.contains(['$', '`']) && text.to_lowercase().contains("pwd")
}

/// Whether a Unix shell that reads `text` splits the name of the folder it starts in: a `$PWD` (or `$OLDPWD`, `$DIRSTACK`, `$(pwd)`)
/// stands outside double quotes, or in a `$(…)` that does. Text in single quotes, or behind a backslash, is counted too, since `trap`
/// and other programs run it later. What this reading cannot follow (backticks, a here-document, a comment, `case`, `$'…'`, joined
/// lines) counts as split.
fn sh_splits_start_folder(text: &str) -> bool {
    #[derive(PartialEq)]
    enum In {
        Quotes,
        /// `${…}`: quoted when what it stands in is.
        Braces,
        /// `$(…)`: a text of its own, whose outcome is split unless quotes stand around it.
        Command,
        Group,
    }
    fn variable(rest: &str) -> bool {
        let Some(name) = rest.strip_prefix('$') else { return false };
        let name = name.strip_prefix('{').map_or(name, |name| name.trim_start_matches(['#', '!']));
        ["PWD", "OLDPWD", "DIRSTACK"].iter().filter_map(|n| name.strip_prefix(n)).any(|after| !after.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_'))
    }
    let held = |levels: &[In]| levels.split(|l| *l == In::Command).all(|part| part.contains(&In::Quotes));

    if !may_name_start_folder(text) {
        return false;
    }
    if ["\\\n", "\r", "`", "<<", "esac"].iter().any(|unclear| text.contains(unclear)) {
        return true;
    }
    let (mut levels, mut at) = (Vec::new(), 0);
    while let Some(c) = text[at..].chars().next() {
        let (before, rest) = (text[..at].chars().next_back(), &text[at..]);
        at += c.len_utf8();
        if variable(rest) && !held(&levels) {
            return true;
        }
        match (c, levels.last()) {
            ('\\', _) => {
                if variable(&text[at..]) {
                    return true;
                }
                at += text[at..].chars().next().map_or(0, char::len_utf8);
            }
            ('"', Some(In::Quotes)) | ('}', Some(In::Braces)) | (')', Some(In::Command | In::Group)) => {
                levels.pop();
            }
            ('"', _) => levels.push(In::Quotes),
            ('$', _) if rest.starts_with("$(") => {
                levels.push(In::Command);
                at += 1;
            }
            ('$', _) if rest.starts_with("${") => {
                levels.push(In::Braces);
                at += 1;
            }
            // (the rest is about text outside quotes)
            (_, Some(In::Quotes)) => {}
            ('$', _) if rest.starts_with("$'") => return true,
            ('\'', Some(In::Braces)) => return true,
            ('\'', _) => match text[at..].split_once('\'') {
                Some((literal, _)) if !may_name_start_folder(literal) => at += literal.len() + 1,
                _ => return true,
            },
            (_, Some(In::Braces)) => {}
            ('(', _) => levels.push(In::Group),
            ('#', _) if before.is_none_or(|b| b.is_whitespace() || matches!(b, ';' | '&' | '|' | '(' | ')' | '<' | '>')) => return true,
            ('p' | 'P', _) => {
                let word = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '$');
                let names = rest.get(..3).is_some_and(|w| w.eq_ignore_ascii_case("pwd")) && !rest[3..].starts_with(word) && !before.is_some_and(word);
                if names && let Some(command) = levels.iter().rposition(|l| *l == In::Command) && !held(&levels[..command]) {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}

/// Whether a Unix shell may take a `.` in `text` for its command of that name, which runs a file's text as `source` does. It is a folder
/// (`find . -name x`) only where a plain command word stands before it, with no quote left open between them.
fn dot_command(text: &str) -> bool {
    const BEFORE_A_COMMAND: [&str; 11] = ["if", "elif", "then", "else", "do", "while", "until", "time", "command", "builtin", "coproc"];
    let quote = |c: char| matches!(c, '"' | '\'');
    let text = text.replace("\\\n", "");
    text.match_indices('.').any(|(at, _)| {
        let before = text[..at].trim_end_matches(|c| quote(c) || c == '\\');
        let start = before.rfind(['\n', '\r', ';', '&', '|', '(', ')', '{', '}', '`']).map_or(0, |i| i + 1);
        let command = &before[start..];
        let stands_alone = (command.is_empty() || command.ends_with(char::is_whitespace))
            && text[at + 1..].trim_start_matches(quote).starts_with(|c: char| c.is_whitespace() || matches!(c, '<' | '>'));
        let first = command.split_whitespace().find(|word| *word != "!" && !BEFORE_A_COMMAND.contains(word));
        let plain = first.is_some_and(|word| word.starts_with(|c: char| c.is_alphabetic() || matches!(c, '/' | '.' | '~')) && plain_to_shells(word));
        stands_alone && !(plain && command.matches(quote).count() % 2 == 0)
    })
}

/// Refuses a command whose text a Unix shell (bash, sh, wsl) reads with the name of the folder it starts in, `dir`, where the shell
/// would split that name: `bash -c "rm -r $PWD/old"` in a folder `docs y` deleted the folder `docs` beside it, and in `docs[1]` the
/// name stands for `docs1`. Double quotes hold it where bash or sh is the program itself. They do not count for wsl, which hands its
/// line on as it is written, nor where the text is read more than once (another program or shell between, `eval`, `source`, an alias): the
/// name is a part of the text by then, and any character that is not plain is refused.
/// WHAT THIS DOES NOT SEE: a copy of the name the command makes itself (`d="$PWD"; rm -r $d`), other programs that tell the folder
/// (`$(realpath .)`), and a script file's own text.
fn check_start_folder_for_sh(exe: &Path, existing: &[OsString], arguments: &[Arg], dir: &Path) -> anyhow::Result<()> {
    const UNIX: [&str; 3] = ["bash", "sh", "wsl"];
    const READ_AGAIN: [&str; 5] = ["eval", "trap", "source", "alias", "bash_aliases"];
    let stem = exe.file_stem().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
    let text = command_text(existing, arguments);
    let (is_unix, names_unix) = (UNIX.contains(&stem.as_str()), UNIX.iter().any(|name| !places_of(name, &text).is_empty()));
    if !(is_unix || names_unix) {
        return Ok(());
    }
    let texts: Vec<_> = existing.iter().chain(arguments.iter().filter(|a| !matches!(a, Arg::Path(_))).map(Arg::value)).map(|t| t.to_string_lossy()).collect();
    if !texts.iter().any(|t| may_name_start_folder(t)) {
        return Ok(());
    }
    // (Windows' own bash.exe is wsl under another name)
    let of_windows = exe.parent().and_then(Path::file_name).is_some_and(|n| ["system32", "sysnative", "windowsapps"].iter().any(|w| n.eq_ignore_ascii_case(w)));
    let read_again = !is_unix || names_unix || stem != "wsl" && of_windows || !shells_in(&text).is_empty() || READ_AGAIN.iter().any(|name| !places_of(name, &text).is_empty())
        || dot_command(&texts.join("\n"));
    let folder = std::path::absolute(dir)?;
    let name = folder.to_string_lossy();
    let split = if read_again {
        !plain_to_shells(&name)
    } else {
        // (Git's bash reads a quote in an argument that stands in no quotes itself its own way: `'ls` takes the next arguments in)
        let quotes_count = stem != "wsl" && !texts.iter().any(|t| t.contains(['\'', '"']) && !t.contains([' ', '\t']));
        name.contains(|c: char| c.is_whitespace() || matches!(c, '[' | '*' | '?' | '(')) && (!quotes_count || texts.iter().any(|t| sh_splits_start_folder(t)))
    };
    anyhow::ensure!(!split, Refused::StartFolderInSh);
    Ok(())
}

/// Whether `exe`, started with `existing` (a shortcut's own arguments) and then `arguments`, would run a part of a path as a command.
/// Command can quote paths for an executable or a batch file. Explicit shell command
/// evaluation has its own syntax and must not interpret characters from filenames: cmd gets
/// the paths in double quotes, and a path with a character that would reach cmd's parsing
/// even there is refused. The same goes for a batch file whose shortcut has a caret, a variable or a line break in its own arguments:
/// they go to cmd as written, and these can change which quotes open and which close, the ones around a path included.
/// Where another program starts cmd, no quotes around a path are sure to arrive: `conhost cmd /c del` with a file "x,victim.txt" deleted
/// victim.txt. A path with a character that cmd splits its line at ([`splits_for_cmd`]) is refused there, and where cmd is the program
/// but the text before the path leaves its quotes in doubt ([`cmd_keeps_quotes`], asked while the line is made). PowerShell started by another
/// program or by cmd gets no path at all without `-File`: it reads the whole text again, and a space or a comma is enough.
/// The shell may also be started by another program: conhost, Windows Terminal, wsl and bash are looked at as shells themselves, and a
/// shell named in the arguments of any program ([`shells_in`]) counts like one that is the program.
/// WHAT THIS DOES NOT SEE: shells are known by name only. A copy of cmd under another name, a shell behind a variable of the user's, and
/// a script or a program not listed here that hands its arguments to a shell get the paths unchecked.
/// A folder inside a longer argument is refused where a shell reads the command, whatever its name: no quotes can be put around it.
fn refusal(exe: &Path, existing: &[OsString], arguments: &[Arg]) -> Option<Refused> {
    let paths: Vec<_> = arguments.iter().filter(|a| !matches!(a, Arg::Text(_))).map(|a| a.value().to_string_lossy()).collect();
    if paths.is_empty() {
        return None;
    }
    let holds = |characters: &[char]| paths.iter().any(|p| p.contains(characters));
    let stem = exe.file_stem().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
    let text = command_text(existing, arguments);
    let named = shells_in(&text);
    let runs = |shell: &str| stem == shell || named.iter().any(|(name, _)| *name == shell);

    if let Some(first) = arguments.iter().position(|a| matches!(a, Arg::Mixed { .. })) {
        let in_token = arguments.iter().any(|a| matches!(a, Arg::Mixed { text, .. } if !shells_in(&plain_text(text)).is_empty()));
        // (`-File` has to come before the folder: Windows PowerShell runs what it does not know as a command, `-d={folder}` too)
        let before: Vec<String> = existing.iter().chain(arguments[..first].iter().map(Arg::value)).map(|a| a.to_string_lossy().into_owned()).collect();
        let by_powershell = is_powershell(&stem) && !powershell_runs_a_file(&stem, &before)
            || named.iter().any(|(name, after)| {
                is_powershell(name) && !powershell_runs_a_file(name, &after.split_whitespace().take_while(|word| !word.contains("{folder}")).map(str::to_string).collect::<Vec<_>>())
            });
        if in_token || by_powershell || ["cmd", "comspec", "conhost", "wt", "wsl", "bash"].into_iter().any(runs) {
            return Some(Refused::FolderInText);
        }
    }

    // (Windows Terminal alone only takes its own `;` out of a path)
    let cmd_by_another = cmd_by_another(exe, &text);
    let by_cmd = cmd_by_another || ["cmd", "conhost"].into_iter().any(runs)
        || is_batch(exe) && existing.iter().any(|a| a.to_string_lossy().contains(['^', '%', '\r', '\n']));
    if by_cmd && holds(FOR_CMD) || cmd_by_another && paths.iter().any(|p| splits_for_cmd(p)) {
        return Some(Refused::Cmd);
    }
    let by_bash = ["wsl", "bash"].into_iter().any(runs);
    if by_bash && holds(FOR_CMD) || (by_bash || runs("wt")) && holds(FOR_BASH) {
        return Some(Refused::OtherShell);
    }
    let powershell_reads_paths = named.iter().any(|(name, after)| {
        is_powershell(name) && !powershell_runs_a_file(name, &after.split_whitespace().map(str::to_string).collect::<Vec<_>>())
    });
    if powershell_reads_paths {
        return Some(Refused::PowerShell);
    }
    if is_powershell(&stem) {
        let all: Vec<String> = existing
            .iter()
            .chain(arguments.iter().map(Arg::value))
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        if !powershell_runs_a_file(&stem, &all) {
            return Some(Refused::PowerShell);
        }
    }
    None
}

/// Starts an executable or a batch script, or returns the directory a shortcut points to.
/// Run off the UI thread. Paths are passed as individual arguments, a shortcut's own text as it is.
pub(crate) fn launch(program: PathBuf, arguments: Vec<Arg>, folders: Folders, rights: Rights) -> anyhow::Result<Option<PathBuf>> {
    if is_shortcut(&program) {
        let shortcut = rf_win::shortcut::resolve(&program)?;
        if shortcut.target.is_dir() {
            return Ok(Some(shortcut.target));
        }
        start(&shortcut.target, &shortcut.args, &arguments, &Folders { shortcut: Some(shortcut.working_dir), ..folders }, rights)?;
    } else {
        start(&program, "", &arguments, &folders, rights)?;
    }
    Ok(None)
}

/// Starts `exe` with a shortcut's own arguments (`own`, passed as the shortcut holds them: a program may read its command line its
/// own way, `/select,"C:\a b"`; split only to be looked at by [`refusal`]) and then `arguments`. Files dropped on a program and
/// custom commands all end here, so that none goes round [`refusal`]: a caller that reads the shortcut itself (the desktop) calls
/// this one.
pub(crate) fn start(exe: &Path, own: &str, arguments: &[Arg], folders: &Folders, rights: Rights) -> anyhow::Result<()> {
    start_by(exe, own, arguments, folders, rights, |command| command.spawn().map(drop), rf_win::shell::run_elevated_line)
}

/// [`start`] with the two ways to start a program given: as the user, and as administrator (the program, its argument line, the
/// folder). Both get only what passed the same checks.
fn start_by(
    exe: &Path,
    own: &str,
    arguments: &[Arg],
    folders: &Folders,
    rights: Rights,
    spawn: impl FnOnce(&mut std::process::Command) -> std::io::Result<()>,
    elevate: impl FnOnce(&Path, &str, &Path) -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    const ERROR_ELEVATION_REQUIRED: i32 = 740;
    let existing = split_arguments(own)?;
    // (a shortcut that points at a shortcut: Windows would follow it by itself when asked for administrator rights, past the checks)
    anyhow::ensure!(exe.is_absolute() && accepts_program(exe) && !is_shortcut(exe) && rf_win::runfind::is_program_file(exe),
        "{}", tx("Program bulunamadı.", "Program not found."));
    if let Some(why) = refusal(exe, &existing, arguments) {
        return Err(why.into());
    }
    let read_by_cmd = is_cmd(exe) || is_batch(exe) || cmd_by_another(exe, &command_text(&existing, arguments));
    let folder = |elevated| {
        let dir = folders.pick(exe, elevated)?;
        // (files dropped on a program: nobody chose a folder there, and a batch file on a share takes them as it does from Explorer)
        anyhow::ensure!(rights == Rights::AsUser || !(read_by_cmd && cmd_leaves(&dir)), Refused::NetworkFolder);
        check_start_folder_for_sh(exe, &existing, arguments, &dir)?;
        anyhow::Ok(dir)
    };
    let as_administrator = || {
        let dir = folder(true)?;
        let (program, line) = elevated_line(exe, own, &existing, arguments, &dir)?;
        elevate(&program, &line, &dir)
    };
    if rights == Rights::Administrator {
        return as_administrator();
    }
    let dir = folder(false)?;
    let mut command = std::process::Command::new(exe);
    #[cfg(not(windows))]
    command.args(&existing).args(arguments.iter().map(Arg::value));
    #[cfg(windows)]
    for piece in pieces(exe, own, arguments, &dir)? {
        use std::os::windows::process::CommandExt as _;
        match piece {
            Piece::Written(text) => command.raw_arg(text),
            Piece::Argument(value) => command.arg(value),
        };
    }
    command.current_dir(dir);
    match spawn(&mut command) {
        Err(e) if e.raw_os_error() == Some(ERROR_ELEVATION_REQUIRED) => {
            anyhow::ensure!(rights == Rights::AskIfNeeded, "{}", tx(
                "Bu program yönetici izni istiyor; üzerine dosya bırakılarak başlatılamaz.",
                "This program asks for administrator rights, so it cannot be started by dropping files on it.",
            ));
            as_administrator()
        }
        started => Ok(started?),
    }
}

/// A piece of a program's command line: text that stands there as written, or an argument still to be quoted.
#[cfg(windows)]
enum Piece {
    Written(OsString),
    Argument(OsString),
}

#[cfg(windows)]
fn piece_for_cmd(argument: &Arg) -> Piece {
    match argument {
        Arg::Path(p) => Piece::Written(quoted_for_cmd(p)),
        a => Piece::Argument(a.value().clone()),
    }
}

/// [`piece_for_cmd`] for the arguments that follow `read` in the command cmd runs. A path it would split outside quotes
/// ([`splits_for_cmd`]) is refused where the quotes before it do not surely leave its own in force ([`cmd_keeps_quotes`]).
#[cfg(windows)]
fn pieces_for_cmd(read: &str, arguments: &[Arg]) -> anyhow::Result<Vec<Piece>> {
    let mut read = read.to_string();
    arguments.iter().map(|argument| {
        if !matches!(argument, Arg::Path(_)) {
            read += &format!(" {}", quoted_by_std(&argument.value().to_string_lossy()));
        } else if splits_for_cmd(&argument.value().to_string_lossy()) && !cmd_keeps_quotes(&read) {
            return Err(Refused::Cmd.into());
        }
        Ok(piece_for_cmd(argument))
    }).collect()
}

/// `argument` as `std::process::Command` writes it into a line. An administrator's line is made here and has to be the ordinary one:
/// quotes around an argument for the quote in it alone (`rf_win::shell::command_line` puts them) say the same to a program, but turn
/// over what cmd takes for quoted, and an `&` in it ran.
#[cfg(windows)]
fn quoted_by_std(argument: &str) -> String {
    let around = if argument.is_empty() || argument.contains([' ', '\t']) { "\"" } else { "" };
    let (mut out, mut slashes) = (String::from(around), 0);
    for c in argument.chars() {
        if c == '"' {
            out.push_str(&"\\".repeat(slashes + 1));
        }
        slashes = if c == '\\' { slashes + 1 } else { 0 };
        out.push(c);
    }
    if !around.is_empty() {
        out.push_str(&"\\".repeat(slashes));
    }
    out + around
}

/// The command line after the program's name, a space between the pieces. `dir`: where it runs. What cmd reads of it gets no folder
/// name it would act on ([`check_start_folder`]).
#[cfg(windows)]
fn pieces(exe: &Path, own: &str, arguments: &[Arg], dir: &Path) -> anyhow::Result<Vec<Piece>> {
    let line = line_for(exe, own, arguments, dir)?;
    check_start_folder(exe, own, arguments, dir, &line)?;
    Ok(line)
}

#[cfg(windows)]
fn line_for(exe: &Path, own: &str, arguments: &[Arg], dir: &Path) -> anyhow::Result<Vec<Piece>> {
    let to_cmd = is_cmd(exe);
    if to_cmd && command_switch(own).is_none() && let Some(typed) = cmd_as_typed(arguments, dir)? {
        let own = Some(own.trim()).filter(|own| !own.is_empty()).map(|own| Piece::Written(closed_for_cmd(own).into()));
        return Ok(own.into_iter().chain(typed).collect());
    }
    // the shortcut's own: what comes before its command (cmd only), and the text cmd or the program reads before the files
    let (before, text) = if own.trim().is_empty() {
        Default::default()
    } else if arguments.is_empty() {
        (String::new(), own.to_string())
    } else if to_cmd && let Some(parts) = cmd_with_files(own, dir) {
        parts
    } else if to_cmd || is_batch(exe) {
        (String::new(), closed_for_cmd(own))
    } else {
        (String::new(), closed(own)?)
    };
    let files = if to_cmd {
        pieces_for_cmd(&text, arguments)?
    } else {
        // (the standard library quotes a batch file's arguments for cmd, the user's text too: only the shortcut's own can undo that)
        anyhow::ensure!(!is_batch(exe) || cmd_keeps_quotes(&text) || !arguments.iter().any(|a| !matches!(a, Arg::Text(_)) && splits_for_cmd(&a.value().to_string_lossy())), Refused::Cmd);
        arguments.iter().map(|a| Piece::Argument(a.value().clone())).collect()
    };
    let mut line = Vec::new();
    if !(before.is_empty() && text.is_empty()) {
        line.push(Piece::Written(format!("{before}{text}").into()));
    }
    line.extend(files);
    if !before.is_empty() {
        line.push(Piece::Written("\"".into()));
    }
    Ok(line)
}

/// The program Windows' prompt is asked for, and its argument line. A batch file goes to the system's own cmd.exe with a line made
/// here: Windows' `runas` for batch files is `cmd /C "%1" %*`, where an `&` in a file's name runs a command as administrator.
/// `/d`: no AutoRun command of the user's registry runs with it. When cmd is the program itself it gets `/d` too, before all else, for
/// what follows `/c` is the command.
#[cfg(windows)]
fn elevated_line(exe: &Path, own: &str, existing: &[OsString], arguments: &[Arg], dir: &Path) -> anyhow::Result<(PathBuf, String)> {
    /// The longest line cmd reads.
    const LONGEST: usize = 8191;
    let text = |t: &OsStr| -> anyhow::Result<String> {
        t.to_str().filter(|t| !t.contains('\0')).map(str::to_string)
            .ok_or_else(|| anyhow::anyhow!("{}", tx("Bir yol geçerli Unicode değil; yönetici olarak çalışan bir programa verilemez.", "A path is not valid Unicode and cannot be given to a program that runs as administrator.")))
    };
    text(exe.as_os_str())?;
    if !is_batch(exe) {
        let mut line = pieces(exe, own, arguments, dir)?.iter().map(|piece| match piece {
            Piece::Written(t) => text(t),
            Piece::Argument(t) => Ok(quoted_by_std(&text(t)?)),
        }).collect::<anyhow::Result<Vec<_>>>()?;
        if is_cmd(exe) {
            line.insert(0, "/d".into());
        }
        return Ok((exe.to_path_buf(), line.join(" ")));
    }
    let mut quoted = Vec::new();
    for value in std::iter::once(exe.as_os_str()).chain(existing.iter().chain(arguments.iter().map(Arg::value)).map(OsString::as_os_str)) {
        if text(value)?.contains(FOR_CMD) {
            return Err(Refused::ElevatedBatch.into());
        }
        quoted.push(text(&quoted_for_cmd(value))?);
    }
    let cmd = system_folder()?.join("cmd.exe");
    let line = format!("/e:ON /v:OFF /d /s /c \"{}\"", quoted.join(" "));
    // (before it on the whole line: cmd's own name in quotes and a space)
    anyhow::ensure!(cmd.as_os_str().len() + 3 + line.encode_utf16().count() <= LONGEST, "{}",
        tx("Komut satırı bir toplu iş dosyası için çok uzun. Daha az öğe seçin.", "The command line is too long for a batch file. Select fewer items."));
    Ok((cmd, line))
}

/// Nothing starts as administrator there: `run_elevated_line` says so.
#[cfg(not(windows))]
fn elevated_line(exe: &Path, _own: &str, _existing: &[OsString], _arguments: &[Arg], _dir: &Path) -> anyhow::Result<(PathBuf, String)> {
    Ok((exe.to_path_buf(), String::new()))
}

/// Windows' system folder, asked of Windows: the user's environment (`ComSpec`, `SystemRoot`) can name another.
#[cfg(windows)]
fn system_folder() -> anyhow::Result<PathBuf> {
    use std::os::windows::ffi::OsStringExt as _;
    let mut buf = [0u16; 1024];
    let len = unsafe { windows::Win32::System::SystemInformation::GetSystemDirectoryW(Some(&mut buf)) } as usize;
    anyhow::ensure!(len > 0 && len <= buf.len(), std::io::Error::last_os_error());
    Ok(OsString::from_wide(&buf[..len]).into())
}

/// Whether `shell` (its name, lower case), given `args`, runs a script FILE with what follows as its arguments, so that a file name
/// among them is never read as PowerShell (`$(calc).txt`). Windows PowerShell takes a switch it does not know, and all that follows it,
/// as a command, `-File` too: `-WorkingDirectory`, `-Login` and the others only pwsh has ran the name. So before `-File` stand only
/// the switches that program knows, none of them a command, each no shorter than it accepts (tried with 5.1 and 7.7).
pub(crate) fn powershell_runs_a_file(shell: &str, args: &[String]) -> bool {
    /// A switch's name and how many of its letters are enough.
    type Switches = &'static [(&'static str, usize)];
    const ALONE: Switches = &[("noprofile", 3), ("nologo", 3), ("noexit", 3), ("noninteractive", 4), ("sta", 3), ("mta", 3)];
    const WITH_VALUE: Switches = &[
        ("executionpolicy", 2), ("ep", 2), ("windowstyle", 1), ("inputformat", 3), ("if", 2), ("outputformat", 1), ("of", 2), ("configurationname", 6),
    ];
    const ALONE_PWSH: Switches = &[("login", 1), ("interactive", 11)];
    const WITH_VALUE_PWSH: Switches = &[("workingdirectory", 2), ("wd", 2), ("settingsfile", 8), ("custompipename", 3)];
    let pwsh = shell != "powershell";
    let one_of = |name: &str, list: Switches| list.iter().any(|(full, shortest)| name.len() >= *shortest && full.starts_with(name));
    // PowerShell takes the en and em dashes and the horizontal bar for a dash too
    let dashes = ['-', '\u{2013}', '\u{2014}', '\u{2015}'];
    let mut rest = args.iter();
    let mut first = true;
    while let Some(arg) = rest.next() {
        let Some(name) = arg.strip_prefix(dashes).or_else(|| arg.strip_prefix('/')).map(str::to_ascii_lowercase) else { return false };
        // -File: what follows is the script and its arguments
        if one_of(&name, &[("file", 1)]) {
            return true;
        }
        // (Windows PowerShell looks for its version in the first place only, and only after a dash)
        let version = !pwsh && first && !arg.starts_with('/') && one_of(&name, &[("version", 1)]);
        first = false;
        if version || one_of(&name, WITH_VALUE) || pwsh && one_of(&name, WITH_VALUE_PWSH) {
            rest.next();
        } else if !(one_of(&name, ALONE) || pwsh && one_of(&name, ALONE_PWSH)) {
            return false;
        }
    }
    false
}

pub(crate) fn launch_error(error: anyhow::Error, window: &mut Window, cx: &mut App) {
    crate::prompt::notice(tx("Program başlatılamadı", "Could not start the program"), error.to_string(), window, cx);
}

#[cfg(test)]
mod tests {
    use super::{Arg, Folders, Refused, Rights, refusal};

    fn launch(program: std::path::PathBuf, arguments: Vec<Arg>) -> anyhow::Result<Option<std::path::PathBuf>> {
        super::launch(program, arguments, Folders::default(), Rights::AsUser)
    }

    #[test]
    fn powershell_takes_paths_only_after_file() {
        let ok = |v: &[&str]| super::powershell_runs_a_file("powershell", &v.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert!(ok(&["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", "C:/s.ps1", "$(calc).txt"]));
        assert!(ok(&["-f", "C:/s.ps1", "x"]));
        assert!(ok(&["/File", "C:/s.ps1"]));
        assert!(!ok(&["C:/x/$(calc).txt"]), "a plain argument is a command to Windows PowerShell");
        assert!(!ok(&["-Command", "Get-Item", "x"]));
        assert!(!ok(&["/c", "x"]));
        assert!(!ok(&["\u{2013}c", "x"]), "another dash");
        assert!(!ok(&["-cwa", "x"]));
        assert!(!ok(&["-commandw", "x"]));
        assert!(!ok(&["-EncodedCommand", "AAA"]));
        assert!(!ok(&["-NoProfile"]), "no -File at all");
    }

    /// The desktop gave dropped files to cmd and PowerShell unchecked, so a file named `a&calc` ran calc. Such a name needs no space,
    /// and without one nothing puts it in quotes on the way.
    #[test]
    fn a_dropped_name_is_refused_where_the_shell_would_run_it() {
        let ask = |exe: &str, existing: &[&str], name: &str| {
            let existing: Vec<std::ffi::OsString> = existing.iter().map(|s| s.into()).collect();
            refusal(std::path::Path::new(exe), &existing, &[Arg::Path(format!(r"C:\d\{name}").into())])
        };
        let (cmd, ps) = (r"C:\Windows\System32\CMD.EXE", r"C:\w\powershell.exe");
        for name in ["a&calc", "a|calc", "a^b", "%PATH%"] {
            assert_eq!(ask(cmd, &["/c", "type"], name), Some(Refused::Cmd), "{name}");
        }
        assert_eq!(ask(cmd, &["/c", "type"], "a(1).txt"), None, "plain in the quotes cmd gets it in");
        for name in ["a&calc", "$(calc)", "a(1).txt"] {
            assert_eq!(ask(ps, &["-NoProfile", "-Command", "type"], name), Some(Refused::PowerShell), "{name}");
            assert_eq!(ask(ps, &[], name), Some(Refused::PowerShell), "{name}");
            assert_eq!(ask(ps, &["-File", r"C:\s.ps1"], name), None, "{name}");
            // the standard library escapes a batch file's arguments itself (the batch test below runs one)
            assert_eq!(ask(r"C:\d\run.bat", &[], name), None, "{name}");
            assert_eq!(ask(r"C:\d\app.exe", &[], name), None, "{name}");
        }
        // Windows PowerShell reads a switch it does not know, and all that follows it, as a command: only its own, spelled so that it
        // knows them (each line was given to 5.1 and to pwsh 7), may stand before -File
        let pwsh = r"C:\w\pwsh.exe";
        let switches = |line: &str| super::split_arguments(&format!("{line} s.ps1")).unwrap().into_iter().map(|a| a.into_string().unwrap()).collect::<Vec<_>>();
        for (line, by_windows, by_pwsh) in [
            ("-NoP -NoL -NoE -NonI -Sta -ex Bypass -w Hidden -File", true, true),
            ("-Mta -ep Bypass -inp Text -o Text -if Text -of Text /f", true, true),
            ("-Version 5.1 -NoProfile -File", true, false),
            ("-NoProfile -Version 5.1 -File", false, false),
            ("/Version 5.1 -File", false, false),
            ("-WorkingDirectory . -File", false, true),
            ("-wd . -File", false, true),
            ("-Login -File", false, true),
            ("-SettingsFile x.json -File", false, true),
            ("-PSConsoleFile x -File", false, false),
            ("-No -File", false, false),
            ("-Mt -File", false, false),
            ("-Conf x -File", false, false),
            ("-NoLogo:x -File", false, false),
            ("-ExecutionPolicy -File", false, false),
            ("-Filex", false, false),
            ("//File", false, false),
            ("/-File", false, false),
            ("---File", false, false),
        ] {
            let line_of = switches(line);
            let existing: Vec<&str> = line_of.iter().map(String::as_str).collect();
            for (exe, taken) in [(ps, by_windows), (pwsh, by_pwsh)] {
                assert_eq!(ask(exe, &existing, "$(calc).txt"), (!taken).then_some(Refused::PowerShell), "{exe} {line}");
                let through: Vec<&str> = ["/c", exe].into_iter().chain(existing.iter().copied()).collect();
                assert_eq!(ask(cmd, &through, "$(calc).txt"), (!taken).then_some(Refused::PowerShell), "cmd /c {exe} {line}");
            }
        }
        // a caret before a quote, or a variable that holds one, turns the quotes around the name inside out for cmd
        for own in ["^\"", "%V%"] {
            assert_eq!(ask(r"C:\d\run.bat", &[own], "a&calc"), Some(Refused::Cmd), "{own}");
            assert_eq!(ask(r"C:\d\run.bat", &[own], "a(1).txt"), None, "{own}");
        }
    }

    /// The shell is not always the program itself: another program, or cmd, starts it from the shortcut's own arguments.
    #[test]
    fn a_shell_named_in_the_shortcuts_arguments_is_guarded_too() {
        let ask = |exe: &str, own: &str, name: &str| {
            let existing = super::split_arguments(own).unwrap();
            refusal(std::path::Path::new(exe), &existing, &[Arg::Path(format!(r"C:\d\{name}").into())])
        };
        let (cmd, conhost, app) = (r"C:\w\cmd.exe", r"C:\w\conhost.exe", r"C:\d\app.exe");
        let (wt, wsl) = (r"C:\w\wt.exe", r"C:\w\wsl.exe");
        for (exe, own, name, why) in [
            (conhost, "cmd /c echo", "a&calc", Refused::Cmd),
            (conhost, r"C:\d\x.bat", "a&calc", Refused::Cmd),
            (app, r#""C:\Windows\System32\CMD.exe" /c echo"#, "a&calc", Refused::Cmd),
            (app, r#"--run "cmd /c echo""#, "a|calc", Refused::Cmd),
            (app, "%ComSpec% /c echo", "a&calc", Refused::Cmd),
            (wt, "cmd /c echo", "a&calc", Refused::Cmd),
            (wt, r"C:\d\x.bat", "a&calc", Refused::Cmd),
            // the notice names the shell that would run the name, not Command Prompt
            (wt, "-d", "a;calc", Refused::OtherShell),
            (wsl, "echo", "$(calc)", Refused::OtherShell),
            (wsl, "echo", "a;calc", Refused::OtherShell),
            (wsl, "echo", "a&calc", Refused::OtherShell),
            (r"C:\w\bash.exe", "-c", "a`calc`", Refused::OtherShell),
            (cmd, "/c wsl echo", "$(calc)", Refused::OtherShell),
        ] {
            assert_eq!(ask(exe, own, name), Some(why), "{exe} {own} {name}");
        }
        for own in [
            "/c powershell -NoProfile -Command echo",
            "/cpowershell -Command echo",
            r#"/c p^ower"shell".exe -Command echo"#,
            r#"/c "C:\a b\PowerShell.EXE" echo"#,
            "/c pwsh -c echo",
            "/c powershell -File a.ps1 & powershell echo",
        ] {
            for name in ["$(calc)", "a;calc", "a`b", "a{b}", "a'b", "a\u{2019}b", "@a", "a(1).txt", "a b.txt", "x,victim.txt", "plain.txt"] {
                assert_eq!(ask(cmd, own, name), Some(Refused::PowerShell), "{own} {name}");
            }
        }
        // `conhost cmd /c del` with a file "x,victim.txt" deleted victim.txt: only a space puts a name in quotes on the way there, and cmd
        // splits its line at these too (each was tried)
        for c in [' ', ',', ';', '=', '(', ')', '\u{a0}', '\u{2003}', '\u{2028}', '\u{202f}', '\u{3000}'] {
            let name = format!("x{c}victim.txt");
            for (exe, own) in [(conhost, "cmd /c del"), (conhost, r"C:\d\x.bat"), (wt, "cmd /c del"), (wt, r"C:\d\x.cmd"), (app, "%ComSpec% /c del"), (cmd, "/c conhost cmd /c del")] {
                assert_eq!(ask(exe, own, &name), Some(Refused::Cmd), "{exe} {own} {name:?}");
            }
            assert_eq!(ask(cmd, "/c del", &name), None, "in the quotes put around it here, {name:?}");
        }
        assert_eq!(ask(conhost, "cmd /c echo", "a.txt"), None);
        assert_eq!(ask(conhost, "app.exe", "a (1).txt"), None);
        // a path before -File is a command to Windows PowerShell, whatever follows
        for exe in [cmd, conhost, app] {
            let typed: Vec<Arg> = ["/c", "powershell", "-NoProfile"].map(|t| Arg::Text(t.into())).into_iter()
                .chain([Arg::Path(r"C:\d\plain.txt".into())]).chain(["-File", "s.ps1"].map(|t| Arg::Text(t.into()))).collect();
            assert_eq!(refusal(std::path::Path::new(exe), &[], &typed), Some(Refused::PowerShell), "{exe}");
        }
        assert_eq!(ask(conhost, "powershell -Command echo", "$(calc)"), Some(Refused::PowerShell));
        // a script gets the names as they are, and a word that only looks like a shell's name is none
        for (exe, own, name) in [
            (cmd, "/c powershell -NoProfile -File s.ps1", "$(1).txt"),
            (app, "powershell -File s.ps1", "a&b;$(1).txt"),
            (app, r"--dir C:\cmd\x --cmd-line my_powershell run.cmd pwsh.txt", "a&b;$(1).txt"),
            (wt, "-d", "R&D (1)"),
        ] {
            assert_eq!(ask(exe, own, name), None, "{exe} {own} {name}");
        }
    }

    /// `cmd /c "del /q {folder}\*.tmp"` in a folder `x victim` deleted `victim\*.tmp`: a space alone is enough, so the folder's name is
    /// not looked at.
    #[test]
    fn a_shell_never_reads_a_folder_inside_a_token() {
        let ask = |exe: &str, own: &str, arguments: &str| {
            let arguments: Vec<Arg> = super::split_arguments(arguments).unwrap().into_iter().map(|text| {
                let t = text.to_str().unwrap();
                if t.contains("{folder}") { Arg::Mixed { filled: t.replace("{folder}", r"C:\d\plain").into(), text } } else { Arg::Text(text) }
            }).collect();
            refusal(std::path::Path::new(exe), &super::split_arguments(own).unwrap(), &arguments)
        };
        let (app, bat, ps) = (r"C:\d\app.exe", r"C:\d\run.BAT", r"C:\w\PowerShell.exe");
        for (exe, own, arguments) in [
            (r"C:\w\cmd.exe", "", r#"/c "del /q {folder}\*.tmp""#),
            (r"C:\w\CMD.EXE", "", r"/c dir {folder}\x"),
            (r"C:\w\conhost.exe", "", r"x.exe {folder}\x"),
            (r"C:\w\wt.exe", "", "-d={folder}"),
            (r"C:\w\wsl.exe", "", r"ls {folder}\x"),
            (r"C:\w\bash.exe", "", r"ls {folder}\x"),
            (ps, "", r"-Command dir {folder}\x"),
            (ps, "", r"-d={folder} -File s.ps1"),
            (app, "", r"%ComSpec% /c dir {folder}\x"),
            (app, "", r#"p^ower"shell" dir {folder}\x"#),
            (app, "", r#"--run "cmd /c dir {folder}""#),
            (app, "", r#"--run "powershell -File s.ps1 {folder}""#),
            (app, "cmd /c", r"dir {folder}\x"),
            (app, "powershell", r"-d={folder} -File s.ps1"),
            (bat, "cmd /c", r"dir {folder}\x"),
        ] {
            assert_eq!(ask(exe, own, arguments), Some(Refused::FolderInText), "{exe} {own} {arguments}");
        }
        for (exe, own, arguments) in [
            (app, "", "--dir={folder}"),
            (app, "", "--cmd-line={folder}"),
            (bat, "", r"{folder}\out"),
            (ps, "", r"-NoProfile -File s.ps1 {folder}\out"),
            (app, "powershell -File s.ps1", r"{folder}\out"),
        ] {
            assert_eq!(ask(exe, own, arguments), None, "{exe} {own} {arguments}");
        }
    }

    /// Windows' own way to run a batch file as administrator runs what follows an `&` in a file's name. The line made instead is run
    /// here without the rights.
    #[cfg(windows)]
    #[test]
    fn an_elevated_line_never_runs_a_name() {
        use std::os::windows::ffi::OsStringExt as _;
        use std::os::windows::process::CommandExt as _;
        use std::path::{Path, PathBuf};
        const ROOT: &str = "RF_TEST_SYSTEM_ROOT";
        let line = |exe: &str, own: &str, arguments: &[Arg]| super::elevated_line(Path::new(exe), own, &super::split_arguments(own).unwrap(), arguments, Path::new(r"C:\d"));
        let root = std::env::var(ROOT).unwrap_or_else(|_| std::env::var("SystemRoot").unwrap());
        for exe in [r"C:\d\x.bat", r"C:\d\x.BAT", r"C:\d\x.Cmd"] {
            let (program, line) = line(exe, "", &[]).unwrap();
            assert!(program.as_os_str().eq_ignore_ascii_case(Path::new(&root).join(r"System32\cmd.exe")), "{program:?}");
            assert_eq!(line, format!(r#"/e:ON /v:OFF /d /s /c ""{exe}"""#));
        }
        // the same in a process whose environment names another cmd
        if std::env::var_os(ROOT).is_some() {
            return;
        }
        let again = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "program_launch::tests::an_elevated_line_never_runs_a_name"])
            .env(ROOT, &root).env("ComSpec", r"C:\evil\cmd.exe").env("SystemRoot", r"C:\evil")
            .output().unwrap();
        assert!(again.status.success() && String::from_utf8_lossy(&again.stdout).contains("1 passed"), "{again:?}");

        let refused = |r: anyhow::Result<(PathBuf, String)>| r.is_err_and(|e| e.downcast_ref() == Some(&Refused::ElevatedBatch));
        for c in super::FOR_CMD {
            let name = format!("a{c}calc");
            assert!(refused(line(&format!(r"C:\{name}\x.bat"), "", &[])), "the batch file, {c:?}");
            let own = if *c == '"' { r#"a\"calc"#.to_string() } else { format!("\"{name}\"") };
            assert!(refused(line(r"C:\d\x.bat", &own, &[])), "the shortcut's own, {c:?}");
            for a in [Arg::Path(name.clone().into()), Arg::Text(name.clone().into()), Arg::Mixed { text: "-d={folder}".into(), filled: name.into() }] {
                assert!(refused(line(r"C:\d\x.bat", "", std::slice::from_ref(&a))), "{a:?}");
            }
        }
        let lone = Arg::Path(std::ffi::OsString::from_wide(&[0x61, 0xd800]));
        for exe in [r"C:\d\x.bat", r"C:\d\x.exe"] {
            assert!(line(exe, "", std::slice::from_ref(&lone)).is_err(), "not valid Unicode");
        }
        assert!(line(r"C:\d\x.bat", "", &[Arg::Path("a".repeat(8200).into())]).is_err(), "longer than cmd reads");
        // another program gets the arguments an ordinary start gives it
        let values = ["a&calc", r"C:\d e\", r#"say "x""#, ""];
        let (program, text) = line(r"C:\d\x.exe", r#"/select,"C:\a b""#, &values.map(|v| Arg::Path(v.into()))).unwrap();
        assert_eq!(program, Path::new(r"C:\d\x.exe"));
        assert!(text.starts_with(r#"/select,"C:\a b" "#), "{text}");
        assert_eq!(super::split_arguments(&text).unwrap()[1..], values);

        let dir = std::env::temp_dir().join(format!("rf elevated (1) {}", std::process::id()));
        std::fs::create_dir_all(dir.join("got")).unwrap();
        let bat = dir.join("x.bat");
        std::fs::write(&bat, b"@echo off\r\n>\"%~dp0out.txt\" echo %*\r\n:next\r\nif \"%~1\"==\"\" exit /b\r\ntype nul >\"%~dp0got\\%~1\"\r\nshift /1\r\ngoto next\r\n").unwrap();
        let run = |arguments: &[Arg], rights| {
            super::start_by(&bat, "", arguments, &Folders::default(), rights, |c| c.status().map(drop), |program, line, dir| {
                Ok(std::process::Command::new(program).raw_arg(line).current_dir(dir).status().map(drop)?)
            }).unwrap();
            std::fs::read(dir.join("out.txt")).unwrap()
        };
        let names = ["a(1);b,c=d e.txt", "nel\u{85}x", "ls\u{2028}x", "ps\u{2029}x"];
        run(&names.map(|n| Arg::Path(n.into())), Rights::Administrator);
        for name in names {
            assert!(dir.join("got").join(name).exists(), "{name:?}");
        }
        let ends = [Arg::Path(r"C:\d e\".into()), Arg::Path(r"C:\".into())];
        assert_eq!(run(&ends, Rights::Administrator), run(&ends, Rights::AsUser));
        // refused before Windows is asked
        let link = dir.join("x.lnk");
        std::fs::write(&link, "").unwrap();
        let cmd = super::system_folder().unwrap().join("cmd.exe");
        for (exe, typed, name) in [(&bat, "", "a&calc.txt"), (&link, "", "a.txt"), (&cmd, "/c type", "a&calc.txt")] {
            let arguments: Vec<Arg> = super::split_arguments(typed).unwrap().into_iter().map(Arg::Text).chain([Arg::Path(name.into())]).collect();
            let refused = super::start_by(exe, "", &arguments, &Folders::default(), Rights::Administrator, |_| panic!("started"), |_, _, _| panic!("the prompt came"));
            assert!(refused.is_err());
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// cmd looks in the folder it runs in before `PATH`: a `robocopy.bat` in Downloads would run as administrator.
    #[test]
    fn an_elevated_start_does_not_use_the_open_folder() {
        use std::path::{Path, PathBuf};
        let base = std::env::temp_dir().join(format!("rf-start-folder-{}", std::process::id()));
        let [beside, open, link, chosen] = ["beside", "open", "link", "chosen"].map(|n| base.join(n));
        for d in [&beside, &open, &link, &chosen] {
            std::fs::create_dir_all(d).unwrap();
        }
        let exe = beside.join("tool.exe");
        std::fs::write(&exe, "").unwrap();
        // where an ordinary start and one as administrator would run, if they came to it; the first is answered with error 740
        let ran = |chosen: Option<&Path>, link: Option<&Path>, rights| {
            let folders = Folders { chosen: chosen.map(Into::into), shortcut: link.map(Into::into), open: Some(open.clone()) };
            let (mut user, mut admin) = (None::<PathBuf>, None::<PathBuf>);
            let result = super::start_by(&exe, "", &[], &folders, rights, |c| {
                user = c.get_current_dir().map(Path::to_path_buf);
                Err(std::io::Error::from_raw_os_error(740))
            }, |_, _, dir| {
                admin = Some(dir.to_path_buf());
                Ok(())
            });
            (user, admin, result.map_err(|e| e.to_string()))
        };
        for (field, own, user, admin) in [
            (None, None, &open, &beside),
            (None, Some(&*link), &link, &link),
            (None, Some(Path::new(r"C:\no such folder")), &open, &beside),
            // a shortcut's relative folder would be one of the folder rustyfiles itself runs in
            (None, Some(Path::new(".")), &PathBuf::from("."), &beside),
            (Some(&*chosen), None, &chosen, &chosen),
            (Some(&*chosen), Some(&*link), &chosen, &chosen),
        ] {
            assert_eq!(ran(field, own, Rights::Administrator), (None, Some(admin.clone()), Ok(())));
            assert_eq!(ran(field, own, Rights::AskIfNeeded), (Some(user.clone()), Some(admin.clone()), Ok(())), "after error 740");
        }
        let (_, admin, result) = ran(None, None, Rights::AsUser);
        assert!(admin.is_none() && result.is_err_and(|e| !e.contains("740")), "a dropped file never asks for the rights");
        let gone = base.join("gone");
        for rights in [Rights::Administrator, Rights::AskIfNeeded] {
            let (user, admin, result) = ran(Some(&gone), Some(&link), rights);
            assert!(user.is_none() && admin.is_none() && result.is_err_and(|e| e.contains("gone")), "no other folder is taken instead");
        }
        let _ = std::fs::remove_dir_all(&base);
    }

    /// A shortcut's own arguments were split and quoted again, so `/c "C:\a b\x.bat"` with a dropped file ran nothing and
    /// `/select,"C:\a b"` reached the program as another text. Each line is run; the batch file and `echo` write down what they got.
    #[cfg(windows)]
    #[test]
    fn a_shortcuts_own_arguments_reach_the_program_as_written() {
        let dir = std::env::temp_dir().join(format!("rf own text {}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (bat, out) = (dir.join("x.bat"), dir.join("out.txt"));
        std::fs::write(&bat, b"@>\"%~dp0out.txt\" echo %*\r\n").unwrap();
        let cmd = std::path::PathBuf::from(std::env::var("ComSpec").unwrap());
        let b = bat.display().to_string();
        let dropped = r#""C:\d e\f(1).txt""#;
        for (exe, own, name, want) in [
            (&cmd, format!(r#"/c "{b}""#), r"C:\d e\f(1).txt", dropped.to_string()),
            // the pair of quotes around the whole command that cmd takes off
            (&cmd, format!(r#"/d /s /c ""{b}" one""#), r"C:\d e\f(1).txt", format!("one {dropped}")),
            (&cmd, format!(r#"/c "{b}"#), r"C:\d e\f(1).txt", dropped.to_string()),
            (&cmd, r#"/d/c >out.txt echo /select,"C:\a b" DIR="C:\a b""#.to_string(), r"C:\d e\f(1).txt", format!(r#"/select,"C:\a b" DIR="C:\a b" {dropped}"#)),
            (&bat, r#"/select,"C:\a b""#.to_string(), r"C:\d\a&b.txt", r#"/select,"C:\a b" "C:\d\a&b.txt""#.to_string()),
            // a quote left open ends with the shortcut's text and not inside the file's name
            (&bat, r#""one two"#.to_string(), r"C:\d\a&b.txt", r#""one two" "C:\d\a&b.txt""#.to_string()),
        ] {
            let _ = std::fs::remove_file(&out);
            super::start(exe, &own, &[Arg::Path(name.into())], &Folders { shortcut: Some(dir.clone()), ..Default::default() }, Rights::AsUser).unwrap();
            let until = std::time::Instant::now() + std::time::Duration::from_secs(4);
            let got = loop {
                match std::fs::read_to_string(&out) {
                    Ok(t) if t.ends_with('\n') => break t,
                    _ => assert!(std::time::Instant::now() < until, "nothing ran for {own}"),
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
            };
            assert_eq!(got.trim_end(), want, "{own}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// `cmd.exe` with `/c "C:\My Tools\clean.bat" {selection}` typed in a custom command ran `C:\My.bat`: cmd takes the first and the
    /// last quote of such a line away. As administrator the same line runs, and no AutoRun command of the registry with it.
    #[cfg(windows)]
    #[test]
    fn what_is_typed_for_cmd_runs_the_program_it_names() {
        use std::os::windows::process::CommandExt as _;
        let base = std::env::temp_dir().join(format!("rf-typed-{}", std::process::id()));
        let dir = base.join("a line");
        let tools = dir.join("My Tools");
        std::fs::create_dir_all(&tools).unwrap();
        std::fs::write(tools.join("clean.bat"), b"@>\"%~dp0..\\out.txt\" echo %*\r\n").unwrap();
        // (what cmd made of the line up to the first space)
        std::fs::write(base.join("a.bat"), b"@>\"%~dp0wrong.txt\" echo wrong\r\n").unwrap();
        let (cmd, out, bat) = (super::system_folder().unwrap().join("cmd.exe"), dir.join("out.txt"), tools.join("clean.bat").display().to_string());
        let name = r"C:\d e\f(1),x.txt";
        let file = format!("\"{name}\"");
        for (own, typed, want) in [
            ("", format!(r#"/c "{bat}" {{selection}}"#), file.clone()),
            ("", format!(r#"/d /c "{bat}" "a b" {{selection}}"#), format!(r#""a b" {file}"#)),
            ("", format!(r#"/d/c"{bat}" {{selection}} end"#), format!("{file} end")),
            ("/d", format!(r#"/C "{bat}" {{selection}}"#), file.clone()),
            // a whole command in one pair of quotes
            ("", r#"/c "cd . && >out.txt echo one" {selection}"#.to_string(), format!("one {file}")),
            ("", r"/c >out.txt echo {selection}".to_string(), file.clone()),
            ("", format!(r#"/c "{bat}""#), "ECHO is on.".into()),
            ("/c >out.txt echo own", "{selection}".to_string(), format!("own {file}")),
        ] {
            let arguments: Vec<Arg> = super::split_arguments(&typed).unwrap().into_iter()
                .map(|t| if t == "{selection}" { Arg::Path(name.into()) } else { Arg::Text(t) }).collect();
            for rights in [Rights::AskIfNeeded, Rights::Administrator] {
                let _ = std::fs::remove_file(&out);
                super::start_by(&cmd, own, &arguments, &Folders { chosen: Some(dir.clone()), ..Default::default() }, rights, |c| c.status().map(drop), |program, line, dir| {
                    assert!(program == cmd && line.starts_with("/d "), "{line}");
                    Ok(std::process::Command::new(program).raw_arg(line).current_dir(dir).status().map(drop)?)
                }).unwrap();
                let got = std::fs::read_to_string(&out).unwrap_or_else(|e| panic!("{own} {typed}: {e}"));
                assert_eq!(got.trim_end(), want, "{own} {typed} {rights:?}");
            }
        }
        assert!(!base.join("wrong.txt").exists(), "another program ran");
        let _ = std::fs::remove_dir_all(&base);
    }

    /// `cmd /c echo \"one&del;/q;victim.txt;\" {selection}` deleted victim.txt, and only as administrator: that line had quotes around an
    /// argument for the quote in it alone, and the ordinary one had not. `echo` writes down the line cmd got.
    #[cfg(windows)]
    #[test]
    fn cmd_gets_the_same_line_with_and_without_administrator_rights() {
        use std::os::windows::process::CommandExt as _;
        let dir = std::env::temp_dir().join(format!("rf-same-line-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let cmd = super::system_folder().unwrap().join("cmd.exe");
        for text in [r#""one&rem;two;""#, r#"/c:"R&D""#, r#""a b c""#, r#"\\"x"\"#, r"a b\", "tab\there", "nbsp\u{a0}x", "", "a,b;c=(d)"] {
            let arguments = ["/c", ">out.txt", "echo", text].map(|t| Arg::Text(t.into())).into_iter().chain([Arg::Path(r"C:\d\a.txt".into())]).collect::<Vec<_>>();
            let got = [Rights::AskIfNeeded, Rights::Administrator].map(|rights| {
                let _ = std::fs::remove_file(dir.join("out.txt"));
                super::start_by(&cmd, "", &arguments, &Folders { chosen: Some(dir.clone()), ..Default::default() }, rights, |c| c.status().map(drop), |program, line, dir| {
                    Ok(std::process::Command::new(program).raw_arg(line).current_dir(dir).status().map(drop)?)
                }).unwrap();
                std::fs::read(dir.join("out.txt")).unwrap()
            });
            assert!(String::from_utf8_lossy(&got[0]).contains(r#""C:\d\a.txt""#), "{text}: {got:?}");
            assert_eq!(got[0], got[1], "{text}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// `cmd /c echo 5^" & rd /s /q old` with a dropped file "x,victimdir" deleted victimdir: `^"` is no quote to cmd, so the one put
    /// after `old` opened and the one before the path closed. The same with a quote typed as an argument's text, and with a batch file. A variable can
    /// take a quote away (`%PATH:"=%`) or bring one.
    #[cfg(windows)]
    #[test]
    fn a_path_cmd_would_split_needs_quotes_that_are_sure_to_hold_it() {
        // in a process of its own, for the variables
        const VARIABLES: [(&str, &str); 3] = [("RF_TEST_QUOTE", "\""), ("RF_TEST_CARET", "^"), ("RF_TEST_PLAIN", "plain")];
        if std::env::var_os(VARIABLES[0].0).is_none() {
            let again = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "program_launch::tests::a_path_cmd_would_split_needs_quotes_that_are_sure_to_hold_it"])
                .envs(VARIABLES).output().unwrap();
            assert!(again.status.success() && String::from_utf8_lossy(&again.stdout).contains("1 passed"), "{again:?}");
            return;
        }
        let dir = std::env::temp_dir().join(format!("rf-caret-quote-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (cmd, bat) = (super::system_folder().unwrap().join("cmd.exe"), dir.join("x.bat"));
        std::fs::write(&bat, "").unwrap();
        // whether it comes as far as being started; nothing is
        let starts = |exe: &std::path::Path, own: &str, typed: &str, name: &str, rights| {
            let arguments: Vec<Arg> = super::split_arguments(typed).unwrap().into_iter()
                .map(|t| if t == "{selection}" { Arg::Path(format!(r"C:\d\{name}").into()) } else { Arg::Text(t) }).collect();
            match super::start_by(exe, own, &arguments, &Folders { chosen: Some(dir.clone()), ..Default::default() }, rights, |_| Ok(()), |_, _, _| Ok(())) {
                Ok(()) => true,
                Err(e) => {
                    assert_eq!(e.downcast_ref(), Some(&Refused::Cmd), "{own} {typed}");
                    false
                }
            }
        };
        for (exe, own, typed, safe) in [
            (&cmd, r#"/c echo 5^" & rd /s /q old"#, "{selection}", false),
            (&cmd, r#"/c echo ^"5^" & rd /s /q old"#, "{selection}", false),
            (&cmd, "/c echo 5^\r\" & rd /s /q old", "{selection}", false),
            (&cmd, r"/c rd /s /q", r#"5^\" {selection}"#, false),
            (&cmd, "", r#"/c "echo 5^\" & rd /s /q old" {selection}"#, false),
            (&cmd, "", r#"/c"echo 5^\" & rd /s /q old" {selection}"#, false),
            (&cmd, "", r#"/c echo 5^\" {selection}"#, false),
            (&cmd, "", r#"/c rd /s /q a\" {selection}"#, false),
            (&cmd, "", r#"/c rd /s /q {selection} a\" {selection}"#, false),
            (&cmd, r#"/c echo "5^" & rd /s /q old"#, "{selection}", false),
            // cmd puts the variables in before it reads the quotes
            (&cmd, r#"/c set P=%PATH:"=%& rd /s /q old"#, "{selection}", false),
            (&cmd, r#"/c echo %RF_TEST_PLAIN:"=% & rd /s /q old"#, "{selection}", false),
            (&cmd, r#"/c echo %RF_TEST_PLAIN%%RF_TEST_PLAIN:"=% & rd /s /q old"#, "{selection}", false),
            (&cmd, r#"/c echo %no such name%RF_TEST_PLAIN:"=% & rd /s /q old"#, "{selection}", false),
            (&cmd, "", r#"/c "echo %RF_TEST_PLAIN:\"=% & rd /s /q old" {selection}"#, false),
            (&cmd, "", r#"/c echo %RF_TEST_PLAIN:\"=% & rd /s /q {selection}"#, false),
            (&cmd, "/c rd /s /q old%RF_TEST_QUOTE%", "{selection}", false),
            (&cmd, "/c echo 5%rf_test_quote% & rd /s /q old%RF_TEST_QUOTE%", "{selection}", false),
            (&cmd, "/c call rd /s /q old%^RF_TEST_QUOTE%", "{selection}", false),
            (&cmd, r#"/c echo %^RF_TEST_PLAIN%RF_TEST_PLAIN:"=% & rd /s /q old"#, "{selection}", false),
            (&cmd, "/v:on /c rd /s /q old!RF_TEST_QUOTE!", "{selection}", false),
            (&cmd, "/v:on /c rd /s /q old!RF_TEST_QUOTE\r!", "{selection}", false),
            (&cmd, r#"/v:on /c rd /s /q !RF_TEST_PLAIN:"=! old"#, "{selection}", false),
            (&cmd, "", "/c rd /s /q old%RF_TEST_QUOTE% {selection}", false),
            (&cmd, r#"/c echo 5%RF_TEST_CARET%" & rd /s /q old"#, "{selection}", false),
            (&cmd, "/c rd /s /q old%CmdCmdLine%", "{selection}", false),
            (&cmd, r"/c echo %RF_TEST_PLAIN%\a C:\b %RF_TEST_PLAIN% %no such name% 100%", "{selection}", true),
            (&cmd, "", "/c echo %RF_TEST_PLAIN% {selection} %RF_TEST_QUOTE%", true),
            (&cmd, r#"/c echo "5" ^& x"#, "{selection}", true),
            (&cmd, r#"/c echo "5"#, "{selection}", true),
            (&cmd, "", r#"/c echo \"a b\" {selection}"#, true),
            (&cmd, "", r#"/c echo /c:\"R&D\" {selection}"#, true),
        ] {
            for rights in [Rights::AsUser, Rights::AskIfNeeded, Rights::Administrator] {
                for name in ["x,victimdir", "x victimdir", "x\u{a0}victimdir", "x;v", "x=v", "x(v"] {
                    assert_eq!(starts(exe, own, typed, name, rights), safe, "{own} {typed} {name} {rights:?}");
                }
                assert!(starts(exe, own, typed, "victimdir", rights), "one word whether in quotes or not: {own} {typed}");
            }
        }
        // (as administrator such a batch file is refused for the caret itself)
        assert!(!starts(&bat, r#"5^" & rd /s /q old"#, "{selection}", "x,victimdir", Rights::AsUser));
        for own in [r#"%RF_TEST_PLAIN:"=% & rd /s /q old"#, "%RF_TEST_QUOTE% & rd /s /q old"] {
            assert!(!starts(&bat, own, "{selection}", "x,victimdir", Rights::AsUser), "{own}");
        }
        assert!(starts(&bat, "%RF_TEST_PLAIN% old", "{selection}", "x,victimdir", Rights::AsUser));
        assert!(starts(&bat, r#""5" old"#, r#"a\" {selection}"#, "x,victimdir", Rights::AsUser));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// `cmd /c echo %CD%` in a folder named `a&md pwned` ran `md`, and `cmd /c "del /q %CD%\*.tmp"` in a folder `x victim` deleted
    /// `victim\*.tmp`: cmd puts the name of the folder it starts in into the line, with no path among the arguments.
    #[cfg(windows)]
    #[test]
    fn cmd_does_not_run_the_name_of_the_folder_it_starts_in() {
        use std::os::windows::process::CommandExt as _;
        use std::path::Path;
        let base = std::env::temp_dir().join(format!("rf-start-name-{}", std::process::id()));
        let cmd = super::system_folder().unwrap().join("cmd.exe");
        let [bat, app, conhost, wt] = ["x.bat", "app.exe", "conhost.exe", "wt.exe"].map(|n| base.join(n));
        let folder = |name: &str| {
            let dir = base.join(name);
            std::fs::create_dir_all(&dir).unwrap();
            dir
        };
        folder("plain");
        for f in [&bat, &app, &conhost, &wt] {
            std::fs::write(f, "").unwrap();
        }
        // whether it comes as far as being started; nothing is
        let starts = |exe: &Path, own: &str, typed: &str, folders: &Folders, rights| {
            let typed: Vec<Arg> = super::split_arguments(typed).unwrap().into_iter().map(Arg::Text).collect();
            match super::start_by(exe, own, &typed, folders, rights, |_| Ok(()), |_, _, _| Ok(())) {
                Ok(()) => true,
                Err(e) => {
                    assert_eq!(e.downcast_ref(), Some(&Refused::StartFolder), "{own} {typed:?}: {e}");
                    false
                }
            }
        };
        let chosen = |dir: std::path::PathBuf| Folders { chosen: Some(dir), ..Default::default() };
        let every = [Rights::AsUser, Rights::AskIfNeeded, Rights::Administrator];
        // cmd acts on these (the last two only once it reads the name again, as after a `|`), and splits the line at those
        let (acts, splits) = (["a&md pwned", "a^b", "a%PATH%", "a!b"], ["x victim", "x,victim", "x;v", "x=v", "x(v", "x\u{a0}v", "x\u{2028}v", "x\u{85}v"]);
        for (exe, own, typed, quoted) in [
            (&cmd, "", "/c echo %CD%", false),
            (&cmd, "", "/k echo %cd%", false),
            (&cmd, "", r#"/c "del /q %CD%\*.tmp""#, false),
            (&cmd, "", "/c echo %__CD__%", false),
            (&cmd, "", "/c echo %__cd__%x", false),
            // the folder of a drive, kept by Windows in a variable of that name
            (&cmd, "", "/c echo %=C:%", false),
            (&cmd, "", "/c echo %CD:~0%", false),
            (&cmd, "", "/c echo %%CD%%", false),
            (&cmd, "", "/c echo %no%CD%", false),
            (&cmd, "", "/c call echo %^CD%", false),
            (&cmd, "", "/c call echo %C^D%", false),
            (&cmd, "", "/v:on /c echo !CD!", false),
            (&cmd, "", "/v:on /c echo !CD!|more", false),
            (&cmd, "", "/v:on /c echo !C^D:~0!", false),
            (&cmd, "/v:on /c echo !C\rD!", "", false),
            (&cmd, "/c echo %CD%", "", false),
            (&cmd, "/c echo", "%CD%", false),
            (&cmd, "/c", "echo %CD%", false),
            // (cmd takes these for its switch too)
            (&cmd, r#""/c" echo "%CD%""#, "", false),
            (&cmd, "", "x/c echo %CD%", false),
            (&cmd, "x/c echo %CD% /c", "", false),
            // quotes cmd takes away, or that do not hold
            (&cmd, r#"/c "echo %CD%""#, "", false),
            (&cmd, r#"/c "%CD%\x.exe""#, "", false),
            (&cmd, r#"/c echo ^"%CD%""#, "", false),
            (&cmd, r#"/c echo "a"%CD%"b""#, "", false),
            (&cmd, r#"/c echo %PATH:"=%"%CD%""#, "", false),
            (&cmd, r#"/c echo "%CD: ="%""#, "", false),
            (&cmd, r#"/c echo "%CD%" & del %CD%\x"#, "", false),
            // another program's cmd, whose quotes nobody knows
            (&conhost, "", r#"cmd /c echo \"%CD%\""#, false),
            (&conhost, r#"cmd /c echo "%CD%""#, "", false),
            (&app, "", r#"--run "cmd /c echo %CD%""#, false),
            (&app, "", "%ComSpec% /c echo %CD%", false),
            (&wt, "", r"C:\d\y.bat %CD%", false),
            (&cmd, "", r#"/c cmd /c echo \"%CD%\""#, false),
            (&cmd, "", r#"/c "echo \"%CD%\"""#, true),
            (&cmd, "", r#"/c echo \"%CD%\\x\" \"%__CD__%\""#, true),
            (&cmd, r#"/c echo "%CD%""#, "", true),
            (&cmd, r#"/c "echo "%CD:~0%"""#, "", true),
            (&cmd, r#"/v:on /c echo "!CD!""#, "one", true),
        ] {
            for rights in every {
                let tried = format!("{} {own} {typed} {rights:?}", exe.display());
                for name in acts {
                    assert!(!starts(exe, own, typed, &chosen(folder(name)), rights), "{tried} in {name}");
                }
                for name in splits {
                    assert_eq!(starts(exe, own, typed, &chosen(folder(name)), rights), quoted, "{tried} in {name}");
                }
                assert!(starts(exe, own, typed, &chosen(folder("plain")), rights), "{tried}");
            }
        }
        // a batch file's own arguments go to cmd as the shortcut holds them; those typed are escaped (as administrator none has a `%`)
        for (own, typed, quoted) in [("%CD%", "", false), (r#"a "%CD%""#, "", true), (r#""a" %CD%"#, "", false)] {
            assert!(!starts(&bat, own, typed, &chosen(folder(acts[0])), Rights::AsUser), "{own}");
            assert_eq!(starts(&bat, own, typed, &chosen(folder(splits[0])), Rights::AsUser), quoted, "{own}");
            assert!(starts(&bat, own, typed, &chosen(folder("plain")), Rights::AsUser), "{own}");
        }
        // nobody puts the folder in there
        for (exe, own, typed) in [(&bat, "", "%CD%"), (&app, "%CD%", "%CD%"), (&cmd, "", "/c echo %CDS% cd %OS% 100% CD"), (&cmd, "", "/c dir")] {
            assert!(starts(exe, own, typed, &chosen(folder(acts[0])), Rights::AsUser), "{own} {typed}");
        }
        // what another shell would run of it, where cmd gives it the name
        for (typed, name, runs) in [
            ("/c powershell -Command echo %CD%", "$x", true),
            ("/c powershell -Command echo %CD%", "it's", true),
            ("/c powershell -File s.ps1 %CD%", "$x", false),
            ("/c bash -c %CD%", "a`b`", true),
        ] {
            assert_eq!(starts(&cmd, "", typed, &chosen(folder(name)), Rights::AsUser), !runs, "{typed} in {name}");
        }
        // the folder it really starts in: the open one, a shortcut's, and beside the program after Windows asked for the rights
        let (odd, plain) = (folder(acts[0]), folder("plain"));
        let typed = "/c echo %CD%";
        assert!(!starts(&cmd, "", typed, &Folders { open: Some(odd.clone()), ..Default::default() }, Rights::AskIfNeeded));
        assert!(!starts(&cmd, "", typed, &Folders { shortcut: Some(odd.clone()), open: Some(plain.clone()), ..Default::default() }, Rights::AsUser));
        assert!(!starts(&cmd, "", typed, &Folders { shortcut: Some(odd.clone()), ..Default::default() }, Rights::Administrator));
        assert!(starts(&cmd, "", typed, &Folders { open: Some(odd.clone()), ..Default::default() }, Rights::Administrator));
        let beside = odd.join("conhost.exe");
        std::fs::write(&beside, "").unwrap();
        let again = super::start_by(&beside, "cmd /c echo %CD%", &[], &Folders { open: Some(plain), ..Default::default() }, Rights::AskIfNeeded,
            |_| Err(std::io::Error::from_raw_os_error(740)), |_, _, _| panic!("the prompt came"));
        assert!(again.is_err_and(|e| e.downcast_ref() == Some(&Refused::StartFolder)));

        // what is let through is run: the whole name arrives, in its quotes
        for (own, typed) in [(r#"/c >out.txt echo "%CD%""#, ""), ("", r#"/c >out.txt echo \"%CD%\""#), ("", r#"/v:on /c ">out.txt echo \"!CD!\"""#)] {
            let typed: Vec<Arg> = super::split_arguments(typed).unwrap().into_iter().map(Arg::Text).collect();
            for name in splits {
                let dir = folder(name);
                for rights in every {
                    let _ = std::fs::remove_file(dir.join("out.txt"));
                    super::start_by(&cmd, own, &typed, &chosen(dir.clone()), rights, |c| c.status().map(drop), |program, line, dir| {
                        Ok(std::process::Command::new(program).raw_arg(line).current_dir(dir).status().map(drop)?)
                    }).unwrap();
                    // (`echo` shows the backslash that stands before a typed quote)
                    let got = String::from_utf8_lossy(&std::fs::read(dir.join("out.txt")).unwrap()).trim_end().replace("\\\"", "\"");
                    assert!(got.starts_with(&format!("\"{}\\x", base.display())) && got.ends_with('"'), "{own} {typed:?} in {name}: {got}");
                }
            }
        }
        let _ = std::fs::remove_dir_all(&base);
    }

    /// cmd does not start in a folder whose path begins with two slashes: it says so where nobody reads it and runs the command in
    /// `C:\Windows` (tried with each spelling here). No share is needed: the open folder is not looked for, and `\\?\C:\…` is one too.
    #[cfg(windows)]
    #[test]
    fn cmd_is_not_started_in_a_folder_it_leaves_for_windows_own() {
        use std::path::{Path, PathBuf};
        let base = std::env::temp_dir().join(format!("rf-start-unc-{}", std::process::id()));
        std::fs::create_dir_all(&base).unwrap();
        let cmd = super::system_folder().unwrap().join("cmd.exe");
        let [bat, app, conhost] = ["x.bat", "app.exe", "conhost.exe"].map(|n| base.join(n));
        for f in [&bat, &app, &conhost] {
            std::fs::write(f, "").unwrap();
        }
        let tried = |exe: &Path, typed: &str, folders: &Folders, rights| {
            let typed: Vec<Arg> = super::split_arguments(typed).unwrap().into_iter().map(Arg::Text).collect();
            super::start_by(exe, "", &typed, folders, rights, |_| Ok(()), |_, _, _| Ok(())).map_err(|e| e.downcast_ref::<Refused>().copied())
        };
        let refused = Err(Some(Refused::NetworkFolder));
        let open = |dir: &str| Folders { open: Some(dir.into()), ..Default::default() };
        for dir in [r"\\server\share", "//server/share/x", r"\\?\UNC\server\share", r"\\?\C:\x"] {
            for (exe, typed) in [(&cmd, "/c cd"), (&bat, ""), (&conhost, "cmd /c cd")] {
                assert_eq!(tried(exe, typed, &open(dir), Rights::AskIfNeeded), refused, "{} {typed} in {dir}", exe.display());
            }
            assert_eq!(tried(&app, "", &open(dir), Rights::AskIfNeeded), Ok(()), "another program starts there");
            assert_eq!(tried(&bat, "", &open(dir), Rights::AsUser), Ok(()), "a dropped file's batch file has no working folder to choose");
        }
        // the command's own field and a shortcut's folder, which have to be there, with either right
        let long = PathBuf::from(format!(r"\\?\{}", base.display()));
        for (chosen, shortcut) in [(Some(long.clone()), None), (None, Some(long))] {
            for rights in [Rights::AskIfNeeded, Rights::Administrator] {
                for (exe, typed) in [(&cmd, "/c cd"), (&bat, "")] {
                    let folders = Folders { chosen: chosen.clone(), shortcut: shortcut.clone(), open: None };
                    assert_eq!(tried(exe, typed, &folders, rights), refused, "{} {folders:?} {rights:?}", exe.display());
                }
            }
        }
        // a folder of the PC, chosen while the open one is on the network
        let here = Folders { chosen: Some(base.clone()), ..open(r"\\server\share") };
        assert_eq!(tried(&cmd, "/c cd", &here, Rights::AskIfNeeded), Ok(()));
        let _ = std::fs::remove_dir_all(&base);
    }

    /// `bash -c "rm -r $PWD/old"` in a folder named `docs y` deleted the folder `docs` beside it: a Unix shell splits a `$PWD` that
    /// stands in no quotes.
    #[test]
    fn a_unix_shell_does_not_split_the_name_of_the_folder_it_starts_in() {
        use std::path::Path;
        let base = std::env::temp_dir().join(format!("rf-start-sh-{}", std::process::id()));
        let folder = |name: &str| {
            let dir = base.join(name);
            std::fs::create_dir_all(&dir).unwrap();
            dir
        };
        folder("System32");
        let [bash, sh, wsl, app, cmd, windows_bash] = ["bash.exe", "sh.exe", "wsl.exe", "app.exe", "cmd.exe", "System32/bash.exe"].map(|n| base.join(n));
        for f in [&bash, &sh, &wsl, &app, &cmd, &windows_bash] {
            std::fs::write(f, "").unwrap();
        }
        let starts = |exe: &Path, own: &str, typed: &[&str], folders: &Folders, rights| {
            let typed: Vec<Arg> = typed.iter().map(|t| Arg::Text(t.into())).collect();
            match super::start_by(exe, own, &typed, folders, rights, |_| Ok(()), |_, _, _| Ok(())) {
                Ok(()) => true,
                Err(e) => {
                    assert_eq!(e.downcast_ref(), Some(&Refused::StartFolderInSh), "{own} {typed:?}: {e}");
                    false
                }
            }
        };
        let chosen = |name: &str| Folders { chosen: Some(folder(name)), ..Default::default() };
        let user = Rights::AsUser;
        for (text, quoted) in [
            ("rm -r $PWD/old", false),
            ("rm -r ${PWD}/old", false),
            ("rm -r ${PWD%/*}/old", false),
            ("rm -r ${x:-$PWD}/old", false),
            ("cd old; rm -r $OLDPWD/x", false),
            ("rm -r $DIRSTACK/old", false),
            ("rm -r $(pwd)/old", false),
            ("rm -r $( cd . && /bin/pwd -P )/old", false),
            ("rm -r `pwd`/old", false),
            (r#"rm -r $(dirname "$PWD")/old"#, false),
            (r#"rm -r "$(dirname $PWD)/old""#, false),
            (r#"rm -r "a"$PWD"b""#, false),
            (r#"rm -r \"$PWD\""#, false),
            (r#"rm -r "${x:-(}" $PWD"#, false),
            (r#"echo '"' $PWD '"'"#, false),
            ("trap 'rm -r $PWD/old' EXIT", false),
            // quotes the shell does not read as such, and lines it joins
            ("ls # \"\nrm -r $PWD/old # \"", false),
            ("(true)#\"\nrm -r $PWD/old #\"", false),
            ("ls <#\"\nrm -r $PWD/old #\"", false),
            ("ls >#\"\nrm -r $PWD/old #\"", false),
            ("cat <<E\n\"\nE\nrm -r $PWD/old #\"", false),
            (r#"echo $'\'"' $PWD/old "''""#, false),
            (r#"echo "$(case x in x) rm -r $PWD/old;; esac)""#, false),
            ("rm -r $P\\\nWD/old", false),
            ("ls \r\n ls \"$PWD\"", false),
            ("rm -r $PWD\u{2028}/old", false),
            (r#"rm -r "$PWD/old""#, true),
            (r#"rm -r "${PWD}/old" "$(pwd)/x" "$OLDPWD""#, true),
            (r#"rm -r "$(dirname "$PWD")/old""#, true),
            (r#"(cd "$PWD" && ls) | sed 's/a$/b/'"#, true),
            (r#"echo a#b "${x#a}$PWD" "(a)#""#, true),
            ("echo $PWDS ${PWD_X} $pwdx pwd", true),
            ("pwd; ls $HOME", true),
        ] {
            for exe in [&bash, &sh] {
                for name in ["docs y", "docs\u{3000}y", "docs[1]"] {
                    assert_eq!(starts(exe, "", &["-c", text], &chosen(name), user), quoted, "{} {text:?} in {name}", exe.display());
                }
                assert!(starts(exe, "", &["-c", text], &chosen("docs"), user), "{text:?}");
            }
        }
        let held = r#"ls "$PWD""#;
        // the name is read once there and not split: it runs nothing
        assert!(starts(&bash, "", &["-c", "ls $PWD"], &chosen("a&b;${c}"), user));
        // Git's bash takes these quotes away, or reads the ones after them the other way round
        assert!(!starts(&bash, "", &["-c", "'ls", "\"$PWD\"'"], &chosen("docs y"), user));
        assert!(!starts(&bash, "", &["-O", "x\"", "-c", held], &chosen("docs y"), user));
        // read more than once, or handed on by another program: quotes do not hold it, and a name can run
        for (exe, own, typed) in [
            (&bash, "", vec!["-c", r#"bash -c "ls $PWD""#]),
            (&bash, "", vec!["-c", r#"/bin/sh -c "ls $PWD""#]),
            (&bash, "", vec!["-c", r#"eval "ls $PWD""#]),
            (&bash, "", vec!["-c", r#"source <(echo "ls $PWD")"#]),
            (&bash, "", vec!["-c", "shopt -s expand_aliases; alias d=\"ls $PWD\"\nd"]),
            (&bash, "", vec!["-c", "shopt -s expand_aliases; BASH_ALIASES[d]=\"ls $PWD\"\nd"]),
            (&bash, "", vec!["-c", r#". <(echo "ls $PWD")"#]),
            (&sh, "", vec!["-c", r#"cd x;. /dev/stdin <<<"ls $PWD""#]),
            (&bash, "", vec!["-c", r#"if ! command . <(echo "ls $PWD"); then ls; fi"#]),
            (&bash, "", vec!["-c", r#"A="b; c d" . <(echo "ls $PWD")"#]),
            (&bash, "", vec!["-c", r#"2>&1 '.' <(echo "ls $PWD")"#]),
            (&bash, "", vec!["-c", r#"$x \. <(echo "ls $PWD")"#]),
            (&bash, r#"-c ". <(echo \"ls $PWD\")""#, vec![]),
            (&wsl, "", vec![".", "x", "$PWD"]),
            (&bash, "", vec!["-c", r#"cmd //c dir "$PWD""#]),
            (&app, "", vec!["--run", r#"bash -c "ls $PWD""#]),
            (&app, "sh -c", vec![held]),
            (&cmd, "", vec!["/c", "BASH.exe", "-c", held]),
            (&wsl, "", vec!["bash", "-c", held]),
            (&windows_bash, "", vec!["-c", held]),
        ] {
            for name in ["docs y", "a&b", "a;b", "a$b"] {
                assert!(!starts(exe, own, &typed, &chosen(name), user), "{} {own} {typed:?} in {name}", exe.display());
            }
            assert!(starts(exe, own, &typed, &chosen("docs"), user), "{typed:?}");
        }
        // a dot that is a folder, and names that only hold one of these words
        for text in [r#"find . -name x -newer "$PWD""#, r#"ls; if grep -r "a b" . ; then ls "$PWD"; fi"#, r#"cp ./a .. "$PWD/b.c""#, r#"ls resource aliases "$PWD""#] {
            assert!(starts(&bash, "", &["-c", text], &chosen("a;b y"), user), "{text:?}");
        }
        // wsl hands on its line as written, `\"$PWD\"` for this
        for typed in [["ls", "$PWD"], ["ls", "\"$PWD\""]] {
            assert!(!starts(&wsl, "", &typed, &chosen("docs y"), user), "{typed:?}");
        }
        assert!(starts(&app, "", &["$PWD"], &chosen("docs y"), user), "no shell reads it");
        // every way to a start: the shortcut's own arguments and folder, the open folder, each of the rights, and after error 740
        for rights in [user, Rights::AskIfNeeded, Rights::Administrator] {
            assert!(!starts(&bash, r#"-c "ls $PWD""#, &[], &chosen("docs y"), rights));
            assert!(!starts(&bash, "", &["-c", "ls $PWD"], &Folders { shortcut: Some(folder("docs y")), ..Default::default() }, rights));
        }
        let open = Folders { open: Some(folder("docs y")), ..Default::default() };
        assert!(!starts(&bash, "", &["-c", "ls $PWD"], &open, Rights::AskIfNeeded));
        // (as administrator the open folder is not used: beside the program, which is a plain one)
        assert!(starts(&bash, "", &["-c", "ls $PWD"], &open, Rights::Administrator));
        let beside = folder("docs y").join("bash.exe");
        std::fs::write(&beside, "").unwrap();
        let typed = ["-c", "ls $PWD"].map(|t| Arg::Text(t.into()));
        let again = super::start_by(&beside, "", &typed, &Folders { open: Some(folder("docs")), ..Default::default() }, Rights::AskIfNeeded,
            |_| Err(std::io::Error::from_raw_os_error(740)), |_, _, _| panic!("asked for the rights"));
        assert_eq!(again.unwrap_err().downcast_ref(), Some(&Refused::StartFolderInSh));
        let _ = std::fs::remove_dir_all(&base);
    }

    /// The files come after the shortcut's own arguments, never inside the last one, whatever quote it left open.
    #[cfg(windows)]
    #[test]
    fn a_quote_left_open_does_not_take_the_files_in() {
        for (own, want) in [(r#"-o "a b"#, r#"-o "a b""#), (r#""C:\a b\"#, r#""C:\a b\\""#), (r#"DIR="C:\a b""#, r#"DIR="C:\a b""#), (r#"say \""#, r#"say \""#)] {
            assert_eq!(super::closed(own).unwrap(), want);
        }
        // two quotes in a row inside quotes: Windows' own splitting ends the quoted text there, a C program's goes on with it
        for own in [r#""a"""#, r#""a""b"#, r#""a"" b""#, r#""""\""#] {
            if let Ok(text) = super::closed(own) {
                assert!(!super::quote_open_for_c(&text), "{own} became {text}");
                assert_eq!(super::split_arguments(&format!("{text} next")).unwrap().last().unwrap(), "next", "{own} became {text}");
            }
        }
    }

    /// Issue 1290: `cmd /c ... {selection}` with "a(bc).txt" was refused. The path goes to cmd in quotes now, where the parentheses
    /// and the space are plain; a path with a character cmd would still act on, even in quotes, is refused as before.
    #[test]
    fn cmd_gets_a_path_with_parentheses_in_quotes_and_still_refuses_an_ampersand() {
        let dir = std::env::temp_dir().join(format!("rf-cmd-paren-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let input = dir.join("a (bc).txt");
        let output = dir.join("out (1).txt");
        std::fs::write(&input, "paren data").unwrap();
        let cmd = std::path::PathBuf::from(std::env::var("ComSpec").unwrap_or_else(|_| r"C:\Windows\System32\cmd.exe".into()));
        let text = |s: &str| Arg::Text(s.into());
        let args = vec![text("/c"), text("copy"), text("/Y"), Arg::Path(input.clone().into_os_string()), Arg::Path(output.clone().into_os_string())];
        assert_eq!(launch(cmd.clone(), args).unwrap(), None);
        let until = std::time::Instant::now() + std::time::Duration::from_secs(4);
        let copied = loop {
            if let Ok(c) = std::fs::read_to_string(&output)
                && !c.is_empty()
            {
                break c;
            }
            assert!(std::time::Instant::now() < until, "cmd did not copy the file with parentheses in its name");
            std::thread::sleep(std::time::Duration::from_millis(20));
        };
        assert_eq!(copied, "paren data");
        let refused = launch(cmd, vec![text("/c"), text("type"), Arg::Path(dir.join("x & y.txt").into_os_string())]);
        assert!(refused.is_err(), "an ampersand still reaches cmd's parsing");
        let until = std::time::Instant::now() + std::time::Duration::from_secs(4);
        while std::fs::remove_dir_all(&dir).is_err() && std::time::Instant::now() < until {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }

    #[test]
    fn batch_shortcut_receives_a_file_path_with_spaces_and_ampersand() {
        batch_shortcut_receives("spaces", "file & name.txt");
    }

    #[test]
    fn batch_shortcut_receives_a_file_path_with_special_characters_and_no_space() {
        batch_shortcut_receives("plain", "a&b^%PATH%(1).txt");
    }

    fn batch_shortcut_receives(folder: &str, name: &str) {
        let dir = std::env::temp_dir().join(format!("rf-quick-command-{folder}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let input = dir.join(name);
        let output = dir.join("copied.txt");
        let batch = dir.join("receive.bat");
        let shortcut = dir.join("receive.lnk");
        std::fs::write(&input, "test data").unwrap();
        std::fs::write(&batch, b"@copy /Y \"%~1\" \"%~dp0copied.txt\" >nul\r\n").unwrap();
        rf_win::shortcut::create(&shortcut, &batch).unwrap();
        assert_eq!(launch(shortcut, vec![Arg::Path(input.into_os_string())]).unwrap(), None);
        let until = std::time::Instant::now() + std::time::Duration::from_secs(4);
        let copied = loop {
            if let Ok(contents) = std::fs::read_to_string(&output)
                && !contents.is_empty()
            {
                break contents;
            }
            assert!(std::time::Instant::now() < until, "the batch file did not copy the argument");
            std::thread::sleep(std::time::Duration::from_millis(20));
        };
        assert_eq!(copied, "test data");

        // cmd.exe can still hold the batch file open after writing the output.
        let until = std::time::Instant::now() + std::time::Duration::from_secs(4);
        loop {
            match std::fs::remove_dir_all(&dir) {
                Ok(()) => break,
                Err(err) if err.raw_os_error() == Some(32) && std::time::Instant::now() < until => {
                    std::thread::sleep(std::time::Duration::from_millis(20));
                }
                Err(err) => panic!("could not clean up the batch test: {err}"),
            }
        }
    }
}
