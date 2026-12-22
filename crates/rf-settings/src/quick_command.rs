//! A command of the user's own, on the toolbar and in the right-click menu (Settings → Toolbar): the value in the settings file, its
//! plain readings, where in the menu it fits and how the menu's block of them is laid out. Running it is rf-app's `quick_commands.rs`.

use std::ffi::OsStr;
use std::path::Path;

use serde::{Deserialize, Serialize};

fn unset<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
}

/// New fields are a bool, a text or a number only, and are not written at their default: `parse_lenient` drops every command when one
/// value of the list is unknown to it, so an enum added here would cost an older version all of them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuickCommand {
    #[serde(default)]
    pub label: String,
    pub program: String,
    #[serde(default)]
    pub arguments: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub tooltip: String,
    #[serde(default)]
    pub in_menu: bool,
    /// The folder it runs in, `{folder}` and variables allowed; empty: the open folder.
    #[serde(default, skip_serializing_if = "unset")]
    pub working_dir: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub elevated: bool,
    /// No button and no row of the toolbar's own menu.
    #[serde(default, skip_serializing_if = "unset")]
    pub off_toolbar: bool,
    // (last: in TOML a table comes after the plain values)
    #[serde(default, skip_serializing_if = "unset")]
    pub context: ContextMenu,
}

/// Where in the right-click menu a command stands.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ContextMenu {
    #[serde(skip_serializing_if = "unset")]
    pub shown: bool,
    #[serde(skip_serializing_if = "unset")]
    pub files: bool,
    #[serde(skip_serializing_if = "unset")]
    pub folders: bool,
    #[serde(skip_serializing_if = "unset")]
    pub drives: bool,
    #[serde(skip_serializing_if = "unset")]
    pub background: bool,
    /// `jpg; .png *.tar.gz`; empty: every file.
    #[serde(skip_serializing_if = "unset")]
    pub extensions: String,
    /// A pattern as in the filter box (`report-*.pdf;*.md`); blank: every name.
    #[serde(skip_serializing_if = "unset")]
    pub name: String,
    /// The fewest and the most items; 0: no limit.
    #[serde(skip_serializing_if = "unset")]
    pub min: u32,
    #[serde(skip_serializing_if = "unset")]
    pub max: u32,
    /// The submenu it stands in; empty: the menu itself.
    #[serde(skip_serializing_if = "unset")]
    pub submenu: String,
    #[serde(skip_serializing_if = "unset")]
    pub line_above: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemKind {
    File,
    Folder,
    Drive,
}

/// What a right-click menu is opened for, by name; a drive's name is its path ([`place_name`]).
#[derive(Debug, Clone, Copy)]
pub enum MenuTarget<'a> {
    Background(&'a str),
    Items(&'a [(ItemKind, &'a str)]),
}

/// A folder's name, or the whole path of a drive, which has none.
pub fn place_name(path: &Path) -> String {
    path.file_name().unwrap_or(path.as_os_str()).to_string_lossy().into_owned()
}

impl ContextMenu {
    pub fn has_place(&self) -> bool {
        self.files || self.folders || self.drives || self.background
    }

    pub fn fits(&self, target: MenuTarget) -> bool {
        let named = |name: &str| self.name.trim().is_empty() || rf_core::entry::matches_patterns(&self.name, name);
        let items = match target {
            _ if !self.shown => return false,
            MenuTarget::Background(name) => return self.background && named(name),
            MenuTarget::Items(items) => items,
        };
        if items.is_empty() || items.len() < self.min as usize || self.max > 0 && items.len() > self.max as usize {
            return false;
        }
        let endings: Vec<String> = self.extensions.split(|c: char| matches!(c, ';' | ',') || c.is_whitespace())
            .map(|e| e.trim_start_matches(['*', '.']))
            .filter(|e| !e.is_empty())
            .map(|e| rf_core::entry::fold_case(&format!(".{e}")))
            .collect();
        items.iter().all(|&(kind, name)| {
            let ticked = match kind {
                ItemKind::File => self.files && (endings.is_empty() || {
                    let name = rf_core::entry::fold_case(name);
                    endings.iter().any(|e| name.ends_with(e.as_str()))
                }),
                ItemKind::Folder => self.folders,
                ItemKind::Drive => self.drives,
            };
            ticked && named(name)
        })
    }
}

