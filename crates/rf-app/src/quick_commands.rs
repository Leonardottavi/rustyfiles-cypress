//! The user's own commands: running one, its rows in the right-click menu, and its row and dialog in Settings › Toolbar.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use gpui_kit::assets::IconName as L;
use gpui_kit::component::input::InputState;
use gpui_kit::component::{Icon, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use crate::fluent_menu::{Item, MenuIcon};
use crate::i18n::tx;
use crate::image_cache::ImageCache;
use crate::program_launch::{Arg, Folders, Rights, accepts_program, launch, launch_error, split_arguments};
use crate::settings::{self, Settings};
use crate::theme::Palette;

pub use rf_settings::quick_command::QuickCommand;
use rf_settings::quick_command::{MenuRow, MenuTarget, expand, expand_path, menu_rows};

const FOLDER: &str = "{folder}";

fn no_folder() -> anyhow::Error {
    anyhow::anyhow!("{}", tx("Önce bir klasör açın.", "Open a folder first."))
}

/// The user's text with `folder` put in, each piece of the text read by `read` before that: nothing in the folder's own name is a
/// placeholder or a variable. One separator where both bring one (`C:\` and `\out`).
fn with_folder(text: &str, folder: &Path, read: impl Fn(&str) -> String) -> OsString {
    let mut filled = OsString::new();
    for (i, piece) in text.split(FOLDER).enumerate() {
        let piece = read(piece);
        let mut piece = piece.as_str();
        if i > 0 {
            filled.push(folder);
            if folder.as_os_str().to_string_lossy().ends_with(std::path::is_separator) {
                piece = piece.strip_prefix(std::path::is_separator).unwrap_or(piece);
            }
        }
        filled.push(piece);
    }
    filled
}

/// The folder the command asks to run in; `None` when its field is empty.
fn working_folder(command: &QuickCommand, folder: Option<&Path>) -> anyhow::Result<Option<PathBuf>> {
    let text = command.working_dir.trim().trim_matches('"');
    if text.is_empty() {
        return Ok(None);
    }
    anyhow::ensure!(folder.is_some() || !text.contains(FOLDER), no_folder());
    Ok(Some(with_folder(text, folder.unwrap_or(Path::new("")), expand).into()))
}

/// The program's arguments for this run (folder and selection put in).
fn program_arguments(command: &QuickCommand, folder: Option<&Path>, selected: &[PathBuf]) -> anyhow::Result<Vec<Arg>> {
    let mut arguments = Vec::new();
    for token in split_arguments(&command.arguments)? {
        match token.to_str() {
            Some(FOLDER) => arguments.push(Arg::Path(folder.ok_or_else(no_folder)?.as_os_str().to_owned())),
            Some("{selection}" | "%sel%") => {
                anyhow::ensure!(!selected.is_empty(), "{}", tx("Önce dosyaları seçin.", "Select files first."));
                arguments.extend(selected.iter().map(|p| Arg::Path(p.as_os_str().to_owned())));
            }
            Some(text) if text.contains(FOLDER) => {
                let filled = with_folder(text, folder.ok_or_else(no_folder)?, str::to_owned);
                arguments.push(Arg::Mixed { text: token, filled });
            }
            _ => arguments.push(Arg::Text(token)),
        }
    }
    Ok(arguments)
}

fn valid_program(program: &str) -> bool {
    let expanded = expand_path(program);
    !expanded.is_empty() && (!rf_core::addrcmd::has_dir_part(&expanded) || Path::new(&expanded).is_absolute())
}

/// Why the dialog does not save `command`.
fn problem(command: &QuickCommand) -> Option<&'static str> {
    let (dir, menu) = (command.working_dir.as_str(), &command.context);
    let from_variable = dir.strip_prefix('%').is_some_and(|rest| rest.contains('%'));
    if !valid_program(&command.program) {
        Some(tx("Programın adını veya tam yolunu girin.", "Enter a program name or absolute path."))
    } else if command.icon.as_ref().is_some_and(|icon| !Path::new(&expand_path(icon)).is_absolute()) {
        Some(tx("Simge dosyasının tam yolunu girin.", "Enter the full path to an icon file."))
    } else if !(dir.is_empty() || dir.starts_with(FOLDER) || from_variable || Path::new(dir).is_absolute()) {
        Some(tx("Çalışma klasörünün tam yolunu girin veya {folder} ile başlatın.", "Enter the full path of the working folder, or begin it with {folder}."))
    } else if menu.shown && !menu.has_place() {
        Some(tx("Komutun sağ tık menüsünde nerede görüneceğini seçin.", "Choose where in the right-click menu the command is shown."))
    } else if menu.max > 0 && menu.max < menu.min {
        Some(tx("En çok öğe sayısı en azdan küçük olamaz.", "The most items cannot be fewer than the fewest."))
    } else {
        None
    }
}

