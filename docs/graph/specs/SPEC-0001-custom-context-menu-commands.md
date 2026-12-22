---
status: draft
status_date: 2026-12-22
owner: architect
---

# SPEC-0001: custom commands in the right-click menu

## 0. Metadata
- **Identifier:** SPEC-0001-custom-context-menu-commands
- **Date:** 2026-12-22
- **Contract form:** kinds
- **Trust path:** yes (starts programs with file names in their arguments, some as administrator)
- **Sign-offs:** product [ ] · architect [x] · tester [ ] · security [x] (2026-12-22, signoff3: D7 holds as written; its one open case, `"$PWD"` handed on through `xargs`, was accepted by the owner as a limit, the closing condition signoff3 stated. No code change since.)

## 1. Summary
A command made in Settings › Toolbar (`QuickCommand`, `crates/rf-settings/src/quick_command.rs`) can also stand in the right-click menu, only where its conditions fit. It is the same list, editor and launch path as today, extended.

## 2. Scope and decisions
- **In:** our own menu for the file list's items and background (`ctx_menu.rs` `items_menu`, `background_menu`) and for one folder or drive in the sidebar and on Home's cards (`workspace.rs` `sidebar_menu_at`, the only menu a drive has); and, for the same places, Windows' classic menu (see the note below).
- **Out:** phones and other shell folders, the Recycle Bin, the replaced desktop, tabs, macOS; deeper submenus; `{selection}` inside a longer token (stays literal, as today).
- **Windows' classic menu** (note, 2026-12-22). It is optional: a right click opens our own menu unless the user turned on Settings › Menu › "Always the classic Windows menu" (`menu.always_classic`, off by default; a value saved in the file stays). It holds our menu's rows themselves, turned into Windows' rows (`ctx_menu/classic.rs`), not a list of its own; the commands stand in it as one block under ours, with the same conditions, submenus, lines and icons, and run through the same `quick_commands::run`. A command is never left out for a row of the same name. Our own menu still opens inside an archive, on a server, while other programs' extensions are left out after a crash, and when Windows' menu does not come within 3 seconds.
- **D1** One list: `Settings.toolbar_commands` keeps its key, so export and import already treat it as a program key (`settings_transfer.rs` `PROGRAM_KEYS`). Its order is the order in the toolbar and in the menu.
- **D2** New fields are only bool, text and number. `parse_lenient` drops the whole `toolbar_commands` key when one value in it does not deserialize, so an enum added later would cost an older version every command.
- **D3** `off_toolbar` is added: without it every menu command would also take a toolbar button.
- **D4** Rights are an enum in code: `AsUser` (files dropped on a program, the desktop: unchanged, never elevated), `AskIfNeeded` (a normal command), `Administrator`. No bare bool in `launch`/`start`.
- **D5** An elevated batch file is started through System32's `cmd.exe` with a line built here. Windows' own `runas` for batch files is `cmd /C "%1" %*`, where `&` in a file name runs a command. The line is `<system folder>\cmd.exe /e:ON /v:OFF /d /s /c ""<batch>" "<arg>" …"`: the system folder from `GetSystemDirectoryW`, never `ComSpec` or `SystemRoot` (the user's environment can change them); `/d` so that no AutoRun command runs elevated; every argument in quotes, a trailing `\` doubled. When cmd itself is the program, `/d` is put before all its arguments. A shortcut's own arguments are split, and each piece is checked and quoted like the others.
- **D6** An elevated start never takes the open folder as its working folder unless the command's own field says so: cmd looks for a program there before `PATH`, so a `robocopy.bat` in Downloads would run as administrator (lookup tried 2026-12-22, without elevation).
- **D7** `{folder}` inside a longer token is refused wherever a shell reads the command. Refusing single characters is not enough, because a space alone splits the name: `cmd /c "del /q {folder}\*.tmp"` in a folder `x victim` deleted `victim\*.tmp` (tried 2026-12-22). The working folder field covers that use. The same holds for a whole path (`{selection}`, `{folder}`, a dropped file) where no quotes around it are sure to reach the shell:
  - PowerShell started by cmd, conhost or any other program gets no path unless `-File` stands before it, whatever the name is. Before `-File` only switches that PowerShell knows may stand; those of pwsh (`-WorkingDirectory`, `-Login`, `-SettingsFile`) only when the program is pwsh, because Windows PowerShell 5.1 reads an unknown switch and all that follows as a command.
  - cmd started by another program (or a batch file started by conhost or Windows Terminal) gets no path with a space of any kind or one of `,;=()`: `conhost cmd /c del {selection}` with a file `x,victim.txt` deleted `victim.txt` (tried 2026-12-22). When cmd is the command's own program, the path is put in quotes here and these characters are allowed, unless the text before the path leaves those quotes in doubt, that is, it has a `^"` (plain text to cmd, no quote) or an odd number of quotes among its typed arguments: `cmd /c echo 5^" & rd /s /q old` with a file `x,victimdir` deleted `victimdir` (tried 2026-12-22). A variable in that text leaves them in doubt too, because cmd puts it in before it reads the quotes: any `%…%` with a `:` in it (a substring or a substitution; `%PATH:"=%` takes its own quote away), `%CMDCMDLINE%`, and a `%NAME%` whose value holds a `"` or a `^`; the same between two `!`, which `/v:on` turns on (`rd /s /q old!Q!`). `cmd /c set P=%PATH:"=%& rd /s /q old` with the same file deleted `victimdir` (tried 2026-12-22). A variable without these in its value (`%USERPROFILE%`) is allowed. The values are those rustyfiles itself has: a variable that is different for the administrator, or that the command sets itself, is not seen. The same holds for a batch file whose shortcut has one of these in its own arguments.
  - The folder a command starts in is held to the same rule where cmd puts its name into the text itself, with or without a path among the arguments: `%CD%`, `%__CD__%`, `%=C:%` (the folder of a drive), a part of one (`%CD:~3%`), and the same between two `!`. `cmd /c echo %CD%` in a folder `a&md pwned` ran `md`, and so did `echo !CD!|more` with `/v:on`. A name with one of `FOR_CMD`'s characters is refused in quotes too, because the quotes do not always hold: `start "" "%CD%\x.bat"`, `cmd /c "%CD%\x.bat"` and a nested `cmd /c` ran `md` there (all tried 2026-12-22). A name with a space or one of `,;=()` is refused unless cmd is the command's own program (or it is a batch file's shortcut) and `"%CD%"` stands in quotes that are sure to hold, judged like the quotes before a path (such lines are run in the test: the whole name arrives). Where cmd gives the name to PowerShell without `-File`, wsl or bash, the rule of a path there holds for every name that has more than letters, digits and `\ / : . - _ ~`. The folder looked at is the one the command really starts in, also after error 740. Not seen: a folder the command goes to itself, and one it reads another way (`for %i in (.) do del %~fi`).
  - A Unix shell (bash, sh, wsl) reads the name of the folder it starts in from `$PWD`, `${PWD}` with whatever follows the name in the braces, `$OLDPWD`, `$DIRSTACK`, `$(pwd)` or `` `pwd` ``, and splits it at a space and takes `[1]` for a pattern when no quotes stand around it: `bash -c "rm -r $PWD/old"` in a folder `docs y` deleted the folder `docs` beside it, and in `docs[1]` the name became `docs1` (tried 2026-12-22, Git's bash). A name with a space of any kind or one of `[ * ? (` is refused there. `"$PWD"` in double quotes is allowed where bash or sh is the command's own program, and such lines were run: the whole name arrives. A `$(…)` around it needs quotes of its own. Counted as standing in no quotes: text in single quotes or behind a backslash (`trap` runs it later); a text with a backtick, a here-document, a comment (a `#` at the start of a word, so after a space or one of `; & | ( ) < >`), `case`, `$'…'`, a line joined with a backslash or a CR; and any argument when one without a space has a quote in it, which Git's bash reads its own way. Quotes do not count at all for wsl, which hands its line on as written (from what is known of it; no distribution was there to try), so `"$PWD"` is refused there too. Where the text is read more than once (another program starts the shell, another shell is named in it, `eval`, `trap`, `source`, its other name `.`, an alias (`alias`, `BASH_ALIASES`), Windows' own `bash.exe`), every name that has more than letters, digits and `\ / : . - _ ~` is refused, in quotes too: `source <(echo "echo $PWD")` in a folder `docs;touch ran` ran `touch` (tried 2026-12-22). That goes for `. "$PWD/x"` as well. A `.` that stands alone is taken for a folder only after a plain command word (`find . -name x`). The folder looked at is the one the command really starts in, also after error 740. Not seen: a copy the command makes itself (`d="$PWD"; rm -r $d`), other programs that tell the folder (`$(realpath .)`), what a script file does, and text written so that the check does not know it: a command name with a quote or a backslash in it (`so''urce`, `\so\urce`, `ev\al`), a `.` after `>|file`, `mapfile -C`, `PROMPT_COMMAND` (all but the last ran `touch` in the folder `docs;touch ran`, 2026-12-22; `PROMPT_COMMAND` needs an interactive shell and was not run).
- All decisions are reversible; D1 and D2 fix a persisted format, additive only.

## 3. User-facing behavior
1. Settings › Appearance › Toolbar buttons › Custom commands. Each row has Up, Down, Edit, Remove; Up is disabled on the first row, Down on the last.
2. The dialog (title now "Custom command") adds: working folder; "Run as administrator" (Windows only); "Show on the toolbar" (on); "Show in the right-click menu" (off). Turning the last one on opens: Files, Folders, Drives, Empty area of a folder (Files and Folders are ticked the first time); extensions; name pattern; fewest and most items; submenu name; "Line above".
3. A right click shows the fitting commands as one block with a line above it, just before "Show more options" (sidebar and Home: at the end). Each has its label and icon (`menu_label`, `icon_path`; the terminal icon until the picture is loaded or if there is none).
4. **States.** Nothing fits: no block, no line. Off or not fitting: absent, never greyed. Starting: the menu closes at once, nothing waits on the interface thread. Failed: the notice "Could not start the program" with the reason. UAC refused: nothing is shown.
5. **Keyboard.** The rows are ordinary `fluent_menu` items: Menu key or Shift+F10 opens as today, Up/Down move, Right opens the submenu, Left leaves it, Enter runs, Esc closes. They get no access key, so none of ours or Windows' is taken. In the dialog Tab reaches every control, Space toggles, Enter saves, Esc cancels.

## 4. Functional contracts

### Contract: CMD_OLD_SETTINGS_UNCHANGED
- **Given** a settings file written before this change, **when** it is loaded and saved, **then** every command is equal to before, runs the same, is in no right-click menu, and no new key is written for it
- **Check:** test

### Contract: CMD_MENU_MATCH
- **Given** a command with `context.shown` and a target: a background folder, or items each of kind file, folder or drive (from the listing, no disk read; a drive is a path without a parent), **when** the menu is built, **then** the row is there only if every item's kind is ticked, every *file* has one of the extensions, every item's name fits the pattern, and the count is within the limits (§6). A background needs only its tick and the pattern on the folder's name
- **Check:** test

### Contract: CMD_MENU_LAYOUT
- **Given** the fitting commands in list order, **when** the block is laid out, **then** commands with the same trimmed submenu name share one submenu at the first one's place; `line_above` draws a line at the command's level (for a submenu's first command, above the submenu row); a line at the start or end of a level or next to another is dropped
- **Check:** test

### Contract: CMD_IN_CLASSIC_MENU
- **Given** the user turned the classic menu on (`always_classic = true`; off by default), **when** it opens on a place of §2, **then** every row of our own menu for that place is in it or stands behind Windows' row for the same command, and every fitting custom command is in it, whatever Windows' rows are called; a chosen row does what it does in our menu
- **Check:** test

### Contract: CMD_NOT_FOR_VIRTUAL_ITEMS
- **Given** items or a folder inside an archive, or on an FTP/SFTP place, **when** the menu opens, **then** no custom command is shown, because a program could not open the path
- **Check:** run — `cargo run -p rf-app --bin rustyfiles`, right click inside a .zip with a command that fits every file

### Contract: CMD_MENU_ARGUMENTS
- **Given** a command run from a menu, **when** its placeholders are filled, **then** `{selection}` is the items the menu was opened for (not a later selection) and `{folder}` the open folder; in the sidebar and on Home the item's parent, or the drive itself
- **Check:** run — `cargo run -p rf-app --bin rustyfiles` with its own `RUSTYFILES_CONFIG_DIR`; the command is a batch file that writes `%*` and `%CD%` to a file

### Contract: CMD_FOLDER_IN_TOKEN
- **Given** `{folder}` inside a longer token (`--dir={folder}`, `{folder}\out`), **when** the arguments are made, **then** the token is one argument with the folder put in, spaces included; `C:\` followed by `\out` gives `C:\out`; `refusal` reads the token's own text as `Arg::Text` and its filled value as `Arg::Path`. The command is refused whatever the folder's name is (D7) when the token's own text names a shell (`shells_in`), or when the program or its other arguments make a shell read the command (cmd, conhost, Windows Terminal, wsl, bash, PowerShell without `-File`); a batch file as the program is allowed. The folder is put in once: `{folder}`, `{selection}` or `%NAME%` in a folder's own name stays as it is
- **Check:** test

### Contract: CMD_START_PATH
- **Given** any command, with any rights, **when** it runs, **then** it goes through `program_launch::start`: separate arguments, the program and `refusal` checks before anything starts, off the interface thread, never a shell string (the one line built for cmd is D5's). An elevated start, and the second start after error 740, use the same resolved program and arguments that passed the checks
- **Check:** run — `cargo test -p rf-app program_launch` (its refusal tests), and the review reads that no new path starts a program

### Contract: CMD_WORKING_FOLDER
- **Given** a working folder (variables and `{folder}` allowed), **when** the command runs, **then** it starts there, also for a shortcut; empty means as today (the shortcut's own, else the open folder, else beside the program); for an elevated start (D6) the shortcut's own if it exists, else beside the program. Variables are expanded in the user's text before the folder is put in, never in the folder's name
- **Check:** run — `cargo run -p rf-app --bin rustyfiles`, the batch file of CMD_MENU_ARGUMENTS

### Contract: CMD_ELEVATED
- **Given** a command with "Run as administrator", **when** it runs, **then** Windows' prompt comes and the program gets exactly the arguments an ordinary run gives it. A batch file goes through D5, and each `%~n` it reads is that argument. The working folder is the elevated one of CMD_WORKING_FOLDER, after error 740 too
- **Check:** test

### Contract: CMD_740_ASKS
- **Given** an ordinary command whose program demands administrator rights (`spawn` fails with error 740), **when** it runs, **then** it is started once more as in CMD_ELEVATED; a dropped file's program (`AsUser`) is not, and fails with a plain sentence instead of "os error 740"
- **Check:** run — `cargo run -p rf-app --bin rustyfiles`, a command for a program whose manifest asks for administrator rights, then a file dropped on that program; the owner answers the prompt

### Contract: CMD_REORDER
- **Given** a command that is not at the end it is moved to, **when** Up or Down is pressed, **then** it changes places with its neighbour in Settings, toolbar and menu; if the list changed meanwhile nothing moves (the check `controls` makes for Remove)
- **Check:** run — `cargo run -p rf-app --bin rustyfiles`: reorder two commands, open the menu, restart, open it again

## 6. Data shapes
Added to `QuickCommand`, each `#[serde(default)]` and not written at its default; `context` is last (TOML tables follow plain values).

| Field | Type, default | Meaning |
|---|---|---|
| `working_dir` | text, "" | absolute after `{folder}` and variables are filled |
| `elevated` | bool, false | run as administrator |
| `off_toolbar` | bool, false | no toolbar button or dropdown row (inverse of the switch) |
| `context.shown` | bool, false | in the right-click menu |
| `context.files`, `.folders`, `.drives`, `.background` | bool, false | where; none ticked = nowhere |
| `context.extensions` | text, "" | `jpg; .png *.tar.gz`: split at `;` `,` space, leading `*` and `.` ignored; the file name ends in "." + one of them, any case; empty = every file |
| `context.name` | text, "" | `rf_core::entry::matches_patterns`; blank = every name (that function says no to a blank one); a drive's name is its path |
| `context.min`, `.max` | u32, 0 | 0 = no limit; not used for the background |
| `context.submenu` | text, "" | submenu name; empty = in the menu itself |
| `context.line_above` | bool, false | separator |

## 7. Failure modes
| Trigger | Response |
|---|---|
| Saving with `shown` and no place ticked, `max` below `min`, or a working folder neither absolute nor starting with `{folder}` or a variable | the dialog stays open with its error line; nothing is saved |
| The working folder does not exist | notice naming it; nothing starts (no silent fallback to another folder) |
| The folder a command starts in (its own field, a shortcut's, the open one or beside the program) begins with two slashes (`\\server\share`, `\\?\C:\x`), and cmd reads the command: cmd itself, a batch file, or cmd started by another program (D7) | notice that says to give the network folder a drive letter or to choose another working folder; nothing starts, no prompt. cmd would run it in `C:\Windows`. Not for files dropped on a program (`AsUser`): there is no working folder to choose, and they run as they do from Explorer |
| `refusal` says no | its own notice, before any UAC prompt |
| A path for PowerShell that cmd or another program starts without `-File` before the path, or with a switch before `-File` that this PowerShell does not know (D7) | notice that says to use `-File`; nothing starts |
| A path with a space or one of `,;=()` for cmd that another program starts (D7) | notice that says to give it to a batch file directly; nothing starts |
| A path with a space or one of `,;=()` for cmd itself, or a batch file, after a text with `^"`, a quote left open, or a variable that can change the quotes (`%NAME:…%`, a value with `"` or `^`) (D7) | the same notice; nothing starts |
| cmd reads `%CD%`, `%__CD__%`, `%=C:%` or the same between two `!`, and the start folder's name has one of `FOR_CMD`'s characters, or a space or one of `,;=()` outside quotes that are sure to hold (D7) | notice that says to put `"%CD%"` in quotes for a space, or to start the command in another folder; nothing starts, no prompt |
| bash, sh or wsl reads `$PWD`, `$OLDPWD`, `$DIRSTACK` or `$(pwd)`, and the start folder's name has a space or one of `[ * ? (` where no double quotes are sure to hold it, or any character that is not plain where the text is read more than once (D7) | notice that says to put `"$PWD"` in quotes, or to start the command in another folder; nothing starts, no prompt |
| A shortcut's arguments are not valid Unicode | notice; its target and folder are used exactly as stored, never a similar name |
| An elevated start and a shortcut whose own folder is relative | that folder is passed over: beside the program (D6) |
| Elevated batch file and one of `FOR_CMD`'s characters in its path or in any argument: a file, the folder, the user's text, a shortcut's own (after splitting) | notice, no prompt |
| Elevated batch file whose whole line is longer than cmd's 8191 characters | notice, no prompt |
| `{folder}` inside a longer token of a command a shell reads (D7) | notice that says to use the working folder, or `{folder}` as an argument of its own; nothing starts |
| Elevated run with a path that is not valid Unicode | notice; the path is never replaced by a similar one |
| UAC refused | silent; not tried again |
| Command line too long, program missing | the system's or today's message in the notice |
| `elevated` on Linux (a copied settings file) | notice from `rf-linux`'s `run_elevated`; never started without the rights |
| An older version saves the file | it drops the new fields of the commands; accepted |

## 8. Files to touch
- `crates/rf-settings/src/quick_command.rs`: fields, matching and layout as pure functions.
- `crates/rf-app/src/quick_commands.rs`: dialog, Up/Down, token filling, menu rows, `run`; `settings_view.rs` ("Custom commands" rows).
- `crates/rf-app/src/program_launch.rs`: rights, mixed token, 740; callers in `ops.rs` and `shell/desktop/operations.rs` pass `AsUser`.
- `crates/rf-app/src/ctx_menu.rs`, `workspace.rs` (sidebar menu; toolbar skips `off_toolbar`).
- `crates/rf-win/src/shell.rs`: `run_elevated` with a ready argument line; its twin in `crates/rf-linux/src/platform.rs`.
- Texts through `tx(tr, en)`, as the file does now.

## 9. Acceptance criteria
- [ ] AC-1: an old settings file gives the same toolbar and the same menu — maps to CMD_OLD_SETTINGS_UNCHANGED
- [ ] AC-2: a command for `jpg;png`, 2 to 5 files, shows for 2 pictures and not for 1, 6, or a picture with a folder — maps to CMD_MENU_MATCH
- [ ] AC-3: order, line and submenu are as set, by mouse and by keyboard alone — maps to CMD_MENU_LAYOUT, CMD_REORDER
- [ ] AC-4: a file named `a&calc.txt` never starts calc, elevated or not — maps to CMD_START_PATH, CMD_ELEVATED
- [ ] AC-5: `cargo test -p rf-settings -p rf-app` passes and the menu, submenu and dialog are shown in screenshots, light and dark — maps to CMD_MENU_LAYOUT
- [ ] AC-6: with a `robocopy.bat` in the open folder, an elevated batch file that calls `robocopy` and has no working folder set runs Windows' own — maps to CMD_ELEVATED, CMD_WORKING_FOLDER

## 10. Test design (proposed; the tester confirms)
| Risk (what breaks, for whom) | Test (file::name, lowest level) | Covers | Origin | Status |
|---|---|---|---|---|
| A user's commands vanish or appear in menus after the update; the existing round trip covers `in_menu` only | crates/rf-settings/src/quick_command.rs::old_commands_load_and_save_as_they_were | CMD_OLD_SETTINGS_UNCHANGED | design | green |
| A command meant for pictures is offered for, and run on, other files | crates/rf-settings/src/quick_command.rs::a_command_shows_only_where_it_fits | CMD_MENU_MATCH | design | green |
| Rows lost or in the wrong submenu | crates/rf-settings/src/quick_command.rs::lines_and_submenus | CMD_MENU_LAYOUT | design | green |
| A folder's name reaches a shell through a longer token | crates/rf-app/src/quick_commands.rs::a_folder_inside_a_token_is_one_checked_argument | CMD_FOLDER_IN_TOKEN | security control | green |
| A file's name runs as a command with administrator rights; no run can cover the characters | crates/rf-app/src/program_launch.rs::an_elevated_line_never_runs_a_name | CMD_ELEVATED | security control | green |
| A space in a folder's name makes a shell act on another folder | crates/rf-app/src/program_launch.rs::a_shell_never_reads_a_folder_inside_a_token | CMD_FOLDER_IN_TOKEN | security control | green |
| A file's name reaches a shell that another program starts, or PowerShell through a switch it does not know | crates/rf-app/src/program_launch.rs::a_shell_named_in_the_shortcuts_arguments_is_guarded_too, ::a_dropped_name_is_refused_where_the_shell_would_run_it | CMD_START_PATH | security control | green |
| `cmd /c "<path with a space>" {selection}` runs another program | crates/rf-app/src/program_launch.rs::what_is_typed_for_cmd_runs_the_program_it_names | CMD_START_PATH, CMD_ELEVATED | security control | green |
| A `^"`, an open quote or a variable before a path takes it out of its quotes | crates/rf-app/src/program_launch.rs::a_path_cmd_would_split_needs_quotes_that_are_sure_to_hold_it | CMD_START_PATH, CMD_ELEVATED | security control | green |
| The name of the folder a command starts in runs, or splits the line, through `%CD%`; no run covers the spellings and the quotes | crates/rf-app/src/program_launch.rs::cmd_does_not_run_the_name_of_the_folder_it_starts_in | CMD_START_PATH, CMD_ELEVATED, CMD_WORKING_FOLDER | security control | green |
| `bash -c "rm -r $PWD/old"` deletes the folder beside the one meant, because the shell splits the start folder's name; no run covers the spellings and the quotes | crates/rf-app/src/program_launch.rs::a_unix_shell_does_not_split_the_name_of_the_folder_it_starts_in | CMD_START_PATH, CMD_ELEVATED, CMD_WORKING_FOLDER | security control | green |
| An argument that is harmless in an ordinary start runs a command as administrator | crates/rf-app/src/program_launch.rs::cmd_gets_the_same_line_with_and_without_administrator_rights | CMD_ELEVATED | security control | green |
| A shortcut starts a file of a similar name | crates/rf-win/src/shortcut.rs::a_target_that_is_not_valid_unicode_is_not_taken_for_another_file | CMD_START_PATH | security control | green |
| An imported command runs as administrator and the question does not say so | crates/rf-app/src/settings_view.rs::it_says_when_the_files_commands_run_as_administrator | CMD_ELEVATED | security control | green |
| A command meant for a network folder (`del *.tmp`) runs in `C:\Windows`; no share can be counted on for a run, and the spellings are several | crates/rf-app/src/program_launch.rs::cmd_is_not_started_in_a_folder_it_leaves_for_windows_own | CMD_WORKING_FOLDER, CMD_ELEVATED | security control | green |
| A program lying in the open folder runs as administrator | crates/rf-app/src/program_launch.rs::an_elevated_start_does_not_use_the_open_folder | CMD_ELEVATED, CMD_WORKING_FOLDER | security control | green |
| A command, or a row of ours, is missing in Windows' menu or runs another row's action; a menu open on a shell thread is out of a run's reach here | crates/rf-app/src/ctx_menu/classic.rs::our_menu_is_whole_in_windows_menu | CMD_IN_CLASSIC_MENU | design | green |
| A command or a row of ours that the user hid comes back, or Windows' New and Send to go with the programs' commands | crates/rf-app/src/ctx_menu/classic.rs::hidden_commands_stay_hidden_and_windows_own_rows_stay | CMD_IN_CLASSIC_MENU | design | green |
| In a language that names the button and the row differently Windows' delete runs without our question and Rename does nothing | crates/rf-app/src/ctx_menu/classic.rs::our_rows_are_known_as_windows_commands_in_every_language | CMD_IN_CLASSIC_MENU | bug | green |
| A second right click opens a menu inside the first, whose submenus come up empty; its timing is out of a run's reach | crates/rf-app/src/ctx_menu/classic.rs::one_classic_menu_at_a_time | CMD_IN_CLASSIC_MENU | bug | green |
| A chosen row does nothing because the selection was read in another order | crates/rf-app/src/ctx_menu/classic.rs::the_same_selection_in_another_order_is_the_same | CMD_IN_CLASSIC_MENU | bug | green |
| A submenu, a tick or a command with Windows' name is lost on its way into the real menu | crates/rf-win/src/ctxmenu.rs::our_rows_are_whole_in_a_real_menu | CMD_IN_CLASSIC_MENU | design | green |
| Delete or Paste is there twice, or runs Windows' way instead of ours | crates/rf-win/src/ctxmenu.rs::a_command_of_windows_the_app_carries_out_is_the_apps | CMD_IN_CLASSIC_MENU | design | green |
| Icons with a bright rim or of the wrong size | crates/rf-app/src/ctx_menu/classic.rs::a_picture_is_made_for_a_menu | CMD_IN_CLASSIC_MENU | design | green |
| The rename box opens in an inactive window after the menu (replaces `classic_new_item_outcomes_open_a_rename_box`) | crates/rf-app/src/ctx_menu/classic.rs::what_goes_on_in_our_window_brings_it_back | CMD_IN_CLASSIC_MENU | bug | green |
| A right click opens Windows' menu for a user who did not choose it, or a user who chose it gets ours or loses other menu settings | crates/rf-app/src/settings.rs::our_own_menu_is_the_default_and_a_saved_choice_stays | CMD_IN_CLASSIC_MENU | design | green |

Cases the security controls owe:
- **An elevated line:** each `FOR_CMD` character (CR and LF are among them) in the batch path, a file, the folder, the user's text and a shortcut's own arguments is refused; `(`, `)`, `;`, `,`, `=`, a space and a trailing `\` arrive unchanged; `.BAT`, `.Cmd` and a shortcut to a batch file take the same way; another `ComSpec` changes nothing; U+2028, U+2029 and NEL arrive unchanged.
- **A folder in a token:** refused for `cmd`, `CMD.EXE`, `%ComSpec%`, `p^ower"shell"`, a shortcut whose own arguments name a shell, and a program given `--run "cmd /c dir {folder}"`; allowed for an `.exe`, a batch file, PowerShell with `-File`, and `--cmd-line={folder}`.
- **Working folder:** a plain program, a shortcut and the second start after 740, each with the field empty and set.
- **The start folder's name:** each spelling of D7, any case, with a caret or a CR in it, whole or a part; typed, in a shortcut, in both; `/c`, `/k` and switches our reading does not know (`"/c"`, `x/c`); quotes that hold and quotes that do not; cmd itself, a batch file's shortcut, conhost, Windows Terminal and `%ComSpec%`; the chosen, the shortcut's and the open folder, each of the three rights, and the second start after 740.
- **The start folder's name in a Unix shell:** each spelling of D7; in quotes, in none, in single ones, in and around a `$(…)`; a comment (after a space, `)`, `<` and `>`), a here-document, `$'…'`, `case`, a joined line, CR and U+2028; longer names (`$PWDS`, `$pwdx`) allowed; bash, sh, wsl, Windows' `bash.exe`, cmd and another program that start one, a shell, `eval`, `source`, `.` or an alias inside, and a `.` that is a folder allowed; typed and in a shortcut; the chosen, the shortcut's and the open folder, each of the three rights, and the second start after 740.
- **n/a:** import or alias renames, and text only inside a comment: the checks read a command, not source. A copy of a shell under another name stays unseen, as `refusal` says today.

## 11. Open questions
- **Accepted limit (owner, 2026-12-22):** `bash -c "find \"$PWD\" -name '*.tmp' | xargs rm"` in a folder `docs y` deletes a file `docs` beside it (run, Git's bash). The quotes hold and the shell passes the name whole, so D7 is kept; `xargs` then splits its input at the space. `find … -print0 | xargs -0 rm` is safe (run).
- **Limits the security review takes as they are:** the `cmd` checks go case by case (owner, 2026-12-22); what D7 lists as not seen, spellings written to hide a command included; shells are known by name only, so a renamed copy, a shell behind a variable, and a script or unlisted program that hands its arguments to a shell get paths unchecked; a batch file on a network folder that files are dropped on runs in `C:\Windows`, as from Explorer (§7).
- An elevated program may start in System32 whatever folder is asked for (`shell.rs`, `chosen_admin_terminal`); the dialog's help says to pass `{folder}`.

## 12. Changelog
- 2026-12-22 — created in `draft`.
- 2026-12-22 — security review (sec-spec1): D5 made exact, D6 and D7 added; CMD_FOLDER_IN_TOKEN, CMD_START_PATH, CMD_WORKING_FOLDER, CMD_ELEVATED, §7, AC-6 and §10 follow. Signed as amended; a change to any of these needs the signature again.
- 2026-12-22 — security findings (fix-launch2): D7 now covers whole paths for PowerShell and cmd that another program starts; D5 puts `/d` first for cmd itself; four rows in §7 and four in §10. The security signature is owed again for these.
- 2026-12-22 — security findings (fix-final): D7's cmd bullet corrected for `^"` and open quotes; an elevated line quotes the user's text as an ordinary start does; one row in §7 and two in §10. The security signature is still owed.
- 2026-12-22 — security re-check (sec-recheck): the `^"`, open-quote and equal-line fixes hold. Signature withheld: cmd takes the quote inside a substitution (`%PATH:"=%`) away with the expression, `closed_for_cmd` and `cmd_keeps_quotes` count it, and `/c echo %PATH:"=% & rd /s /q old` with a dropped file `x,victimdir` deleted `victimdir` (run, both rights; a batch file's shortcut too, as the user).
- 2026-12-22 — security finding (fix-subst): D7's cmd bullet and its row in §7 now cover variables before a path: `%NAME:…%`, `%CMDCMDLINE%`, a value with `"` or `^`, and the same between two `!`; the test of the row in §10 has the cases. The security signature is still owed.
- 2026-12-22 — owner's decision: keep the case-by-case `cmd` checks; the stricter rule (refuse any path `cmd` would split when the command's text holds `%`, `!` or `^`) is not taken. The fix-subst change has had no security re-check and the signature stays unticked.
- 2026-12-22 — owner's directive: Windows' classic menu is in scope and the default on Windows; CMD_IN_CLASSIC_MENU, the note in §2 and seven rows in §10 added. The launch path (D4 to D7) is unchanged. The security signature is still owed.
- 2026-12-22 — review findings (fix-classic): three rows added in §10 and one widened (commands known by their verb, one classic menu at a time, the selection as a set, rows switched off); the Origin `defect` is now `bug`. No contract changed.
- 2026-12-22 — security re-check (sec-final2): the fix-subst change holds. The contracts on the launch path hold as written, 11 guards were removed one at a time and a test failed each time, and the classic menu's rows reach the same `quick_commands::run`. The owner's case-by-case rule is taken as decided. Signature withheld for one case that neither D7 nor its limits name: `cmd /c echo %CD%` in a folder `a&md pwned` ran `md`, and `cmd /c "del /q %CD%\*.tmp"` in a folder `x victim` deleted `victim\*.tmp` (run, also with the elevated line, without the rights; elevated it needs the working folder `{folder}`). `refusal` returns early there, because the command has no path argument. To close: refuse it for such folders, or the owner accepts it and D7 says so.
- 2026-12-22 — security finding (fix-sec3): D7 has a bullet for the start folder's name (`%CD%` and its other spellings), with a row in §7 and one in §10; it closes the case sec-final2 left open. The case-by-case rule stays. The security signature is still owed.
- 2026-12-22 — security re-check (last-check): fix-sec3 holds; the check and its two halves were removed one at a time and the test of its row in §10 failed each time, and further lines (a nested `for /f`, a pipe, `(…)`, quotes cmd takes away) got the whole name or were refused. Signature withheld for CMD_WORKING_FOLDER: cmd does not start in a network folder (`\\server\share`) but in `C:\Windows`, and nothing says so. With the working folder `\\localhost\d$\…`, `cmd /c cd` and a batch file both ran in `C:\Windows` (run, also with the elevated line, without the rights), against the row in §7 "no silent fallback to another folder". To close: refuse such a folder for cmd and batch files, or the owner accepts it and §11 says so.
- 2026-12-22 — security finding (fix-dialog): a command cmd reads is refused when the folder it would start in is a network folder, with a row in §7 and one in §10; it closes the case last-check left open. cmd was run in `\\localhost\d$\…`, `//localhost/d$/…`, `\\?\D:\…` and `\\?\UNC\localhost\d$\…` and stood in `C:\Windows` each time. Not looked at: the `DisableUNCCheck` value in the registry, with which cmd does start there; it is refused all the same. The security signature is still owed.
- 2026-12-22 — security re-check (signoff): fix-dialog holds. cmd and a batch file were run with 11 spellings of a start folder, as the command's own, the shortcut's and the open one, with the ordinary and the elevated line (without the rights): none ran in `C:\Windows`. The network-folder check was removed or narrowed in 5 ways and its test failed each time. No contract is broken. Signature withheld for the `$PWD` case in §11, which no contract names and the owner has not decided: a folder's name, chosen by whoever made the folder, can make such a command delete another folder. To close: the owner accepts it in §11, or it is refused and re-checked.
- 2026-12-22 — security finding (fix-pwd): the `$PWD` case is refused, not accepted: D7 has a bullet for bash, sh and wsl, with a row in §7 and one in §10, and the open question in §11 is gone. `sh` is known to this check only; a file's path given to `sh` is not looked at. The security signature is still owed.
- 2026-12-22 — security re-check (signoff2): fix-pwd closes the case it was made for; the check was removed or weakened in 6 ways and the test of its row in §10 failed each time, and what it allows in quotes, in a shortcut's `""$PWD""` too, arrived whole in Git's bash and sh. Signature withheld for two texts it lets through (both run, bash and sh, as the user). (1) Text read more than once by `source`, `.` or an alias: `source <(echo "echo $PWD")` in a folder `docs;touch ran` ran `touch`; `eval` is refused there, these are not, and D7 does not list them as not seen. (2) A comment right after `)`: `(true)#"`, then on the next line `printf '<%s>' $PWD #"`, split the name `docs y`, though D7 counts a text with a comment as standing in no quotes; it takes a line break, which a shortcut or an imported settings file can hold. To close: treat `source`, `.` and `alias` like `eval`, and `)` as a place before a comment; or the owner accepts them and D7 says so; then a re-check of these two.
- 2026-12-22 — security findings (fix-sh2): `source`, `.` and an alias count as reading the text again, like `eval`, and `#` starts a comment after `)`, `<` and `>` too; D7's bullet for a Unix shell and its cases in §10 say so. It is meant to close the two cases signoff2 left open. The security signature is still owed.
- 2026-12-22 — security re-check (signoff3): fix-sh2 holds. `source`, `.` (after `&&`, `then`, `while`, `{`, a line break, a tab, an assignment, in a function), `alias` and `BASH_ALIASES`, and a comment after `)`, `<` and `>` were refused in Git's bash and sh in the folders `docs y`, `docs[1]` and `docs;touch ran`; `find .` with `"$PWD"` still starts. Each of the six parts of the fix was taken out in turn and the test of its row in §10 failed each time. D7 and §11 now name the spellings that stay unseen. Signature withheld for the `xargs` case in §11, which no contract names and the owner has not decided. It is not part of fix-sh2. To close: the owner accepts it in §11, or it is refused and that one check is looked at again.
- 2026-12-22 — owner's decision: the `xargs` case is accepted as a limit (§11); security signature ticked on signoff3's condition.
- 2026-12-22 — owner's feedback after trying the build: our own menu is the default again and Windows' classic menu is optional; the note in §2, CMD_IN_CLASSIC_MENU's Given and its settings row in §10 follow. What the classic menu holds and the launch path (D4 to D7) are unchanged.