/// A row of the menu's block of commands; a command is its place in the list given to [`menu_rows`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuRow {
    Line,
    Command(usize),
    Submenu(String, Vec<MenuRow>),
}

/// The block's rows, in the commands' order. Commands with the same submenu name share one submenu, at the first one's place. A line
/// stands above its command, or above the submenu whose first command it is, and never first in its level.
pub fn menu_rows(commands: &[&QuickCommand]) -> Vec<MenuRow> {
    fn add(level: &mut Vec<MenuRow>, line: bool, row: MenuRow) {
        if line && !level.is_empty() {
            level.push(MenuRow::Line);
        }
        level.push(row);
    }
    let mut rows = Vec::new();
    for (i, command) in commands.iter().enumerate() {
        let (submenu, line) = (command.context.submenu.trim(), command.context.line_above);
        let shared = rows.iter_mut().find_map(|row| match row {
            MenuRow::Submenu(name, inside) if name == submenu => Some(inside),
            _ => None,
        });
        match shared {
            Some(inside) => add(inside, line, MenuRow::Command(i)),
            None if submenu.is_empty() => add(&mut rows, line, MenuRow::Command(i)),
            None => add(&mut rows, line, MenuRow::Submenu(submenu.to_owned(), vec![MenuRow::Command(i)])),
        }
    }
    rows
}

impl QuickCommand {
    pub fn button_label(&self) -> Option<&str> {
        let label = self.label.trim();
        (!label.is_empty()).then_some(label)
    }

    pub fn name(&self) -> &str {
        self.button_label().unwrap_or_else(|| {
            let program = self.program.trim().trim_matches('"');
            Path::new(program).file_stem().and_then(OsStr::to_str).unwrap_or(program)
        })
    }

    pub fn tooltip_text(&self) -> &str {
        let tip = self.tooltip.trim();
        if tip.is_empty() { self.name() } else { tip }
    }

    pub fn menu_label(&self) -> &str {
        self.button_label().unwrap_or_else(|| self.tooltip_text())
    }

    pub fn icon_path(&self) -> Option<String> {
        let path = expand_path(self.icon.as_deref().unwrap_or(&self.program));
        Path::new(&path).is_absolute().then_some(path)
    }
}

/// `%NAME%` replaced by the variable's value; an unknown one stays as typed.
pub fn expand(text: &str) -> String {
    rf_core::addrcmd::expand_vars(text, &|key| std::env::var(key).ok())
}