pub(crate) fn run(command: QuickCommand, folder: Option<PathBuf>, selection: &[PathBuf], window: &mut Window, cx: &mut App) {
    let filled = program_arguments(&command, folder.as_deref(), selection).and_then(|a| Ok((a, working_folder(&command, folder.as_deref())?)));
    let (arguments, chosen) = match filled {
        Ok(filled) => filled,
        Err(err) => return launch_error(err, window, cx),
    };
    let folders = Folders { chosen, shortcut: None, open: folder };
    let rights = if command.elevated { Rights::Administrator } else { Rights::AskIfNeeded };
    let window = window.window_handle();
    let (tx_result, result) = futures::channel::oneshot::channel();
    std::thread::spawn(move || {
        let run = || {
            let program = expand_path(&command.program);
            let path = PathBuf::from(&program);
            let exe = if path.is_absolute() && accepts_program(&path) {
                path
            } else {
                let line = rf_core::addrcmd::CommandLine { program, args: String::new() };
                rf_win::runfind::find(&[line], Path::new(""))
                    .ok_or_else(|| anyhow::anyhow!("{}", tx("Program bulunamadı.", "Program not found.")))?.exe
            };
            launch(exe, arguments, folders, rights)
        };
        let _ = tx_result.send(run());
    });
    cx.spawn(async move |cx| match result.await {
        Ok(Ok(Some(folder))) => {
            cx.update(|cx| crate::workspace::route_ipc_shown(folder.to_string_lossy().into_owned(), cx));
        }
        Ok(Err(err)) => {
            let _ = window.update(cx, |_, window, cx| launch_error(err, window, cx));
        }
        _ => {}
    }).detach();
}

/// The commands that fit `target` as rows of its right-click menu, each run with `folder` and `selection`. Read from the settings
/// alone: the menu waits for nothing.
pub(crate) fn menu_items(target: MenuTarget, folder: &Path, selection: &[PathBuf], images: &Entity<ImageCache>, cx: &mut App) -> Vec<Item> {
    let fitting: Vec<QuickCommand> = cx.global::<Settings>().toolbar_commands.iter().filter(|c| c.context.fits(target)).cloned().collect();
    let selection: Rc<[PathBuf]> = selection.into();
    let row = |command: &QuickCommand, cx: &mut App| {
        let picture = command.icon_path().and_then(|path| images.update(cx, |cache, cx| cache.shell_icon_ui(&path, 16, cx)));
        let (command, folder, selection) = (command.clone(), folder.to_path_buf(), selection.clone());
        Item::action(command.menu_label().to_owned(), picture.map_or(MenuIcon::Lucide(L::SquareTerminal), MenuIcon::Image), move |window, cx| {
            run(command.clone(), Some(folder.clone()), &selection, window, cx);
        })
    };
    fn items(rows: Vec<MenuRow>, row: &dyn Fn(usize, &mut App) -> Item, cx: &mut App) -> Vec<Item> {
        rows.into_iter().map(|r| match r {
            MenuRow::Line => Item::Separator,
            MenuRow::Command(i) => row(i, cx),
            MenuRow::Submenu(name, inside) => Item::sub(name, MenuIcon::Lucide(L::Layers), items(inside, row, cx)),
        }).collect()
    }
    items(menu_rows(&fitting.iter().collect::<Vec<_>>()), &|i, cx| row(&fitting[i], cx), cx)
}

/// A check box of the dialog, its name beside it.
fn tick(id: &'static str, label: &'static str, on: bool, p: &Palette, draft: &Entity<QuickCommand>, set: fn(&mut QuickCommand, bool)) -> impl IntoElement {
    let (draft, ring) = (draft.clone(), p.text);
    h_flex()
        .id(id)
        .role(Role::CheckBox)
        .aria_label(label)
        .aria_toggled(if on { Toggled::True } else { Toggled::False })
        .h(px(28.))
        .px_1()
        .gap_2()
        .items_center()
        .flex_shrink_0()
        .rounded(crate::theme::RADIUS_SM)
        .border_1()
        .border_color(transparent_black())
        .cursor_pointer()
        // Tab reaches it, Space flips it
        .tab_index(0)
        .hover(|s| s.bg(p.hover))
        .focus_visible(move |s| s.border_color(ring))
        .child(div()
            .size(px(16.))
            .flex_shrink_0()
            .rounded(px(4.))
            .border_1()
            .border_color(if on { p.accent } else { p.text_secondary })
            .when(on, |d| d.bg(p.accent).flex().items_center().justify_center().child(Icon::new(L::Check).size(px(12.)).text_color(p.accent_text))))
        .child(div().text_sm().text_color(p.text).child(label))
        .on_click(move |_, _, cx| {
            draft.update(cx, |command, cx| {
                set(command, !on);
                cx.notify();
            });
            cx.refresh_windows();
        })
}

/// A text field of the dialog under its name.
fn field(name: &'static str, input: &Entity<InputState>) -> Div {
    v_flex().gap_2().flex_1().min_w_0().child(name).child(crate::text_menu::input(input))
}