pub fn expand_path(text: &str) -> String {
    expand(text.trim().trim_matches('"'))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn menu(context: ContextMenu) -> QuickCommand {
        QuickCommand { program: "tool.exe".into(), context: ContextMenu { shown: true, ..context }, ..Default::default() }
    }

    #[test]
    fn old_commands_load_and_save_as_they_were() {
        let old = "[[toolbar_commands]]\nlabel = \"Editor\"\nprogram = \"tool.exe\"\narguments = \"{selection}\"\nin_menu = true\n\n\
                   [[toolbar_commands]]\nlabel = \"\"\nprogram = \"b.bat\"\narguments = \"\"\ntooltip = \"B\"\nin_menu = false\n";
        let settings = crate::Settings::parse_lenient(old).unwrap();
        assert_eq!(settings.toolbar_commands.len(), 2);
        for c in &settings.toolbar_commands {
            assert!(!c.elevated && !c.off_toolbar && c.working_dir.is_empty());
            assert!(!c.context.fits(MenuTarget::Items(&[(ItemKind::File, "a.txt")])) && !c.context.fits(MenuTarget::Background("a")));
        }
        let file: toml::Table = toml::from_str(old).unwrap();
        assert_eq!(toml::Table::try_from(&settings).unwrap()["toolbar_commands"], file["toolbar_commands"]);

        // and what the new fields hold comes back from the text of the file
        let new = QuickCommand {
            working_dir: r"{folder}\out".into(), elevated: true, off_toolbar: true,
            ..menu(ContextMenu { files: true, extensions: "jpg".into(), max: 5, submenu: "Pictures".into(), line_above: true, ..Default::default() })
        };
        let saved = toml::to_string(&crate::Settings { toolbar_commands: vec![new.clone()], ..Default::default() }).unwrap();
        assert_eq!(crate::Settings::parse_lenient(&saved).unwrap().toolbar_commands, [new]);
    }

    #[test]
    fn a_command_shows_only_where_it_fits() {
        use ItemKind::{Drive, File, Folder};
        let on = |c: &ContextMenu, items: &[(ItemKind, &str)]| menu(c.clone()).context.fits(MenuTarget::Items(items));
        let pictures = ContextMenu { files: true, extensions: "jpg; .png, *.tar.gz".into(), min: 2, max: 5, ..Default::default() };
        let (a, b) = ((File, "a.JPG"), (File, "b.tar.gz"));
        assert!(on(&pictures, &[a, b]));
        assert!(!on(&pictures, &[a]) && !on(&pictures, &[a; 6]) && on(&pictures, &[a; 5]));
        assert!(!on(&pictures, &[a, (File, "ajpg")]) && !on(&pictures, &[a, (File, "b.gz")]));
        assert!(!on(&pictures, &[a, (Folder, "b.jpg")]), "folders are not ticked");
        // the extensions are asked of the files only, the pattern of every item
        let both = ContextMenu { files: true, folders: true, extensions: "jpg".into(), name: "a*".into(), ..Default::default() };
        assert!(on(&both, &[a, (Folder, "Album")]));
        assert!(!on(&both, &[a, (Folder, "b")]));
        assert!(!on(&both, &[]));
        // a drive is not a folder, and its name is its path
        let drive = ContextMenu { drives: true, name: "d:*".into(), ..Default::default() };
        assert!(on(&drive, &[(Drive, r"D:\")]) && !on(&drive, &[(Drive, r"C:\")]) && !on(&both, &[(Drive, r"a:\")]));
        // nothing ticked: nowhere; blank texts: every file
        assert!(!on(&ContextMenu::default(), &[a]));
        assert!(on(&ContextMenu { files: true, extensions: " ; ".into(), name: "  ".into(), ..Default::default() }, &[(File, "none")]));
        // the background asks its tick and the pattern alone
        let back = ContextMenu { background: true, extensions: "jpg".into(), min: 2, name: "Down*".into(), ..Default::default() };
        assert!(menu(back.clone()).context.fits(MenuTarget::Background("downloads")));
        assert!(!menu(back.clone()).context.fits(MenuTarget::Background("Music")) && !on(&back, &[a, a]));
        assert!(!back.fits(MenuTarget::Background("Downloads")), "not shown in the menu at all");
        assert!(!menu(both).context.fits(MenuTarget::Background("a")));
    }

    #[test]
    fn lines_and_submenus() {
        let c = |submenu: &str, line_above| menu(ContextMenu { submenu: submenu.into(), line_above, ..Default::default() });
        let list = [c("", true), c("Tools", true), c("", false), c(" Tools ", true), c("Other", false), c("", true), c("Other", false)];
        use MenuRow::{Command, Line, Submenu};
        assert_eq!(menu_rows(&list.iter().collect::<Vec<_>>()), [
            Command(0),
            Line,
            Submenu("Tools".into(), vec![Command(1), Line, Command(3)]),
            Command(2),
            Submenu("Other".into(), vec![Command(4), Command(6)]),
            Line,
            Command(5),
        ]);
        assert_eq!(menu_rows(&[]), []);
    }
}