pub(crate) fn edit(index: Option<usize>, window: &mut Window, cx: &mut App) {
    let current = index.and_then(|i| cx.global::<Settings>().toolbar_commands.get(i)).cloned();
    let initial = current.clone().unwrap_or_default();
    // what the check boxes say; the texts are in their fields until the command is saved
    let draft = cx.new(|_| initial.clone());
    let count = |n: u32| if n == 0 { String::new() } else { n.to_string() };
    let mut text = |value: String, hint: &'static str| cx.new(|cx| InputState::new(window, cx).default_value(value).placeholder(hint));
    let working_dir = text(initial.working_dir, tx("Açık klasör", "The open folder"));
    let extensions = text(initial.context.extensions, "jpg; png");
    let name = text(initial.context.name, "report-*");
    let fewest = text(count(initial.context.min), "1");
    let most = text(count(initial.context.max), tx("Sınırsız", "No limit"));
    let submenu = text(initial.context.submenu, tx("Menünün kendisi", "The menu itself"));
    let label = cx.new(|cx| InputState::new(window, cx).default_value(initial.label).placeholder(tx("Düğme adı", "Button label")));
    let tooltip = cx.new(|cx| InputState::new(window, cx).default_value(initial.tooltip)
        .placeholder(tx("Düğme veya program adı", "Button or program name")));
    let program = cx.new(|cx| InputState::new(window, cx).default_value(initial.program).placeholder(r"C:\Tools\tool.exe"));
    let args = cx.new(|cx| InputState::new(window, cx).default_value(initial.arguments).placeholder("--input {selection}"));
    let icon = cx.new(|cx| InputState::new(window, cx).default_value(initial.icon.unwrap_or_default())
        .placeholder(tx("Program simgesini kullan", "Use the program's icon")));
    let error: Entity<Option<String>> = cx.new(|_| None);
    let initial_focus = std::cell::Cell::new(true);
    window.open_alert_dialog(cx, move |dialog, window, cx| {
        if initial_focus.replace(false) {
            label.focus_handle(cx).focus(window, cx);
        }
        let (label_in, program_in, args_in, icon_in, err, current) = (label.clone(), program.clone(), args.clone(), icon.clone(), error.clone(), current.clone());
        let tooltip_in = tooltip.clone();
        let (draft_in, dir_in, extensions_in, name_in) = (draft.clone(), working_dir.clone(), extensions.clone(), name.clone());
        let (fewest_in, most_in, submenu_in) = (fewest.clone(), most.clone(), submenu.clone());
        let now = draft.read(cx).clone();
        let places = now.context.clone();
        let palette = crate::theme::Palette::for_window(window);
        let browse = {
            let icon = icon.clone();
            crate::settings_view::button("browse-command-icon", &palette, tx("Gözat…", "Browse…"), move |window, cx| pick_icon(icon.clone(), window, cx))
        };
        dialog
            .title(tx("Özel komut", "Custom command"))
            .bg(palette.card_bg)
            .width(px(500.))
            .show_cancel(true)
            .child(v_flex().gap_2()
                .child(h_flex().gap_2()
                    .child(field(tx("Düğme adı (isteğe bağlı)", "Button label (optional)"), &label))
                    .child(field(tx("Araç ipucu (isteğe bağlı)", "Tooltip (optional)"), &tooltip)))
                .child(tx("Program yolu veya PATH üzerindeki adı", "Program path or name on PATH"))
                .child(crate::text_menu::input(&program))
                .child(tx("Bağımsız değişkenler (isteğe bağlı)", "Arguments (optional)"))
                .child(crate::text_menu::input(&args))
                .child(div().text_sm().child(tx(
                    "{folder} açık klasörü, {selection} seçilen her yolu ayrı bir bağımsız değişken olarak ekler.",
                    "{folder} passes the current folder. {selection} passes each selected path as a separate argument.",
                )))
                .child(tx("Çalışma klasörü (isteğe bağlı)", "Working folder (optional)"))
                .child(crate::text_menu::input(&working_dir))
                .when(cfg!(windows), |d| d.child(div().text_sm().child(tx(
                    "Yönetici olarak çalışan komut, klasör yazılmazsa açık klasörde değil programının yanında başlar. Bazı programlar yine de System32'de başlar; klasörü {folder} ile verin.",
                    "Run as administrator, a command with no folder here starts beside its program, not in the open folder. Some programs start in System32 all the same; pass them {folder}.",
                ))))
                .child(tx("Simge (isteğe bağlı)", "Icon (optional)"))
                .child(h_flex().items_center().gap_2().child(div().flex_1().min_w_0().child(crate::text_menu::input(&icon))).child(browse))
                .child(v_flex().pt_1()
                    .when(cfg!(windows), |d| d.child(tick("command-elevated", tx("Yönetici olarak çalıştır", "Run as administrator"), now.elevated, &palette, &draft, |c, on| c.elevated = on)))
                    .child(tick("command-on-toolbar", tx("Araç çubuğunda göster", "Show on the toolbar"), !now.off_toolbar, &palette, &draft, |c, on| c.off_toolbar = !on))
                    .when(!now.off_toolbar, |d| d.child(div().pl_6().child(tick("command-in-menu", tx("Açılır menüde göster", "Show in menu"), now.in_menu, &palette, &draft, |c, on| c.in_menu = on))))
                    .child(tick("command-in-context-menu", tx("Sağ tık menüsünde göster", "Show in the right-click menu"), places.shown, &palette, &draft, |c, on| {
                        c.context.shown = on;
                        if on && !c.context.has_place() {
                            (c.context.files, c.context.folders) = (true, true);
                        }
                    })))
                .when(places.shown, |d| d.child(v_flex().pl_6().gap_2()
                    .child(h_flex().flex_wrap().gap_x_3()
                        .child(tick("command-for-files", tx("Dosyalar", "Files"), places.files, &palette, &draft, |c, on| c.context.files = on))
                        .child(tick("command-for-folders", tx("Klasörler", "Folders"), places.folders, &palette, &draft, |c, on| c.context.folders = on))
                        .child(tick("command-for-drives", tx("Sürücüler", "Drives"), places.drives, &palette, &draft, |c, on| c.context.drives = on))
                        .child(tick("command-for-background", tx("Klasörün boş alanı", "Empty area of a folder"), places.background, &palette, &draft, |c, on| c.context.background = on)))
                    .child(h_flex().gap_2()
                        .child(field(tx("Dosya uzantıları (boş: hepsi)", "File extensions (empty: all)"), &extensions))
                        .child(field(tx("Ad kalıbı (boş: hepsi)", "Name pattern (empty: all)"), &name)))
                    .child(h_flex().gap_2()
                        .child(field(tx("En az öğe", "Fewest items"), &fewest))
                        .child(field(tx("En çok öğe", "Most items"), &most)))
                    .child(field(tx("Alt menü adı (isteğe bağlı)", "Submenu name (optional)"), &submenu))
                    .child(tick("command-line-above", tx("Üstünde çizgi", "Line above"), places.line_above, &palette, &draft, |c, on| c.context.line_above = on))))
                .children(error.read(cx).clone().map(|msg| div().text_color(rgb(0xd84949)).child(msg))))
            .on_ok(move |_, _, cx| {
                let trimmed = |input: &Entity<InputState>| input.read(cx).value().trim().to_owned();
                let path = |input: &Entity<InputState>| trimmed(input).trim_matches('"').to_owned();
                // (empty: no limit)
                let count = |input: &Entity<InputState>| Some(trimmed(input)).filter(|t| !t.is_empty()).map_or(Ok(0), |t| t.parse::<u32>());
                let mut command = draft_in.read(cx).clone();
                command.label = trimmed(&label_in);
                command.program = path(&program_in);
                command.arguments = args_in.read(cx).value().to_string();
                command.icon = Some(path(&icon_in)).filter(|icon| !icon.is_empty());
                command.tooltip = trimmed(&tooltip_in);
                command.working_dir = path(&dir_in);
                command.context.extensions = trimmed(&extensions_in);
                command.context.name = trimmed(&name_in);
                command.context.submenu = trimmed(&submenu_in);
                let message = match (count(&fewest_in), count(&most_in)) {
                    (Ok(min), Ok(max)) => {
                        (command.context.min, command.context.max) = (min, max);
                        problem(&command)
                    }
                    _ => Some(tx("Öğe sayısı için bir tam sayı girin.", "Enter a whole number for the count of items.")),
                };
                if let Some(message) = message {
                    err.update(cx, |error, cx| {
                        *error = Some(message.into());
                        cx.notify();
                    });
                    cx.refresh_windows();
                    return false;
                }
                settings::update(cx, |s| match index {
                    Some(i) if s.toolbar_commands.get(i) == current.as_ref() => s.toolbar_commands[i] = command,
                    Some(_) => {}
                    None => s.toolbar_commands.push(command),
                });
                true
            })
    });
}

fn pick_icon(input: Entity<InputState>, window: &Window, cx: &mut App) {
    let window = window.window_handle();
    let (send, receive) = futures::channel::oneshot::channel();
    let title = tx("Simge seçin", "Choose an icon");
    let files = tx("Simge dosyaları", "Icon files");
    rf_win::sta::run(move |owner| {
        let _ = send.send(rf_win::dialogs::pick(owner, title, rf_win::dialogs::Pick::File { filters: &[(files, "*.ico;*.png;*.exe;*.lnk")] }));
    });
    cx.spawn(async move |cx| {
        if let Ok(Some(path)) = receive.await {
            let _ = window.update(cx, |_, window, cx| input.update(cx, |input, cx| {
                input.set_value(path.to_string_lossy().into_owned(), window, cx);
            }));
        }
    }).detach();
}

/// Up and Down change a command's place in the toolbar and in the menu alike. Nothing moves when the list changed since the button
/// was drawn.
fn move_command(commands: &mut [QuickCommand], index: usize, command: &QuickCommand, up: bool) {
    let other = if up { index.checked_sub(1) } else { Some(index + 1) };
    if let Some(other) = other.filter(|&i| i < commands.len()) && commands.get(index) == Some(command) {
        commands.swap(index, other);
    }
}

pub(crate) fn controls(index: usize, command: QuickCommand, p: &Palette) -> impl IntoElement {
    ViewElement::new(Controls { index, command, p: *p })
}

/// See [`controls`]: built when its row is laid out, when the number of commands can be asked.
struct Controls {
    index: usize,
    command: QuickCommand,
    p: Palette,
}

impl RenderOnce for Controls {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        use crate::settings_view::button;
        let Self { index, command, p } = self;
        let last = index + 1 >= cx.global::<Settings>().toolbar_commands.len();
        let arrow = |id: &'static str, icon: L, tip: &'static str, enabled: bool, up: bool| {
            let command = command.clone();
            div()
                .id((id, index))
                .role(Role::Button)
                .aria_label(tip)
                .size(px(32.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(crate::theme::RADIUS_SM)
                .bg(p.hover)
                .border_1()
                .border_color(p.border)
                .child(Icon::new(icon).size(px(16.)).text_color(p.text_secondary))
                .when(!enabled, |d| d.opacity(0.4))
                .when(enabled, |d| d
                    .cursor_pointer()
                    .tab_index(0)
                    .hover(|s| s.bg(p.pressed))
                    .active(|s| s.opacity(0.8))
                    .focus_visible(move |s| s.border_color(p.text))
                    .tooltip(move |w, cx| gpui_kit::component::tooltip::Tooltip::new(tip).build(w, cx))
                    .on_click(move |_, _, cx| settings::update(cx, |s| move_command(&mut s.toolbar_commands, index, &command, up))))
        };
        h_flex().gap_2()
            .child(arrow("quick-command-up", L::ChevronUp, crate::t!("Yukarı taşı"), index > 0, true))
            .child(arrow("quick-command-down", L::ChevronDown, crate::t!("Aşağı taşı"), !last, false))
            .child(button(("edit-quick-command", index), &p, tx("Düzenle", "Edit"), move |window, cx| edit(Some(index), window, cx)))
            .child(button(("remove-quick-command", index), &p, tx("Kaldır", "Remove"), move |_, cx| {
                settings::update(cx, |s| {
                    if s.toolbar_commands.get(index) == Some(&command) {
                        s.toolbar_commands.remove(index);
                    }
                });
            }))
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;
    use std::path::Path;

    use super::{Arg, QuickCommand, program_arguments, valid_program};

    #[test]
    fn an_icon_only_command_does_not_require_a_button_label() {
        let mut command: QuickCommand = serde_json::from_str(r#"{"program":"C:\\Tools\\update_all.bat","tooltip":"Update tools"}"#).unwrap();
        assert_eq!(command.button_label(), None);
        assert_eq!(command.name(), "update_all");
        assert_eq!(command.tooltip_text(), "Update tools");
        assert_eq!(command.menu_label(), "Update tools");
        command.tooltip.clear();
        assert_eq!(command.tooltip_text(), "update_all");
    }

    #[test]
    fn toolbar_accepts_environment_paths_and_commands_saved_before_icons() {
        let command: QuickCommand = serde_json::from_str(r#"{"label":"Editor","program":"%SystemRoot%\\notepad.exe","arguments":"\"%sel%\""}"#).unwrap();
        assert!(valid_program(&command.program));
        assert!(!valid_program(r"relative\tool.exe"));
        assert!(command.icon.is_none());
        assert_eq!(command.button_label(), Some("Editor"));
        assert_eq!(command.tooltip_text(), "Editor");
        assert!(!command.in_menu);
        assert_eq!(command.icon_path(), Some(format!(r"{}\notepad.exe", std::env::var("SystemRoot").unwrap())));
        let path = Path::new(r"C:\A folder\file.txt").to_path_buf();
        assert_eq!(program_arguments(&command, None, std::slice::from_ref(&path)).unwrap(), vec![Arg::Path(path.into_os_string())]);
    }

    #[test]
    fn placeholders_keep_spaces_and_expand_to_separate_arguments() {
        let command = QuickCommand { label: "Tool".into(), program: "tool.exe".into(), arguments: r#"--name "two words" {folder} {selection}"#.into(), ..Default::default() };
        let folder = Path::new(r"C:\A folder\");
        let files = [folder.join("one & two.txt"), folder.join("три.txt")];
        let arguments = program_arguments(&command, Some(folder), &files).unwrap();
        assert_eq!(arguments, [
            Arg::Text(OsString::from("--name")),
            Arg::Text(OsString::from("two words")),
            Arg::Path(folder.as_os_str().to_owned()),
            Arg::Path(files[0].clone().into_os_string()),
            Arg::Path(files[1].clone().into_os_string()),
        ]);
        assert!(program_arguments(&command, Some(folder), &[]).is_err());
        assert!(program_arguments(&command, None, &files).is_err());
    }

    /// The folder's own name is never read again: what looks like a placeholder or a variable in it stays.
    #[cfg(windows)]
    #[test]
    fn a_folder_inside_a_token_is_one_checked_argument() {
        use super::working_folder;
        let mixed = |text: &str, filled: &str| Arg::Mixed { text: text.into(), filled: filled.into() };
        let command = QuickCommand { arguments: r#"--dir={folder} "{folder}\a b" {selection}{folder}"#.into(), working_dir: r"{folder}\%SystemDrive%\x".into(), ..Default::default() };
        let folder = Path::new(r"D:\a {folder} {selection} %SystemRoot%");
        assert_eq!(program_arguments(&command, Some(folder), &[]).unwrap(), [
            mixed("--dir={folder}", r"--dir=D:\a {folder} {selection} %SystemRoot%"),
            mixed(r"{folder}\a b", r"D:\a {folder} {selection} %SystemRoot%\a b"),
            mixed("{selection}{folder}", r"{selection}D:\a {folder} {selection} %SystemRoot%"),
        ]);
        assert_eq!(program_arguments(&command, Some(Path::new(r"C:\")), &[]).unwrap()[1], mixed(r"{folder}\a b", r"C:\a b"));
        assert!(program_arguments(&command, None, &[]).is_err());
        let drive = std::env::var("SystemDrive").unwrap();
        assert_eq!(working_folder(&command, Some(folder)).unwrap().unwrap(), Path::new(&format!(r"D:\a {{folder}} {{selection}} %SystemRoot%\{drive}\x")));
        assert!(working_folder(&command, None).is_err());
        assert_eq!(working_folder(&QuickCommand::default(), None).unwrap(), None);
    }

    #[test]
    fn putting_a_command_in_the_menu_survives_a_settings_round_trip() {
        let command: QuickCommand = toml::from_str("label = 'My tool'\nprogram = 'tool.exe'\ntooltip = 'Run the tool'\nin_menu = true").unwrap();
        let saved = toml::to_string(&command).unwrap();
        let restored: QuickCommand = toml::from_str(&saved).unwrap();
        assert_eq!(command, restored);
        assert!(restored.in_menu);
        assert_eq!(restored.menu_label(), "My tool");
    }
}
