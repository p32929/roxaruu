//! Drawing: title bar, status bar, welcome screen, code view and palette.
//! All chrome sizes scale with `uiFontSize` (14 = 1.0), so a bigger UI font
//! enlarges the chrome in proportion instead of overflowing it.

use eframe::egui::{
    self, Align2, Color32, CursorIcon, FontId, Key, Modifiers, Pos2, Rect, Sense, Stroke,
    StrokeKind, pos2, text::LayoutJob, vec2,
};

use std::path::{Path, PathBuf};

use crate::app::{Answer, App, Focus};
use crate::editor::{char_to_col, col_to_char};
use crate::fonts::{self, Weight};
use crate::keymap::Command;
use crate::terminalpane::Pulse;
use crate::palette::{Mode, Pick};
use crate::theme::{Colors, mix};

pub(crate) mod changes;
mod sidebar;
pub(crate) mod tabstrip;
use tabstrip::Strip;

/// Nerd Font glyphs (VS Code codicons and friends).
pub mod icon {
    use crate::keymap::Command;

    pub const FOLDER: &str = "\u{ea83}";
    pub const FOLDER_OPEN: &str = "\u{eaf7}";
    pub const SIDEBAR: &str = "\u{ebf3}";
    pub const COLLAPSE_ALL: &str = "\u{eac5}";
    pub const EXPAND_ALL: &str = "\u{eb95}";
    pub const FILE: &str = "\u{ea7b}";
    pub const HISTORY: &str = "\u{ea82}";
    pub const GEAR: &str = "\u{eb51}";
    pub const KEYBOARD: &str = "\u{f11c}";
    pub const QUIT: &str = "\u{ea6e}";
    pub const TERMINAL: &str = "\u{ea85}";
    pub const PULSE: &str = "\u{eb31}";
    pub const CHIP: &str = "\u{ec19}";
    pub const ERROR: &str = "\u{ea87}";
    pub const CHECK: &str = "\u{eab2}";
    pub const SEARCH: &str = "\u{ea6d}";
    pub const GO_TO_FILE: &str = "\u{ea94}";
    pub const GO_TO_LINE: &str = "\u{ea90}";
    pub const COMMENT: &str = "\u{ea6b}";
    pub const LINES: &str = "\u{eb17}";
    pub const THEME: &str = "\u{eb5c}";
    pub const FONT: &str = "\u{eb69}";
    pub const CLOSE: &str = "\u{ea76}";
    pub const PALETTE: &str = "\u{eb85}";
    pub const CHEVRON_RIGHT: &str = "\u{eab6}";
    pub const CHEVRON_DOWN: &str = "\u{eab4}";
    pub const CHEVRON_LEFT: &str = "\u{eab5}";
    pub const SAVE: &str = "\u{eb4b}";
    pub const SAVE_ALL: &str = "\u{eb49}";
    pub const CLOSE_ALL: &str = "\u{eac1}";
    pub const UNDO: &str = "\u{eae2}";
    pub const REDO: &str = "\u{ebb0}";
    pub const COPY: &str = "\u{ebcc}";
    pub const PASTE: &str = "\u{eac0}";
    pub const ARROW_LEFT: &str = "\u{ea9b}";
    pub const ARROW_RIGHT: &str = "\u{ea9c}";
    pub const DOT: &str = "\u{ea71}";
    pub const BELL: &str = "\u{eaa2}";
    pub const EDIT: &str = "\u{ea73}";
    pub const WARNING: &str = "\u{ea6c}";
    pub const ADD: &str = "\u{ea60}";
    pub const REMOVE: &str = "\u{eb3b}";
    pub const GRID: &str = "\u{ebeb}";
    pub const MAXIMIZE: &str = "\u{eb4c}";
    pub const RESTORE: &str = "\u{eb4d}";
    // The window's own buttons (off macOS, where they're ours to draw).
    pub const WINDOW_CLOSE: &str = "\u{eab8}";
    pub const WINDOW_MAXIMIZE: &str = "\u{eab9}";
    pub const WINDOW_MINIMIZE: &str = "\u{eaba}";
    pub const WINDOW_RESTORE: &str = "\u{eabb}";
    pub const PASS: &str = "\u{eba4}";
    pub const REPLACE: &str = "\u{eb3d}";
    pub const REPLACE_ALL: &str = "\u{eb3c}";
    pub const CLEAR: &str = "\u{eabf}";
    pub const PIN: &str = "\u{eba0}";
    pub const CASE: &str = "\u{eab1}";
    pub const WHOLE_WORD: &str = "\u{eb7e}";
    pub const WRAP: &str = "\u{eb80}";
    pub const ARROW_UP: &str = "\u{eaa1}";
    pub const ARROW_DOWN: &str = "\u{ea9a}";
    pub const SPLIT: &str = "\u{eb56}";
    pub const CURSOR: &str = "\u{ec5c}";
    pub const NEW_FILE: &str = "\u{ea7f}";
    pub const NEW_FOLDER: &str = "\u{ea80}";
    pub const TRASH: &str = "\u{ea81}";
    pub const EYE: &str = "\u{ea70}";
    pub const LINK: &str = "\u{eb14}";
    pub const CIRCLE: &str = "\u{eabc}";
    pub const TASKS: &str = "\u{eb67}";
    pub const CLIPBOARD: &str = "\u{eac0}";
    pub const QUESTION: &str = "\u{eb32}";
    pub const INFO: &str = "\u{ea74}";
    pub const GITHUB: &str = "\u{ea84}";
    pub const GLOBE: &str = "\u{eb01}";
    pub const DOWNLOAD: &str = "\u{eac2}";
    pub const SOURCE_CONTROL: &str = "\u{ea68}";
    pub const GIT_COMMIT: &str = "\u{eafc}";
    pub const REPO: &str = "\u{ea62}";
    pub const PUSH: &str = "\u{eb41}";
    pub const PULL: &str = "\u{eb40}";
    pub const TABS: &str = "\u{f04e9}";

    /// A file's type icon and its colour (Seti's, as VS Code shows them).
    /// `None`: no known type, the plain page in the caller's colour.
    pub fn for_file(name: &str) -> (&'static str, Option<eframe::egui::Color32>) {
        let rgb = |hex: u32| {
            Some(eframe::egui::Color32::from_rgb(
                (hex >> 16) as u8,
                (hex >> 8) as u8,
                hex as u8,
            ))
        };
        let (blue, green, yellow, orange, red, purple, pink, grey) = (
            0x519aba, 0x8dc149, 0xcbcb41, 0xe37933, 0xcc3e44, 0xa074c4, 0xf55385, 0x6d8086,
        );
        let lower = name.to_ascii_lowercase();
        // Whole names first: they say more than the extension.
        let by_name = match lower.as_str() {
            "dockerfile" | "containerfile" | ".dockerignore" => Some(("\u{e650}", blue)),
            "makefile" | "gnumakefile" | "justfile" | "cmakelists.txt" => {
                Some(("\u{e673}", orange))
            }
            ".gitignore" | ".gitattributes" | ".gitmodules" | ".gitkeep" => {
                Some(("\u{e702}", orange))
            }
            "package.json" | "package-lock.json" | ".npmrc" => Some(("\u{e71e}", red)),
            "yarn.lock" => Some(("\u{e6a7}", blue)),
            "pnpm-lock.yaml" => Some(("\u{e865}", yellow)),
            "tsconfig.json" | "jsconfig.json" => Some(("\u{e69d}", blue)),
            "cargo.toml" | "cargo.lock" | "rust-toolchain" | "rust-toolchain.toml" => {
                Some(("\u{e68b}", orange))
            }
            "go.mod" | "go.sum" | "go.work" => Some(("\u{e627}", blue)),
            "gemfile" | "gemfile.lock" | "rakefile" => Some(("\u{e605}", red)),
            "license" | "license.md" | "license.txt" | "licence" | "copying" => {
                Some(("\u{e60a}", yellow))
            }
            "jenkinsfile" => Some(("\u{e66e}", red)),
            "build.gradle" | "settings.gradle" | "build.gradle.kts" => Some(("\u{e660}", blue)),
            "pom.xml" => Some(("\u{e674}", red)),
            ".editorconfig" => Some(("\u{e652}", grey)),
            ".prettierrc" | ".prettierignore" => Some(("\u{e6b4}", yellow)),
            _ if lower.starts_with(".eslintrc") || lower.starts_with("eslint.config") => {
                Some(("\u{e655}", purple))
            }
            _ if lower.starts_with("webpack.config") => Some(("\u{e6a3}", blue)),
            _ if lower.starts_with("docker-compose") || lower.starts_with("compose.y") => {
                Some(("\u{e650}", blue))
            }
            _ if lower == ".env" || lower.starts_with(".env.") => Some(("\u{e615}", yellow)),
            _ if lower.starts_with("readme") => Some(("\u{e66a}", blue)),
            _ => None,
        };
        let ext = lower.rsplit_once('.').map_or("", |(_, e)| e);
        if let Some((glyph, hex)) = by_name {
            return (glyph, rgb(hex));
        }
        let (glyph, hex) = match ext {
            "rs" => ("\u{e68b}", orange),
            "py" | "pyi" | "pyw" => ("\u{e606}", blue),
            "ipynb" => ("\u{e678}", orange),
            "js" | "mjs" | "cjs" => ("\u{e60c}", yellow),
            "ts" | "mts" | "cts" => ("\u{e628}", blue),
            "jsx" | "tsx" => ("\u{e625}", blue),
            "vue" => ("\u{e6a0}", green),
            "svelte" => ("\u{e697}", red),
            "astro" => ("\u{e6b3}", orange),
            "html" | "htm" | "xhtml" => ("\u{e60e}", orange),
            "css" => ("\u{e614}", blue),
            "scss" | "sass" => ("\u{e603}", pink),
            "less" => ("\u{e60b}", blue),
            "json" | "jsonc" | "json5" => ("\u{eb0f}", yellow),
            "toml" => ("\u{e6b2}", grey),
            "yml" | "yaml" => ("\u{e6a8}", purple),
            "xml" | "plist" | "xsd" => ("\u{e619}", orange),
            "md" | "markdown" | "mdx" => ("\u{e609}", blue),
            "txt" | "text" | "log" => ("\u{e64e}", grey),
            "csv" | "tsv" => ("\u{e64a}", green),
            "go" => ("\u{e627}", blue),
            "c" => ("\u{e649}", blue),
            "h" => ("\u{e649}", purple),
            "cpp" | "cc" | "cxx" | "c++" | "hpp" | "hh" | "hxx" => ("\u{e646}", blue),
            "cs" => ("\u{e648}", blue),
            "java" | "class" | "jar" => ("\u{e66d}", red),
            "kt" | "kts" => ("\u{e634}", orange),
            "scala" | "sc" => ("\u{e68e}", red),
            "swift" => ("\u{e699}", orange),
            "dart" => ("\u{e64c}", blue),
            "rb" | "erb" => ("\u{e605}", red),
            "php" => ("\u{e608}", purple),
            "lua" => ("\u{e620}", blue),
            "zig" => ("\u{e6a9}", orange),
            "nim" => ("\u{e677}", yellow),
            "hs" | "lhs" => ("\u{e61f}", purple),
            "ex" | "exs" => ("\u{e62d}", purple),
            "erl" | "hrl" => ("\u{e62d}", red),
            "clj" | "cljs" | "cljc" | "edn" => ("\u{e642}", green),
            "ml" | "mli" => ("\u{e67a}", orange),
            "elm" => ("\u{e62c}", blue),
            "jl" => ("\u{e624}", purple),
            "r" => ("\u{e68a}", blue),
            "pl" | "pm" => ("\u{e67e}", blue),
            "sh" | "bash" | "zsh" | "fish" | "ksh" => ("\u{e691}", green),
            "ps1" | "psm1" => ("\u{e683}", blue),
            "bat" | "cmd" => ("\u{e629}", green),
            "sql" | "db" | "sqlite" | "sqlite3" => ("\u{e64d}", pink),
            "graphql" | "gql" => ("\u{e662}", pink),
            "proto" => ("\u{e6a4}", grey),
            "tf" | "tfvars" | "hcl" => ("\u{e69a}", purple),
            "nix" => ("\u{e843}", blue),
            "vim" => ("\u{e62b}", green),
            "tex" | "bib" | "sty" => ("\u{e69b}", blue),
            "wasm" | "wat" => ("\u{e6a1}", purple),
            "lock" => ("\u{e672}", grey),
            "env" | "ini" | "cfg" | "conf" | "properties" => ("\u{e615}", grey),
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "ico" | "icns" | "tiff" | "avif" => {
                ("\u{e60d}", purple)
            }
            "svg" => ("\u{e698}", yellow),
            "pdf" => ("\u{e67d}", red),
            "ttf" | "otf" | "woff" | "woff2" => ("\u{e659}", red),
            "mp3" | "wav" | "flac" | "ogg" | "m4a" => ("\u{e638}", red),
            "mp4" | "mov" | "mkv" | "webm" | "avi" => ("\u{e69f}", pink),
            "zip" | "gz" | "tgz" | "tar" | "xz" | "bz2" | "7z" | "rar" | "zst" => {
                ("\u{e6aa}", grey)
            }
            "doc" | "docx" => ("\u{e6a5}", blue),
            "xls" | "xlsx" => ("\u{e6a6}", green),
            _ => return (FILE, None),
        };
        (glyph, rgb(hex))
    }

    /// The shortcuts sheet lists every command that has a key, once.
    #[test]
    fn shortcuts_sheet_lists_every_bound_command_once() {
        use crate::keymap::{COMMANDS, Command, Keymap};
        let (km, _) = Keymap::new(&[]);
        let listed: Vec<Command> = crate::ui::help_sections(&km)
            .into_iter()
            .flat_map(|(_, rows)| rows.into_iter().map(|(c, _)| c))
            .collect();
        for c in COMMANDS {
            let numbered = matches!(c.command, Command::JumpTerminal(n) | Command::GoToTab(n) if n > 1);
            if km.combo_for(c.command).is_some() && !numbered {
                let n = listed.iter().filter(|l| **l == c.command).count();
                assert_eq!(n, 1, "{} is listed {n} times", c.id);
            }
        }
    }

    /// A path too long for the room keeps its end.
    #[test]
    fn long_tab_names_keep_their_extension() {
        let short = |n| crate::ui::short_name(n, 20);
        assert_eq!(short("main.rs"), "main.rs");
        assert_eq!(short("search--three-js-examples-car-racing.md"), "search--three-js….md");
        assert_eq!(short("search--three-js-examples-car-racing.md").chars().count(), 20);
        assert_eq!(short("a-very-long-makefile-without-dots"), "a-very-long-makefil…");
        assert_eq!(short(".a-very-long-hidden-config-file"), ".a-very-long-hidden…");
        assert_eq!(short("notes.a-very-long-extension-indeed"), "notes.a-very-long-e…");
    }

    #[test]
    fn elide_start_keeps_the_end() {
        let fits = |t: &str| t.chars().count() <= 8;
        assert_eq!(crate::ui::elide_start("~/a/b", fits), "~/a/b");
        assert_eq!(crate::ui::elide_start("~/code/shop", fits), "…de/shop");
        assert_eq!(crate::ui::elide_start("abc", |_| false), "…");
    }

    #[test]
    fn file_icons_by_name_then_extension() {
        for name in [
            "Dockerfile",
            "Makefile",
            ".gitignore",
            "Cargo.toml",
            "README.md",
            ".env.local",
        ] {
            assert_ne!(for_file(name).0, FILE, "{name}");
        }
        assert_eq!(for_file("Cargo.toml").0, for_file("main.rs").0);
        assert_eq!(for_file("App.TSX").0, for_file("view.jsx").0);
        assert_eq!(for_file("unknown.xyz"), (FILE, None));
        assert!(for_file("LICENSE").1.is_some());
    }

    pub fn for_command(c: Command) -> &'static str {
        match c {
            Command::Palette => PALETTE,
            Command::GoToFile => GO_TO_FILE,
            Command::OpenFolder => FOLDER_OPEN,
            Command::CloseFolder => CLOSE,
            Command::SelectTheme | Command::NewTheme => THEME,
            Command::SelectUiFont | Command::SelectCodeFont => FONT,
            Command::Settings
            | Command::OpenSettings
            | Command::OpenProjectSettings
            | Command::OpenConfigFolder => GEAR,
            Command::Keybindings | Command::OpenKeybindings => KEYBOARD,
            Command::Help => QUESTION,
            Command::About => INFO,
            Command::NewWindow => WINDOW_RESTORE,
            Command::InstallRox => TERMINAL,
            Command::CheckForUpdates => DOWNLOAD,
            Command::OpenNotificationSettings => BELL,
            Command::Todos => TASKS,
            Command::ClipboardHistory => CLIPBOARD,
            Command::Save => SAVE,
            Command::SaveAll => SAVE_ALL,
            Command::CloseTab => CLOSE,
            Command::CloseAllTabs
            | Command::CloseOtherTabs
            | Command::CloseTabsToRight
            | Command::CloseTabsToLeft
            | Command::CloseSavedTabs => CLOSE_ALL,
            Command::ReopenTab => HISTORY,
            Command::NewFile => NEW_FILE,
            Command::NewFolder => NEW_FOLDER,
            Command::RenameFile => EDIT,
            Command::DeleteFile => TRASH,
            Command::RevealInFinder => FOLDER_OPEN,
            Command::OpenInDefaultApp => LINK,
            Command::OpenInTerminal => TERMINAL,
            Command::CopyPath | Command::CopyRelativePath => COPY,
            Command::NextTab | Command::MoveTabRight => ARROW_RIGHT,
            Command::PrevTab | Command::MoveTabLeft => ARROW_LEFT,
            Command::Undo => UNDO,
            Command::Redo => REDO,
            Command::Copy | Command::Cut => COPY,
            Command::Paste => PASTE,
            Command::SelectAll => EDIT,
            Command::Find | Command::SearchInFiles => SEARCH,
            Command::Replace => REPLACE,
            Command::AddNextOccurrence | Command::AddCursorAbove | Command::AddCursorBelow => {
                CURSOR
            }
            Command::ToggleSplit => SPLIT,
            Command::ToggleWordWrap => WRAP,
            Command::ToggleSidebar => SIDEBAR,
            Command::GoToLine => GO_TO_LINE,
            Command::ToggleComment => COMMENT,
            Command::CollapseFolders => COLLAPSE_ALL,
            Command::OpenTerminalLink => LINK,
            Command::ToggleRemoteAccess | Command::ShowRemoteAddress | Command::SwitchWindow => EYE,
            Command::ZoomIn | Command::ZoomOut | Command::ResetZoom => FONT,
            Command::FullScreen | Command::MaximizeWindow => MAXIMIZE,
            Command::MoveLineUp
            | Command::MoveLineDown
            | Command::DuplicateLineUp
            | Command::DuplicateLineDown
            | Command::DeleteLine
            | Command::InsertLineBelow
            | Command::InsertLineAbove
            | Command::IndentLines
            | Command::OutdentLines => LINES,
            Command::GoToTab(_) => FILE,
            Command::SwitchFocus => TERMINAL,
            Command::ClearTerminal => CLEAR,
            Command::TerminalBottom => ARROW_DOWN,
            Command::TogglePinTab => PIN,
            Command::CopyTerminalOutput => COPY,
            Command::SourceControl => SOURCE_CONTROL,
            Command::GitStage | Command::GitStageAll => ADD,
            Command::GitDiscard => UNDO,
            Command::GitCommit | Command::GitCommitAll => GIT_COMMIT,
            Command::GitPush | Command::GitPushAll => PUSH,
            Command::GitPull | Command::GitPullAll => PULL,
            Command::GitOpenFile => GO_TO_FILE,
            Command::GitMenu => SOURCE_CONTROL,
            Command::FocusSidebar => FILE,
            Command::ToggleTerminal | Command::SwitchTerminal | Command::JumpTerminal(_) => {
                TERMINAL
            }
            Command::NewTerminal => ADD,
            Command::CloseTerminal => CLOSE,
            Command::ToggleTerminalGrid => GRID,
            Command::MaximizeTerminal => MAXIMIZE,
            Command::ZenTerminal => WINDOW_MAXIMIZE,
            Command::Quit => QUIT,
        }
    }
}

/// Menu entries in separated groups: the command, its label, and whether
/// it can run now.
type MenuGroups = Vec<Vec<(Command, &'static str, bool)>>;

/// A right-click menu of commands in separated groups, each with its
/// shortcut; returns the one picked.
fn command_menu(
    ui: &mut egui::Ui,
    groups: &[Vec<(Command, &'static str, bool)>],
    key: &dyn Fn(Command) -> Option<String>,
) -> Option<Command> {
    let mut pick = None;
    for (g, group) in groups.iter().enumerate() {
        if g > 0 {
            ui.separator();
        }
        for &(c, title, enabled) in group {
            let button = egui::Button::new(title).shortcut_text(key(c).unwrap_or_default());
            if ui.add_enabled(enabled, button).clicked() {
                pick = Some(c);
                ui.close();
            }
        }
    }
    pick
}

/// A right-click menu in sections: each a separated group, or (titled) a
/// submenu of its own; every item with its shortcut. Returns the one picked.
fn sectioned_menu(ui: &mut egui::Ui, sections: &MenuSections, key: &dyn Fn(Command) -> Option<String>) -> Option<Command> {
    let mut pick = None;
    let mut first = true;
    for (title, group) in sections {
        match title {
            None => {
                if !std::mem::take(&mut first) {
                    ui.separator();
                }
                pick = pick.or(command_menu(ui, std::slice::from_ref(group), key));
            }
            Some(title) => {
                ui.menu_button(*title, |ui| {
                    pick = pick.or(command_menu(ui, std::slice::from_ref(group), key));
                });
            }
        }
    }
    pick
}

type MenuSections = Vec<(Option<&'static str>, Vec<(Command, &'static str, bool)>)>;

/// A dialog button: its label, the key hint shown on it, and the keys that press it.
struct Btn {
    label: &'static str,
    hint: &'static str,
    keys: &'static [Key],
    primary: bool,
}

/// Narrower than this (in points at the default text size), the file tree
/// is a drawer over the editor and the bars keep only what matters: phones,
/// tablets held upright, a narrow window.
/// A terminal's text against its background, at least (WCAG's ratio for
/// body text, VS Code's default too): `theme::readable`.
const MIN_CONTRAST: f32 = 4.5;
const COMPACT_WIDTH: f32 = 900.0;

/// Shorter than this, the rows of tab keys give their room to the text (a
/// phone on its side); the status bar still shows the keys.
const SHORT_HEIGHT: f32 = 520.0;

/// What the rows of keys drew in the last pass, for tests: each keycap, and
/// where each clickable one is.
#[cfg(test)]
#[derive(Default)]
struct Drawn {
    pass: u64,
    keys: Vec<String>,
    clickable: Vec<(Rect, Command)>,
}

#[cfg(test)]
thread_local! {
    static DRAWN: std::cell::RefCell<Drawn> = std::cell::RefCell::new(Drawn::default());
}

/// Note keycaps drawn now (and, if it's clickable, where and for what).
#[cfg(test)]
fn drawn(ui: &egui::Ui, keys: impl IntoIterator<Item = String>, click: Option<(Rect, Command)>) {
    let pass = ui.ctx().cumulative_pass_nr();
    DRAWN.with(|d| {
        let mut d = d.borrow_mut();
        if d.pass != pass {
            *d = Drawn { pass, ..Drawn::default() };
        }
        d.keys.extend(keys);
        d.clickable.extend(click);
    });
}

/// Tick `item` if it isn't, untick it if it is (keeping the order).
fn toggle(list: &mut Vec<PathBuf>, item: &Path) {
    match list.iter().position(|d| d == item) {
        Some(i) => {
            list.remove(i);
        }
        None => list.push(item.to_path_buf()),
    }
}

/// A group's icon in the status bar, before its keys (whose they are: the
/// tree's, the terminal's), so their labels needn't say.
fn mark(glyph: &'static str) -> Option<StatusHint> {
    Some((String::new(), glyph, None))
}

/// A group's icon in a row of keys (`key_hints`), before its keys.
fn hint_mark(glyph: &'static str) -> Option<Hint> {
    Some((Vec::new(), glyph))
}

/// Whether a hint is a group's icon (`hint_mark`) rather than a key.
fn is_mark(caps: &[String], what: &str) -> bool {
    caps.is_empty() && what.chars().count() == 1
}

/// The hints that apply, without an icon left with no keys after it.
fn tidy(list: Vec<Option<StatusHint>>) -> Vec<StatusHint> {
    let list: Vec<StatusHint> = list.into_iter().flatten().collect();
    let real = |h: Option<&StatusHint>| h.is_some_and(|h| !h.0.is_empty());
    list.iter()
        .enumerate()
        .filter(|(i, h)| !h.0.is_empty() || real(list.get(i + 1)))
        .map(|(_, h)| h.clone())
        .collect()
}

/// The keycaps drawn in rows of keys in the last pass, for tests.
#[cfg(test)]
pub(crate) fn drawn_keys() -> Vec<String> {
    DRAWN.with(|d| d.borrow().keys.clone())
}

/// Where the last pass drew the clickable key for `c`, for tests.
#[cfg(test)]
pub(crate) fn drawn_hint(c: Command) -> Option<Rect> {
    drawn_hints(c).first().copied()
}

/// Every place the last pass drew something that runs `c` on click.
#[cfg(test)]
pub(crate) fn drawn_hints(c: Command) -> Vec<Rect> {
    DRAWN.with(|d| d.borrow().clickable.iter().filter(|(_, k)| *k == c).map(|(r, _)| *r).collect())
}

/// Rows shown at once in a compact palette (pickers, Go to Line).
const PALETTE_ROWS: usize = 10;

/// A key hint: the keycaps, then what they do ("" for bare caps).
pub(crate) type Hint = (Vec<String>, &'static str);
/// A status bar key: its caps, what it does, and the command a click runs.
pub(crate) type StatusHint = (String, &'static str, Option<Command>);

/// Colours + scale: everything the shared widgets need. Holding a copy (not a
/// borrow of `App`) lets them draw while app state is mutably borrowed.
struct Paint {
    c: Colors,
    s: f32,
}

impl Paint {
    /// About Roxaruu: the icon, name, version and what it is; then rows
    /// that open where it lives and who made it, and its update (`update`:
    /// what that row says; `clicked`: 2 GitHub, 1 the portfolio, 3 the
    /// update, as `ask_ui` numbers them); then their keys.
    fn about(
        &self,
        ui: &mut egui::Ui,
        app_icon: Option<egui::TextureId>,
        update: (&str, &str),
        clicked: &std::cell::Cell<Option<usize>>,
    ) {
        let (c, s) = (&self.c, self.s);
        ui.vertical_centered(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0 * s;
            let mark = 64.0 * s;
            let (tile, _) = ui.allocate_exact_size(vec2(mark, mark), Sense::hover());
            match app_icon {
                // The art fills 824 of the image's 1024 pixels.
                Some(id) => {
                    ui.painter().image(
                        id,
                        Rect::from_center_size(tile.center(), tile.size() * (1024.0 / 824.0)),
                        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                        Color32::WHITE,
                    );
                }
                None => {
                    ui.painter().rect_filled(tile, 14.0 * s, c.accent);
                }
            }
            ui.add_space(10.0 * s);
            ui.label(egui::RichText::new("Roxaruu").font(self.font(22.0, Weight::SemiBold)).color(c.text));
            ui.label(
                egui::RichText::new(format!("Version {}", crate::VERSION))
                    .font(self.font(12.0, Weight::Regular))
                    .color(c.text_subtle),
            );
            ui.add_space(8.0 * s);
            ui.label(
                egui::RichText::new("A keyboard-first code editor with terminals built in.")
                    .font(self.font(13.0, Weight::Regular))
                    .color(c.text_muted),
            );
        });
        ui.add_space(16.0 * s);
        let shown = |url: &'static str| url.trim_start_matches("https://").trim_end_matches('/');
        let links = [
            (3, icon::DOWNLOAD, update.0, update.1),
            (2, icon::GITHUB, "Source code on GitHub", shown(crate::REPO)),
            (1, icon::GLOBE, "Made by p32929", shown(crate::PORTFOLIO)),
        ];
        for (i, glyph, title, detail) in links {
            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 50.0 * s), Sense::click());
            // Named, for screen readers (and tests).
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, title));
            let p = ui.painter();
            let hover = resp.hovered();
            p.rect(
                r,
                10.0 * s,
                if hover { c.hover } else { c.surface },
                Stroke::new(1.0, if hover { c.accent.gamma_multiply(0.6) } else { c.border }),
                StrokeKind::Inside,
            );
            p.text(pos2(r.left() + 18.0 * s, r.center().y), Align2::LEFT_CENTER, glyph, self.font(18.0, Weight::Regular), c.accent);
            p.text(pos2(r.left() + 48.0 * s, r.center().y - 8.0 * s), Align2::LEFT_CENTER, title, self.font(13.0, Weight::Medium), c.text);
            p.text(pos2(r.left() + 48.0 * s, r.center().y + 9.0 * s), Align2::LEFT_CENTER, detail, self.font(12.0, Weight::Regular), c.text_subtle);
            p.text(
                pos2(r.right() - 16.0 * s, r.center().y),
                Align2::RIGHT_CENTER,
                if i == 3 { icon::CHEVRON_RIGHT } else { icon::LINK },
                self.font(14.0, Weight::Regular),
                if hover { c.text } else { c.text_subtle },
            );
            if hover {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if resp.clicked() {
                clicked.set(Some(i));
            }
            ui.add_space(4.0 * s);
        }
        // Their keys, once: one row, centred.
        ui.add_space(10.0 * s);
        let hints: [Hint; 4] = [
            (vec!["U".into()], "update now"),
            (vec!["G".into()], "open on GitHub"),
            (vec!["P".into()], "open portfolio"),
            (vec!["esc".into()], "close"),
        ];
        let w = self.key_hints(ui, None, &hints, 11.0, Pos2::ZERO);
        let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0 * s), Sense::hover());
        self.key_hints(ui, Some(ui.painter()), &hints, 11.0, pos2(row.center().x - w / 2.0, row.center().y));
    }

    fn font(&self, size: f32, weight: Weight) -> FontId {
        fonts::ui(size * self.s, weight)
    }

    /// A label with the `matched` chars picked out in the accent.
    fn label(&self, label: &str, matched: &[usize], color: Color32) -> LayoutJob {
        self.label_in(label, matched, color, self.font(14.0, Weight::Medium))
    }

    /// `label`, in `font`.
    fn label_in(&self, label: &str, matched: &[usize], color: Color32, font: FontId) -> LayoutJob {
        let mut job = LayoutJob::default();
        for (i, ch) in label.chars().enumerate() {
            let fmt = egui::TextFormat::simple(
                font.clone(),
                if matched.contains(&i) {
                    self.c.accent
                } else {
                    color
                },
            );
            job.append(ch.encode_utf8(&mut [0; 4]), 0.0, fmt);
        }
        job
    }

    /// One list row, shared by the welcome card and the palette: highlight
    /// (eased by `t`), icon, label, quieter detail, keycaps on the right.
    #[allow(clippy::too_many_arguments)]
    fn row(
        &self,
        ui: &egui::Ui,
        p: &egui::Painter,
        row: Rect,
        t: f32,
        glyph: (&str, Option<Color32>),
        label: LayoutJob,
        detail: &str,
        caps: &[String],
        hints: &[Hint],
        indent: f32,
    ) {
        self.row_in(ui, p, row, row, t, glyph, label, detail, caps, hints, indent);
    }

    /// A row of a list you can tick several in: `row`, its text kept clear
    /// of the checkbox on its right (`checkbox`), shown when `boxed`.
    #[allow(clippy::too_many_arguments)]
    fn check_row(
        &self,
        ui: &egui::Ui,
        p: &egui::Painter,
        row: Rect,
        t: f32,
        glyph: (&str, Option<Color32>),
        label: LayoutJob,
        detail: &str,
        caps: &[String],
        boxed: bool,
    ) {
        let text = if boxed { row.with_max_x(row.right() - 30.0 * self.s) } else { row };
        self.row_in(ui, p, row, text, t, glyph, label, detail, caps, &[], 0.0);
    }

    /// The checkbox at the right of a `check_row`, ticked or not.
    fn checkbox_rect(&self, row: Rect) -> Rect {
        Rect::from_center_size(pos2(row.right() - 22.0 * self.s, row.center().y), vec2(16.0, 16.0) * self.s)
    }

    fn checkbox(&self, p: &egui::Painter, row: Rect, on: bool, hot: bool) {
        let (c, s) = (&self.c, self.s);
        let r = self.checkbox_rect(row);
        if on {
            p.rect_filled(r, 4.0 * s, c.accent);
            p.text(r.center(), Align2::CENTER_CENTER, icon::CHECK, self.font(12.0, Weight::Regular), c.accent_text);
        } else {
            let edge = if hot { c.text_muted } else { c.text_subtle };
            p.rect(r, 4.0 * s, c.background, Stroke::new(1.0 * s, edge), StrokeKind::Inside);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn row_in(
        &self,
        ui: &egui::Ui,
        p: &egui::Painter,
        row: Rect,
        text: Rect,
        t: f32,
        glyph: (&str, Option<Color32>),
        label: LayoutJob,
        detail: &str,
        caps: &[String],
        hints: &[Hint],
        indent: f32,
    ) {
        let (c, s) = (&self.c, self.s);
        p.rect_filled(row, 8.0 * s, c.hover.gamma_multiply(t));
        let row = text;
        let x = row.left() + 14.0 * s + indent;
        let (glyph, tint) = glyph;
        let tint = tint.unwrap_or_else(|| mix(c.text_subtle, c.accent, t));
        p.text(
            pos2(x, row.center().y),
            Align2::LEFT_CENTER,
            glyph,
            self.font(16.0, Weight::Regular),
            tint,
        );
        // A narrow list (a phone) runs a combo's caps into one, giving the
        // label room.
        let joined = [crate::keymap::joined(caps)];
        let caps = if row.width() < 360.0 * s && caps.len() > 1 {
            &joined[..]
        } else {
            caps
        };
        let caps_w = if hints.is_empty() {
            self.keycaps(ui, p, caps, pos2(row.right() - 12.0 * s, row.center().y))
        } else {
            let w = self.key_hints(ui, None, hints, 12.0, Pos2::ZERO);
            let at = pos2(row.right() - 12.0 * s - w, row.center().y);
            self.key_hints(ui, Some(p), hints, 12.0, at)
        };
        let lx = x + 30.0 * s;
        // A narrow list (a phone): the label ends in "…" before the keycaps.
        let mut label = label;
        label.wrap = egui::text::TextWrapping {
            max_width: (row.right() - 20.0 * s - caps_w - lx).max(24.0 * s),
            max_rows: 1,
            break_anywhere: true,
            overflow_character: Some('…'),
        };
        let label = ui.fonts_mut(|f| f.layout_job(label));
        let label_w = label.size().x;
        p.galley(
            pos2(lx, row.center().y - label.size().y / 2.0),
            label,
            c.text,
        );
        if !detail.is_empty() {
            // One line, ending in "…" if it would run into the keycaps.
            let dx = lx + label_w + 10.0 * s;
            let mut job = LayoutJob::simple_singleline(
                detail.to_string(),
                self.font(12.5, Weight::Regular),
                c.text_subtle,
            );
            job.wrap = egui::text::TextWrapping {
                max_width: (row.right() - 12.0 * s - caps_w - dx).max(0.0),
                max_rows: 1,
                break_anywhere: true,
                overflow_character: Some('…'),
            };
            let d = ui.fonts_mut(|f| f.layout_job(job));
            p.galley(
                pos2(dx, row.center().y - d.size().y / 2.0),
                d,
                c.text_subtle,
            );
        }
    }

    /// A small square icon button with a hover tint and tooltip.
    /// An icon button with its key in small type under the icon.
    fn icon_button(&self, ui: &mut egui::Ui, glyph: &str, tip: &str, on: bool) -> bool {
        self.icon_button_at(ui, glyph, tip, on).clicked()
    }

    /// An icon button, as `icon_button`, giving its response (where it is).
    fn icon_button_at(&self, ui: &mut egui::Ui, glyph: &str, tip: &str, on: bool) -> egui::Response {
        let size = 24.0 * self.s;
        let (r, resp) = ui.allocate_exact_size(vec2(size, size), Sense::click());
        if resp.hovered() || on {
            ui.painter().rect_filled(r, 5.0 * self.s, self.c.hover);
        }
        let color = if on {
            self.c.accent
        } else if resp.hovered() {
            self.c.text
        } else {
            self.c.text_muted
        };
        ui.painter().text(
            r.center(),
            Align2::CENTER_CENTER,
            glyph,
            self.font(14.0, Weight::Regular),
            color,
        );
        resp.on_hover_text(tip)
    }

    /// A count on an icon button's corner (changed files on Source
    /// Control's), in the accent; past 99, "99+".
    fn badge(&self, ui: &egui::Ui, button: Rect, n: usize) {
        if n == 0 {
            return;
        }
        let s = self.s;
        let text = if n > 99 { "99+".to_string() } else { n.to_string() };
        let g = ui.fonts_mut(|f| f.layout_no_wrap(text, self.font(9.0, Weight::SemiBold), self.c.accent_text));
        let h = 13.0 * s;
        let w = (g.size().x + 6.0 * s).max(h);
        // Inside its button's corner, clear of the next one.
        let r = Rect::from_min_size(pos2(button.right() - w + 1.0 * s, button.top() - 1.0 * s), vec2(w, h));
        ui.painter().rect_filled(r, h / 2.0, self.c.accent);
        ui.painter().galley(r.center() - g.size() / 2.0, g, self.c.accent_text);
    }

    /// Keycaps drawn right-to-left, ending at `right_center`. Returns their width.
    fn keycaps(
        &self,
        ui: &egui::Ui,
        p: &egui::Painter,
        caps: &[String],
        right_center: Pos2,
    ) -> f32 {
        let (c, s) = (&self.c, self.s);
        let h = 22.0 * s;
        let mut x = right_center.x;
        for cap in caps.iter().rev() {
            let g = ui.fonts_mut(|f| {
                f.layout_no_wrap(cap.clone(), fonts::keycap(11.5 * s), c.text_muted)
            });
            let w = (g.size().x + 12.0 * s).max(h);
            let r = Rect::from_min_size(pos2(x - w, right_center.y - h / 2.0), vec2(w, h));
            p.rect(
                r,
                6.0 * s,
                c.background,
                Stroke::new(1.0, c.border),
                StrokeKind::Inside,
            );
            p.galley(r.center() - g.size() / 2.0, g, c.text_muted);
            x -= w + 4.0 * s;
        }
        right_center.x - x
    }

    /// A QR code for `text`, black on white with a quiet margin, centred.
    fn qr_code(&self, ui: &mut egui::Ui, text: &str) {
        let Ok(code) = qrcode::QrCode::new(text.as_bytes()) else {
            return;
        };
        let n = code.width();
        let side = 168.0 * self.s;
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), side), Sense::hover());
        let quiet = 2.0;
        let cell = side / (n as f32 + 2.0 * quiet);
        let square = Rect::from_center_size(rect.center(), vec2(side, side));
        let p = ui.painter();
        p.rect_filled(square, 6.0 * self.s, Color32::WHITE);
        for (i, color) in code.to_colors().into_iter().enumerate() {
            if color == qrcode::Color::Dark {
                let (x, y) = ((i % n) as f32 + quiet, (i / n) as f32 + quiet);
                let r = Rect::from_min_size(
                    square.min + vec2(x * cell, y * cell),
                    vec2(cell.ceil(), cell.ceil()),
                );
                p.rect_filled(r, 0.0, Color32::BLACK);
            }
        }
    }

    /// As many of `hints` as fit in `room`, left to right, keeping their
    /// order: put the most useful first, so a narrow window drops the rest.
    fn hints_in(&self, ui: &egui::Ui, p: &egui::Painter, room: Rect, hints: &[Hint], size: f32) {
        let width = |n: usize| self.key_hints(ui, None, hints.get(..n).unwrap_or(hints), size, Pos2::ZERO);
        let n = (0..=hints.len()).rev().find(|&n| width(n) <= room.width()).unwrap_or(0);
        if let Some(shown) = hints.get(..n).filter(|h| !h.is_empty()) {
            self.key_hints(ui, Some(p), shown, size, room.left_center());
        }
    }

    /// The row under a tab strip: the keys for those tabs. Always there (so
    /// nothing jumps as focus moves), faded while the keyboard is elsewhere.
    fn tab_hint_row(&self, ui: &mut egui::Ui, glyph: &'static str, hints: &[Hint], here: bool, go: Option<Hint>) {
        let (c, s) = (&self.c, self.s);
        if ui.ctx().content_rect().height() < SHORT_HEIGHT * s {
            return;
        }
        let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0 * s), Sense::hover());
        let mut p = ui.painter().clone();
        p.rect_filled(row, 0.0, c.background);
        p.hline(row.x_range(), row.bottom() - 0.5, Stroke::new(1.0, c.border.gamma_multiply(0.6)));
        let mut room = Rect::from_min_max(
            pos2(row.left() + 12.0 * s, row.top()),
            pos2(row.right() - 12.0 * s, row.bottom()),
        );
        // How to get the keyboard here (in the group of where it goes:
        // `glyph`), at full strength: the rest apply once it is.
        if let Some(go) = go {
            let go: Vec<Hint> = [hint_mark(glyph), Some(go)].into_iter().flatten().collect();
            let w = self.key_hints(ui, Some(&p), &go, 11.0, room.left_center());
            room.min.x += w + 8.0 * s;
        }
        if !here {
            p.multiply_opacity(0.45);
        }
        self.hints_in(ui, &p, room, hints, 11.0);
    }

    /// Key hints left to right from `left_center`: each one's caps, then
    /// what they do, in `size` text. Without a painter it only measures.
    /// Returns the width.
    fn key_hints(
        &self,
        ui: &egui::Ui,
        p: Option<&egui::Painter>,
        hints: &[Hint],
        size: f32,
        left_center: Pos2,
    ) -> f32 {
        let (c, s) = (&self.c, self.s);
        let h = (size + 9.0) * s;
        let mut x = left_center.x;
        #[cfg(test)]
        if p.is_some() {
            drawn(ui, hints.iter().flat_map(|(caps, _)| caps.iter().cloned()), None);
        }
        // A group (`hint_mark`: its icon, then its keys) sits in a faint box,
        // like the status bar's (`hints_strip`); the box goes in under them
        // once its width is known.
        let pad = 6.0 * s;
        let mut group: Option<(Option<egui::layers::ShapeIdx>, f32)> = None;
        let close = |group: &mut Option<(Option<egui::layers::ShapeIdx>, f32)>, end: f32| {
            if let (Some(p), Some((Some(idx), start))) = (p, group.take()) {
                let r = Rect::from_min_max(pos2(start, left_center.y - h / 2.0 - 3.0 * s), pos2(end + pad, left_center.y + h / 2.0 + 3.0 * s));
                p.set(idx, egui::epaint::RectShape::new(r, 6.0 * s, c.hover, Stroke::new(1.0, c.border), StrokeKind::Inside));
            }
        };
        let mut first = true;
        let mut after_mark = false;
        for (n, (caps, what)) in hints.iter().enumerate() {
            if is_mark(caps, what) {
                // Only with a key after it.
                let next = hints.get(n + 1).filter(|(c2, w2)| !is_mark(c2, w2));
                if next.is_none() {
                    continue;
                }
                close(&mut group, x);
                if group.is_none() && !first {
                    x += 2.0 * pad + 8.0 * s;
                } else if !first {
                    x += 14.0 * s;
                }
                let start = x;
                let g = ui.fonts_mut(|f| f.layout_no_wrap(what.to_string(), self.font(size + 1.0, Weight::Regular), c.text_subtle));
                x += pad;
                if let Some(p) = p {
                    p.galley(pos2(x, left_center.y - g.size().y / 2.0), g.clone(), c.text_subtle);
                }
                x += g.size().x + 7.0 * s;
                group = Some((p.map(|p| p.add(egui::Shape::Noop)), start));
                first = false;
                after_mark = true;
                continue;
            }
            if !first && !after_mark {
                x += 14.0 * s;
            }
            first = false;
            after_mark = false;
            for cap in caps {
                let g = ui.fonts_mut(|f| {
                    f.layout_no_wrap(cap.clone(), fonts::keycap((size - 0.5) * s), c.text_muted)
                });
                let w = (g.size().x + 10.0 * s).max(h);
                let r = Rect::from_min_size(pos2(x, left_center.y - h / 2.0), vec2(w, h));
                if let Some(p) = p {
                    p.rect(
                        r,
                        5.0 * s,
                        c.background,
                        Stroke::new(1.0, c.border),
                        StrokeKind::Inside,
                    );
                    p.galley(r.center() - g.size() / 2.0, g, c.text_muted);
                }
                x += w + 3.0 * s;
            }
            if !what.is_empty() {
                let g = ui.fonts_mut(|f| {
                    f.layout_no_wrap(
                        what.to_string(),
                        self.font(size, Weight::Regular),
                        c.text_muted,
                    )
                });
                x += 3.0 * s;
                if let Some(p) = p {
                    p.galley(
                        pos2(x, left_center.y - g.size().y / 2.0),
                        g.clone(),
                        c.text_muted,
                    );
                }
                x += g.size().x;
            } else {
                x -= 3.0 * s;
            }
        }
        if group.is_some() {
            close(&mut group, x);
            x += pad;
        }
        x - left_center.x
    }
}

impl App {
    fn paint(&self) -> Paint {
        Paint {
            c: self.config.theme.colors.clone(),
            s: self.config.settings.ui_font_size / 14.0,
        }
    }

    /// The whole window, one frame.
    pub fn frame(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        // The app owns keyboard focus. A clicked button keeping egui focus
        // would "click" again on every ↵ or space typed into the terminal.
        if !ctx.text_edit_focused() {
            ctx.memory_mut(|m| m.focused().map(|id| m.surrender_focus(id)));
        }
        // This view's layout, from its own size (a browser's copy has its own).
        let screen = ctx.content_rect();
        let s = self.paint().s;
        self.view_mut().compact = screen.width() < COMPACT_WIDTH * s;
        self.view_mut().short = screen.height() < SHORT_HEIGHT * s;
        self.tick(&ctx);
        self.handle_keys(&ctx);
        self.end_peek();
        self.end_maximize();
        self.terminal_rects.clear();
        // The drawer is the tree with the keyboard: it goes when the keyboard does.
        if self.focus != Focus::Sidebar {
            self.view_mut().drawer = false;
        }
        let compact = self.view().compact;
        let short = screen.height() < SHORT_HEIGHT * s;

        let bare = egui::Frame::NONE;
        let bg = self.config.theme.colors.background;
        let title = egui::Panel::top("titlebar")
            .frame(bare)
            .show_separator_line(false)
            .show(ui, |ui| self.titlebar(ui));
        let ((toggle, crumb), title_bottom) = (title.inner, title.response.rect.bottom());
        if toggle {
            self.toggle_sidebar(&ctx);
        }
        if let Some(path) = crumb {
            self.reveal_in_tree(&path, &ctx);
        }
        let terminals_up = self.terminal_open && !self.terminals.is_empty();
        let maximized = terminals_up && self.terminal_max;
        // The tree beside (not a drawer; a maximized terminal takes only the
        // editor's room): the status bar gives its keys the same width.
        let beside = self.sidebar_shown() && !compact;
        let tree_w = if beside { self.view().tree_w } else { 0.0 };
        let status = egui::Panel::bottom("status")
            .frame(bare)
            .show_separator_line(false)
            .show(ui, |ui| self.status_bar(ui, tree_w));
        let (hint, status_top) = (status.inner, status.response.rect.top());
        // The tree runs the full height; tabs and terminals sit beside it.
        // (A compact view slides it over them instead, below.)
        if beside {
            let tree = egui::Panel::left("sidebar")
                .frame(bare.fill(self.config.theme.colors.surface))
                .resizable(true)
                .show_separator_line(false)
                .default_size(260.0 * s)
                .size_range(170.0 * s..=(ui.available_width() * 0.5).max(170.0 * s))
                .show(ui, |ui| self.sidebar_ui(ui));
            self.view_mut().tree_w = tree.response.rect.width();
        }
        if !self.tabs.is_empty() && !maximized {
            egui::Panel::top("tabs")
                .frame(bare)
                .show_separator_line(false)
                .show(ui, |ui| self.tab_strip(ui));
        }
        if terminals_up && !maximized {
            egui::Panel::bottom(("terminal", self.terminal_layout))
                .frame(bare.fill(bg))
                .resizable(true)
                .show_separator_line(false)
                .default_size(ui.available_height() * 0.4)
                .size_range(120.0..=if short {
                    ui.available_height() * 0.6
                } else {
                    ui.available_height() - 80.0
                })
                .show(ui, |ui| self.terminal_panel(ui));
        }
        let chosen = egui::CentralPanel::default()
            .frame(bare.fill(bg))
            .show(ui, |ui| {
                if maximized {
                    self.terminal_panel(ui);
                    None
                } else if self.active.is_some() {
                    let area = self.editors(ui);
                    if self.find.is_some() {
                        self.find_bar(ui.ctx(), area);
                    }
                    None
                } else {
                    self.welcome(ui)
                }
            })
            .inner;
        if let Some(command) = chosen.or(hint) {
            self.run(command, &ctx);
        }
        if compact && !maximized {
            self.drawer_ui(&ctx, title_bottom..=status_top);
        }
        // A dialog opened from the palette shows on its own, then the palette returns.
        if self.palette.is_some() && !self.modal_open() {
            self.palette_ui(&ctx);
        }
        if self.prompt.is_some() {
            self.prompt_ui(&ctx);
        } else if self.conflict.is_some() {
            self.conflict_ui(&ctx);
        } else if self.ask.is_some() {
            self.ask_ui(&ctx);
        } else if self.help {
            self.help_ui(&ctx);
        }
        // No dialog: the next one to come up notes its own frame (see `modal`).
        if !self.modal_open() {
            self.modal_since.set(None);
        }
        self.toasts_ui(&ctx);
        self.drop_overlay(&ctx);
        self.handle_drops(&ctx);
        // Last, so the edges win over whatever is under them.
        self.window_edges(ui);

        // Idle costs next to nothing: egui repaints on input, plus one wake-up
        // a second for config reloads and the RAM/FPS readout.
        ctx.request_repaint_after(std::time::Duration::from_secs(1));
    }

    /// A compact view's file tree: slid in over the editor from the left,
    /// the rest dimmed; a tap there (or esc, or opening a file) puts it away.
    fn drawer_ui(&mut self, ctx: &egui::Context, ys: std::ops::RangeInclusive<f32>) {
        let out = self.sidebar_shown() && !self.modal_open() && self.palette.is_none();
        let t = ctx.animate_bool_with_time(
            egui::Id::unique("drawer-out").with(self.remote_pass),
            out,
            0.14,
        );
        if t == 0.0 {
            return;
        }
        let pt = self.paint();
        let (c, s) = (&pt.c, pt.s);
        let screen = ctx.content_rect();
        let region = Rect::from_x_y_ranges(screen.x_range(), ys);
        let w = (300.0 * s).min(region.width() * 0.85);
        let x = region.left() - w * (1.0 - t);
        let drawer = Rect::from_min_size(pos2(x, region.top()), vec2(w, region.height()));
        let dim = Color32::from_black_alpha(if self.config.theme.dark { 110 } else { 50 });
        let mut close = false;
        egui::Area::new(egui::Id::unique("drawer"))
            .order(egui::Order::Middle)
            .fixed_pos(region.min)
            .show(ctx, |ui| {
                ui.set_min_size(region.size());
                let backdrop = ui.interact(region, egui::Id::unique("drawer-backdrop"), Sense::click());
                ui.painter().rect_filled(region, 0.0, dim.gamma_multiply(t));
                close = backdrop.clicked();
                ui.painter().rect_filled(
                    drawer.translate(vec2(4.0 * s, 0.0)),
                    0.0,
                    Color32::from_black_alpha((60.0 * t) as u8),
                );
                ui.painter().rect_filled(drawer, 0.0, c.surface);
                if out {
                    ui.scope_builder(egui::UiBuilder::new().max_rect(drawer), |ui| {
                        ui.set_clip_rect(drawer);
                        self.sidebar_ui(ui);
                    });
                }
            });
        if close && self.sidebar_shown() {
            self.toggle_sidebar(ctx);
        }
    }

    /// While files are dragged in from Finder: outline where they'll land
    /// and say what happens there.
    fn drop_overlay(&self, ctx: &egui::Context) {
        let n = ctx.input(|i| i.raw.hovered_files.len());
        if n == 0 {
            return;
        }
        let pt = self.paint();
        let (c, s) = (&pt.c, pt.s);
        let target = self.drop_terminal(ctx);
        let (area, label) =
            match target.and_then(|t| self.terminal_rects.iter().find(|(i, _)| *i == t)) {
                Some((_, r)) => (
                    *r,
                    if n == 1 {
                        "Drop to type its path here".to_string()
                    } else {
                        format!("Drop to type {n} paths here")
                    },
                ),
                None => (
                    ctx.content_rect(),
                    if n == 1 {
                        "Drop to open".to_string()
                    } else {
                        format!("Drop to open {n} files")
                    },
                ),
            };
        let p = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::unique("drop-overlay"),
        ));
        let area = area.shrink(6.0 * s);
        p.rect(
            area,
            10.0 * s,
            c.accent.gamma_multiply(0.08),
            Stroke::new(2.0, c.accent.gamma_multiply(0.8)),
            StrokeKind::Inside,
        );
        let g = p.layout_no_wrap(label, pt.font(14.0, Weight::Medium), c.accent_text);
        let pill = Rect::from_center_size(area.center(), g.size() + vec2(28.0 * s, 16.0 * s));
        p.rect_filled(pill, pill.height() / 2.0, c.accent);
        p.galley(pill.center() - g.size() / 2.0, g, c.accent_text);
        // No mouse-move events arrive during a drag, so poll to follow the pointer.
        ctx.request_repaint_after(std::time::Duration::from_millis(50));
    }

    /// Open files as tabs: click to switch, × (or middle-click) to close. A
    /// dot marks unsaved changes; the active tab joins the editor below it.
    fn tab_strip(&mut self, ui: &mut egui::Ui) {
        ui.spacing_mut().item_spacing.y = 0.0; // the hint row sits flush below
        let pt = self.paint();
        let (c, s) = (&pt.c, pt.s);
        // A compact view is likely a phone: tabs a finger can hit (≥ 40 px).
        let touch = self.view().compact;
        let height = if touch { 44.0 } else { 36.0 } * s;
        let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
        let p = ui.painter().clone();
        p.rect_filled(bar, 0.0, c.surface);
        p.hline(
            bar.x_range(),
            bar.bottom() - 0.5,
            Stroke::new(1.0, c.border),
        );

        let names: Vec<String> = self.tabs.iter().map(|t| t.name()).collect();
        // Same-named files get the folders that tell them apart alongside.
        let details = self.tab_details();
        let font = pt.font(13.0, Weight::Medium);
        let galleys: Vec<_> = self
            .tabs
            .iter()
            .zip(&names)
            .enumerate()
            .map(|(i, (tab, name))| {
                let detail = details.get(i).cloned().unwrap_or_default();
                let active = self.active == Some(i);
                let mut job = LayoutJob::default();
                let mut fmt = egui::TextFormat::simple(font.clone(), if active { c.text } else { c.text_muted });
                if tab.gone {
                    // Deleted on disk: struck through until saved back or closed.
                    fmt.color = c.error.gamma_multiply(0.85);
                    fmt.strikethrough = Stroke::new(1.5 * s, c.error.gamma_multiply(0.85));
                }
                job.append(&short_name(name, TAB_NAME_MAX), 0.0, fmt);
                if !detail.is_empty() {
                    job.append(
                        &format!("  {detail}"),
                        0.0,
                        egui::TextFormat::simple(pt.font(12.0, Weight::Regular), c.text_subtle),
                    );
                }
                ui.fonts_mut(|f| f.layout_job(job))
            })
            .collect();
        let widths: Vec<f32> = galleys.iter().map(|g| 14.0 * s + 20.0 * s + g.size().x + 34.0 * s).collect();
        // More than fit: the strip scrolls (and tabs drag to a new place).
        let room = Rect::from_x_y_ranges(bar.left() + 8.0 * s..=bar.right(), bar.top()..=bar.bottom() - 1.0);
        let mut strip = self.view().tabs;
        let lay = strip.layout(ui, room, &widths, 0.0, Strip::end_width(s), self.active);
        let p = p.with_clip_rect(room);
        let (mut select, mut close, mut menu_pick, mut grab) = (None, None, None, None);
        let key = |c: Command| self.shortcut(c);
        let dragged = strip.drag.map(|d| d.from);
        // The dragged tab drawn last, over the others.
        let order = (0..self.tabs.len()).filter(|i| Some(*i) != dragged).chain(dragged);
        for i in order {
            let (Some(tab), Some(g), Some(&rect), Some(name)) =
                (self.tabs.get(i), galleys.get(i).cloned(), lay.rects.get(i), names.get(i))
            else {
                continue;
            };
            if !rect.intersects(room) {
                continue;
            }
            let active = self.active == Some(i);
            let (glyph, tint) = icon::for_file(name);
            let resp = ui.interact(rect.intersect(room), ui.scope_id().with(("tab", i)), Sense::click_and_drag());
            if resp.drag_started()
                && let Some(at) = resp.interact_pointer_pos()
            {
                grab = Some((i, at.x - rect.left()));
            }
            let close_rect = if touch {
                Rect::from_x_y_ranges(rect.right() - 34.0 * s..=rect.right(), rect.y_range())
            } else {
                Rect::from_center_size(pos2(rect.right() - 16.0 * s, rect.center().y), vec2(18.0 * s, 18.0 * s))
            };
            let over_close = resp.hovered()
                && ui.input(|inp| {
                    inp.pointer
                        .hover_pos()
                        .is_some_and(|ptr| close_rect.contains(ptr))
                });
            if resp.clicked() {
                if over_close {
                    close = Some(i)
                } else {
                    select = Some(i)
                }
            }
            if resp.middle_clicked() {
                close = Some(i);
            }
            if resp.secondary_clicked() {
                select = Some(i);
            }
            let jump = if i < 8 {
                key(Command::GoToTab(i as u8 + 1))
            } else {
                None
            };
            let tip = if over_close {
                format!(
                    "Close{}",
                    key(Command::CloseTab)
                        .map(|k| format!("  {k}"))
                        .unwrap_or_default()
                )
            } else {
                let path = if tab.path().is_some() {
                    self.tab_rel(tab)
                } else {
                    name.clone()
                };
                let gone = if tab.gone {
                    format!(
                        "\ndeleted on disk — {} saves it back",
                        key(Command::Save).unwrap_or_default()
                    )
                } else if tab.buf.modified && active {
                    format!("\nunsaved — {} saves it", key(Command::Save).unwrap_or_default())
                } else if tab.buf.modified {
                    "\nunsaved".into()
                } else {
                    String::new()
                };
                match jump {
                    Some(k) => format!("{path}{gone}\n{k} switch to this tab · drag to move it · right-click for more actions"),
                    None => format!("{path}{gone}\ndrag to move it · right-click for more actions"),
                }
            };
            let resp = if dragged.is_some() { resp } else { resp.on_hover_text(tip) };
            resp.context_menu(|ui| {
                menu_pick = menu_pick.or(command_menu(ui, &self.tab_menu(i), &key));
            });
            if dragged == Some(i) {
                // Lifted: it follows the pointer, over the gap it would fill.
                p.rect_filled(rect.expand(1.0), 4.0 * s, c.hover);
                p.rect_stroke(rect, 4.0 * s, Stroke::new(1.0, c.accent.gamma_multiply(0.6)), StrokeKind::Inside);
            } else if active {
                p.rect_filled(rect, 0.0, c.background);
                p.hline(rect.x_range(), rect.top() + 1.0, Stroke::new(2.0, c.accent));
            } else if resp.hovered() {
                p.rect_filled(rect, 0.0, c.hover);
            }
            p.vline(
                rect.right(),
                rect.y_range().shrink(9.0 * s),
                Stroke::new(1.0, c.border),
            );
            let tint = tint.unwrap_or(c.text_subtle);
            p.text(
                pos2(rect.left() + 21.0 * s, rect.center().y),
                Align2::CENTER_CENTER,
                glyph,
                pt.font(14.0, Weight::Regular),
                if active {
                    tint
                } else {
                    tint.gamma_multiply(0.75)
                },
            );
            p.galley(
                pos2(rect.left() + 34.0 * s, rect.center().y - g.size().y / 2.0),
                g,
                c.text,
            );
            // Unsaved and in front: the key that saves it, where the dot
            // would be (× on hover still closes).
            let save_key = (tab.buf.modified && active && !resp.hovered() && dragged != Some(i))
                .then(|| key(Command::Save))
                .flatten();
            if let Some(k) = &save_key {
                p.text(close_rect.center(), Align2::CENTER_CENTER, k, fonts::keycap(10.0 * s), c.accent);
            }
            // Unsaved: a dot, which turns into × on hover (like VS Code).
            let marker = if save_key.is_some() {
                None
            } else if tab.buf.modified && !resp.hovered() {
                Some(icon::DOT)
            } else if resp.hovered() || active {
                Some(icon::CLOSE)
            } else if tab.pinned {
                Some(icon::PIN)
            } else {
                None
            };
            if let Some(m) = marker {
                if over_close {
                    p.rect_filled(close_rect, 4.0 * s, c.hover);
                }
                let size = match m {
                    icon::DOT => 9.0,
                    icon::PIN => 12.0,
                    _ => 13.0,
                };
                let color = if m == icon::DOT {
                    c.text_muted
                } else if over_close {
                    c.text
                } else {
                    c.text_subtle
                };
                p.text(
                    close_rect.center(),
                    Align2::CENTER_CENTER,
                    m,
                    pt.font(size, Weight::Regular),
                    color,
                );
            }
        }
        if lay.hidden_left + lay.hidden_right > 0 {
            let keys = [Command::PrevTab, Command::NextTab].map(|c| key(c).unwrap_or_default());
            strip.ends(ui, &pt, room, &lay, keys);
        }
        if let Some((i, at)) = grab {
            strip.start_drag(i, at);
            select = Some(i); // a tab picked up is the one you're on
        }
        self.view_mut().tabs = strip;
        if let Some((from, to)) = lay.moved {
            self.reorder(false, from, to);
        }
        // The tab keys, on their own row below.
        let here = matches!(self.focus, Focus::Editor | Focus::Find) && self.palette.is_none();
        pt.tab_hint_row(ui, icon::FILE, &self.editor_hints(), here, self.go_hint(Focus::Editor));
        if let Some(i) = select {
            self.select_tab(i);
        }
        if let Some(c) = menu_pick {
            self.focus = Focus::Editor; // the file actions take the active tab
            let ctx = ui.ctx().clone();
            self.run(c, &ctx);
        }
        if let Some(i) = close
            && let Some(path) = self.tabs.get(i).and_then(|t| t.path().cloned())
        {
            let ctx = ui.ctx().clone();
            self.begin_close(vec![path], crate::app::After::Nothing, &ctx);
        }
    }

    /// "Save changes?" for a tab being closed with unsaved work.
    fn prompt_ui(&mut self, ctx: &egui::Context) {
        let Some(prompt) = &self.prompt else { return };
        let Some(path) = prompt.queue.first() else {
            return;
        };
        let left = prompt
            .queue
            .iter()
            .filter(|q| {
                self.tabs
                    .iter()
                    .any(|t| t.path() == Some(*q) && t.buf.modified)
            })
            .count();
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let picked = self.modal(
            ctx,
            icon::WARNING,
            &format!("Save changes to {name}?"),
            "Your changes will be lost if you don't save them.",
            &[
                Btn {
                    label: "Don't Save",
                    hint: "D",
                    keys: &[Key::D, Key::N],
                    primary: false,
                },
                Btn {
                    label: "Cancel",
                    hint: "esc",
                    keys: &[Key::Escape],
                    primary: false,
                },
                Btn {
                    label: "Save",
                    hint: "↵",
                    keys: &[Key::Enter, Key::S],
                    primary: true,
                },
            ],
            None,
            // Several unsaved: settle them all at once.
            (left > 1).then_some((
                &format!("All {left} files:") as &str,
                &[
                    Btn {
                        label: "Discard All",
                        hint: "X",
                        keys: &[Key::X],
                        primary: false,
                    },
                    Btn {
                        label: "Save All",
                        hint: "A",
                        keys: &[Key::A],
                        primary: false,
                    },
                ][..],
            )),
            None,
        );
        let answer = picked.and_then(|i| {
            [
                Answer::Discard,
                Answer::Cancel,
                Answer::Save,
                Answer::DiscardAll,
                Answer::SaveAll,
            ]
            .get(i)
            .copied()
        });
        if let Some(a) = answer {
            self.answer_prompt(a, ctx);
        }
    }

    /// This tab's file changed on disk (and it has unsaved edits): reload
    /// it, or keep ours. Or it was deleted: close the tab, or keep it.
    fn conflict_ui(&mut self, ctx: &egui::Context) {
        let Some(path) = &self.conflict else { return };
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let deleted = self.tabs.iter().any(|t| {
            t.path() == Some(path) && t.disk_news == Some(crate::buffer::DiskStatus::Deleted)
        });
        let save = self
            .config
            .keymap
            .combo_for(Command::Save)
            .map(|k| k.label())
            .unwrap_or_default();
        let picked = if deleted {
            self.modal(
                ctx,
                icon::TRASH,
                &format!("{name} was deleted"),
                &format!("Something outside Roxaruu deleted it. Keep the tab to go on reading or editing it ({save} saves it back), or close it."),
                &[
                    Btn { label: "Close Tab", hint: "C", keys: &[Key::C, Key::W], primary: false },
                    Btn { label: "Keep Open", hint: "↵", keys: &[Key::Enter, Key::K, Key::Escape], primary: true },
                ],
                None,
                None,
                None,
            )
        } else {
            self.modal(
                ctx,
                icon::WARNING,
                &format!("{name} changed on disk"),
                "You have unsaved changes here. Reload the version on disk (your changes are discarded), or keep yours?",
                &[
                    Btn { label: "Reload from Disk", hint: "R", keys: &[Key::R], primary: false },
                    Btn { label: "Keep Mine", hint: "↵", keys: &[Key::Enter, Key::K, Key::Escape], primary: true },
                ],
                None,
                None,
                None,
            )
        };
        if let Some(i) = picked {
            self.answer_conflict(i == 0);
        }
    }

    /// New file / folder, rename, move to Trash, open a link.
    fn ask_ui(&mut self, ctx: &egui::Context) {
        use crate::app::Ask;
        let Some(mut ask) = self.ask.take() else {
            return;
        };
        let app_icon = matches!(ask, Ask::About).then(|| self.app_icon_texture(ctx)).flatten();
        let rel = |dir: &std::path::Path| match &self.project {
            Some(p) => match dir.strip_prefix(&p.root) {
                Ok(r) if r.as_os_str().is_empty() => format!("{}/", p.name),
                Ok(r) => format!("{}/{}/", p.name, r.display()),
                Err(_) => tilde(&dir.to_string_lossy()),
            },
            None => tilde(&dir.to_string_lossy()),
        };
        let name_of = |p: &std::path::Path| {
            p.file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default()
        };
        const CANCEL: Btn = Btn {
            label: "Cancel",
            hint: "esc",
            keys: &[Key::Escape],
            primary: false,
        };
        let ok = |label| Btn {
            label,
            hint: "↵",
            keys: &[Key::Enter],
            primary: true,
        };
        let file = matches!(ask, Ask::NewFile { .. });
        let picked = match &mut ask {
            Ask::NewFile { dir, name } | Ask::NewFolder { dir, name } => {
                let (glyph, title) = if file {
                    (icon::NEW_FILE, "New File")
                } else {
                    (icon::NEW_FOLDER, "New Folder")
                };
                let body = format!("In {} — use / to make folders on the way", rel(dir));
                self.modal(
                    ctx,
                    glyph,
                    title,
                    &body,
                    &[CANCEL, ok("Create")],
                    Some((name, 0, false)),
                    None,
                    None,
                )
            }
            Ask::Rename { path, name } => {
                let title = format!("Rename {}", name_of(path));
                let body = format!("In {}", rel(path.parent().unwrap_or(path)));
                // Select the name without its extension, like Finder.
                let stem = match name.rfind('.') {
                    Some(dot) if dot > 0 => name[..dot].chars().count(),
                    _ => name.chars().count(),
                };
                self.modal(
                    ctx,
                    icon::EDIT,
                    &title,
                    &body,
                    &[CANCEL, ok("Rename")],
                    Some((name, stem, false)),
                    None,
                    None,
                )
            }
            Ask::Delete { path } => {
                let what = if path.is_dir() {
                    "This folder and everything in it go"
                } else {
                    "It goes"
                };
                let title = format!("Move {} to the Trash?", name_of(path));
                let body = format!("{what} to the Trash, so you can put it back from there.");
                self.modal(
                    ctx,
                    icon::TRASH,
                    &title,
                    &body,
                    &[CANCEL, ok("Move to Trash")],
                    None,
                    None,
                    None,
                )
            }
            Ask::RemotePassword { password } => {
                let body = "Browsers on your Wi-Fi sign in with it to open these windows. Any \
                            length works. It's kept only until remote access is turned off or \
                            this window closes, never saved.";
                self.modal(
                    ctx,
                    icon::EDIT,
                    "Turn on remote access",
                    body,
                    &[CANCEL, ok("Turn On")],
                    Some((password, 0, true)),
                    None,
                    None,
                )
            }
            Ask::RemoteHere { .. } => self.modal(
                ctx,
                icon::EYE,
                "Use it only from the browser?",
                "Browser only: Roxaruu's windows here minimize while remote access is on, so this \
                 computer draws nothing (the browser's device does). They come back when it's \
                 turned off. Or keep them open here too.",
                &[
                    CANCEL,
                    Btn { label: "Keep Windows Here", hint: "K", keys: &[Key::K], primary: false },
                    Btn { label: "Browser Only", hint: "↵", keys: &[Key::Enter, Key::B], primary: true },
                ],
                None,
                None,
                None,
            ),
            Ask::RemoteAddress => {
                let r = &self.remote;
                let (title, body) = match (&r.url, &r.problem) {
                    (_, Some(problem)) => ("Remote access".to_string(), problem.clone()),
                    (Some(url), None) => (
                        url.clone(),
                        format!(
                            "Open this on a phone or computer on the same Wi-Fi, or scan the code. \
                             The first visit warns that the certificate isn't trusted (it's this \
                             Mac's own): choose to continue, then enter your password.{}",
                            match r.clients {
                                0 => String::new(),
                                1 => "\n\nOne browser is looking at this window.".into(),
                                n => format!("\n\n{n} browsers are looking at this window."),
                            }
                        ),
                    ),
                    (None, None) if r.on => ("Remote access".into(), "Starting…".into()),
                    (None, None) => (
                        "Remote access is off".into(),
                        format!(
                            "Turn it on with {} (or in Settings), choosing a password, to open these \
                             windows from a browser.",
                            self.shortcut(Command::ToggleRemoteAccess).unwrap_or_default()
                        ),
                    ),
                };
                let pt = self.paint();
                let qr = r.url.clone().filter(|_| r.problem.is_none());
                let draw = move |ui: &mut egui::Ui| {
                    if let Some(url) = &qr {
                        pt.qr_code(ui, url);
                    }
                };
                let buttons: &[Btn] = if r.url.is_some() {
                    &[
                        Btn { label: "Copy Address", hint: "C", keys: &[Key::C], primary: false },
                        Btn { label: "Done", hint: "↵", keys: &[Key::Enter, Key::Escape], primary: true },
                    ]
                } else {
                    &[CANCEL]
                };
                let picked = self.modal(ctx, icon::EYE, &title, &body, buttons, None, None, Some(&draw));
                // Copy Address is "yes"; Done just closes.
                picked.map(|i| if r.url.is_some() && i == 1 { usize::MAX } else { i })
            }
            Ask::Quit => {
                let title = match &self.project {
                    Some(p) => format!("Close “{}”?", p.name),
                    None => "Close this window?".into(),
                };
                let losses = self.quit_losses();
                let body = if !losses.is_empty() {
                    losses.join("\n\n")
                } else if self.project.is_some() {
                    "Nothing is running here. Its tabs come back next time you open this folder.".into()
                } else {
                    "Nothing is running here.".into()
                };
                self.modal(ctx, icon::CLOSE, &title, &body, &[CANCEL, ok("Close Window")], None, None, None)
            }
            Ask::NeedShell => self.modal(
                ctx,
                icon::TERMINAL,
                "Install Git Bash to use terminals",
                "On Windows, Roxaruu's terminals run Git Bash (or WSL). Install Git for Windows, \
                 which brings Git Bash, then open a terminal again.",
                &[CANCEL, ok("Download Git")],
                None,
                None,
                None,
            ),
            Ask::About => {
                // Keys only (the links below are what's clicked): close,
                // the portfolio, GitHub, the update, numbered as the
                // answer reads them.
                const KEYS: &[Btn] = &[
                    Btn { label: "", hint: "", keys: &[Key::Escape], primary: false },
                    Btn { label: "", hint: "", keys: &[Key::P], primary: false },
                    Btn { label: "", hint: "", keys: &[Key::Enter, Key::G], primary: true },
                    Btn { label: "", hint: "", keys: &[Key::U], primary: false },
                ];
                use crate::app::Update;
                let update = match self.update_state() {
                    Update::Unknown => ("Check for updates".to_string(), "Updates install by themselves when you quit".to_string()),
                    Update::Checking => ("Checking for updates…".into(), "Asking GitHub for the latest release".into()),
                    Update::UpToDate => ("Up to date".into(), "Check again".into()),
                    Update::Downloading(v) => (format!("Downloading Roxaruu {v}…"), "It installs when you quit".into()),
                    Update::Ready(v) => (format!("Roxaruu {v} is ready"), "Installs when you quit · restart now".into()),
                    Update::Installed(v) => (format!("Roxaruu {v} is installed"), "Restart to use it".into()),
                    Update::ByHand(v) => (format!("Roxaruu {v} is out"), "Get it from the release page".into()),
                    Update::Failed(_) => ("Couldn't check for updates".into(), "Try again".into()),
                };
                let pt = self.paint();
                let clicked = std::cell::Cell::new(None);
                let draw = |ui: &mut egui::Ui| pt.about(ui, app_icon, (&update.0, &update.1), &clicked);
                self.modal(ctx, "", "", "", KEYS, None, None, Some(&draw)).or(clicked.get())
            }
            Ask::Notifications => self.modal(
                ctx,
                icon::BELL,
                "Get notified when an agent needs you?",
                "When Claude Code (or another agent) in one of your terminals finishes, or asks you \
                 something, while you're in another app, Roxaruu can show a notification. You can \
                 change this any time in Settings.",
                &[
                    Btn { label: "Not Now", hint: "esc", keys: &[Key::Escape], primary: false },
                    ok("Turn On"),
                ],
                None,
                None,
                None,
            ),
            Ask::Update { others } => {
                let (title, body, button) = self.update_dialog(*others);
                let ok_btn;
                let buttons: &[Btn] = match button {
                    Some(label) => {
                        ok_btn = [Btn { label: "Later", hint: "esc", keys: &[Key::Escape], primary: false }, ok(label)];
                        &ok_btn
                    }
                    None => &[Btn { label: "OK", hint: "↵", keys: &[Key::Enter, Key::Escape], primary: true }],
                };
                self.modal(ctx, icon::DOWNLOAD, &title, &body, buttons, None, None, None)
            }
            Ask::CloseTerminals { ids } => {
                let title = match ids.len() {
                    1 => "Close this terminal?".to_string(),
                    n => format!("Close {n} terminals?"),
                };
                let body = format!(
                    "{}\n\nDon't Ask Again closes terminals without asking from now on (Settings turns it back on).",
                    // It may have finished while this was up.
                    self.running_line(Some(ids)).unwrap_or_else(|| "Nothing runs in it any more.".into())
                );
                let buttons = [
                    CANCEL,
                    Btn { label: "Don't Ask Again", hint: "D", keys: &[Key::D], primary: false },
                    ok("Close"),
                ];
                self.modal(ctx, icon::TERMINAL, &title, &body, &buttons, None, None, None)
            }
            Ask::OpenTerminals { dirs } => {
                let names: Vec<String> = dirs.iter().map(|d| crate::app::display_name(d)).collect();
                let (title, body) = match dirs.len() {
                    1 => (
                        format!("Open a terminal in {} here?", names.join("")),
                        "Here: beside this window's terminals. Or in a new window of its own.".to_string(),
                    ),
                    n => (
                        format!("Open {n} terminals here?"),
                        format!(
                            "{}\n\nHere: beside this window's terminals, side by side. Or in a new window of their own.",
                            names.join(", ")
                        ),
                    ),
                };
                let buttons = [
                    CANCEL,
                    Btn { label: "New Window", hint: "N", keys: &[Key::N], primary: false },
                    ok("This Window"),
                ];
                self.modal(ctx, icon::TERMINAL, &title, &body, &buttons, None, None, None)
            }
            Ask::OpenFolders { dirs } => {
                let names: Vec<String> = dirs.iter().map(|d| crate::app::display_name(d)).collect();
                let here = match (&self.project, dirs.len()) {
                    (Some(p), 1) => format!("Here: in place of {} (its tabs close; unsaved ones are asked about first).", p.name),
                    (Some(p), _) => format!("Here: {} in place of {}, the others each in a new window.", names.first().cloned().unwrap_or_default(), p.name),
                    (None, 1) => "Here: beside this window's terminals.".to_string(),
                    (None, _) => format!("Here: {} beside this window's terminals, the others each in a new window.", names.first().cloned().unwrap_or_default()),
                };
                let title = match dirs.len() {
                    1 => format!("Open {} here?", names.join("")),
                    n => format!("Open {n} folders here?"),
                };
                let body = if dirs.len() > 1 { format!("{}\n\n{here} Or each in a new window.", names.join(", ")) } else { format!("{here} Or in a new window.") };
                let buttons = [
                    CANCEL,
                    Btn { label: if dirs.len() > 1 { "New Windows" } else { "New Window" }, hint: "N", keys: &[Key::N], primary: false },
                    ok("This Window"),
                ];
                self.modal(ctx, icon::FOLDER_OPEN, &title, &body, &buttons, None, None, None)
            }
            Ask::Discard { what, untracked, .. } => {
                let body = match untracked {
                    0 => "They go back to how they were at the last commit. This can't be undone.".to_string(),
                    n => format!(
                        "They go back to how they were at the last commit; {} git never had {} to the trash.",
                        if *n == 1 { "a new file".to_string() } else { format!("{n} new files") },
                        if *n == 1 { "goes" } else { "go" }
                    ),
                };
                self.modal(ctx, icon::UNDO, &format!("Discard {what}?"), &body, &[CANCEL, ok("Discard")], None, None, None)
            }
            Ask::OpenUrl(url) => {
                let body = url.clone();
                self.modal(
                    ctx,
                    icon::LINK,
                    "Open this link in your browser?",
                    &body,
                    &[CANCEL, Btn { label: "Copy", hint: "C", keys: &[Key::C], primary: false }, ok("Open")],
                    None,
                    None,
                    None,
                )
            }
        };
        self.ask = Some(ask);
        match picked {
            Some(usize::MAX) => self.ask = None, // Done
            Some(i) if matches!(self.ask, Some(crate::app::Ask::RemoteAddress)) => {
                self.answer_ask(i == 0, ctx) // Copy Address
            }
            // Keep Windows Here (Browser Only is "yes").
            Some(1) if matches!(self.ask, Some(crate::app::Ask::RemoteHere { .. })) => {
                if let Some(crate::app::Ask::RemoteHere { password }) = self.ask.take() {
                    self.serve_remote(password, false);
                }
            }
            Some(i) if matches!(self.ask, Some(crate::app::Ask::RemoteHere { .. })) => self.answer_ask(i == 2, ctx),
            // Not Now is an answer too: notifications off, and not asked again.
            Some(i) if matches!(self.ask, Some(crate::app::Ask::Notifications)) => {
                self.ask = None;
                self.answer_notifications(i == 1, ctx);
            }
            // Portfolio (GitHub is "yes").
            Some(1) if matches!(self.ask, Some(crate::app::Ask::About)) => {
                self.ask = None;
                self.open_url(crate::PORTFOLIO.into(), ctx);
            }
            Some(3) if matches!(self.ask, Some(crate::app::Ask::About)) => {
                self.ask = None;
                self.run(Command::CheckForUpdates, ctx);
            }
            Some(i) if matches!(self.ask, Some(crate::app::Ask::About)) => self.answer_ask(i == 2, ctx),
            // Don't Ask Again: the setting off (every window), then close.
            Some(1) if matches!(self.ask, Some(crate::app::Ask::CloseTerminals { .. })) => {
                self.save_choice_quietly(crate::app::Setting::ConfirmCloseTerminal.key(), false, ctx);
                self.answer_ask(true, ctx);
            }
            Some(i) if matches!(self.ask, Some(crate::app::Ask::CloseTerminals { .. })) => self.answer_ask(i == 2, ctx),
            // New Window (This Window is "yes").
            Some(1) if matches!(self.ask, Some(crate::app::Ask::OpenTerminals { .. })) => {
                if let Some(crate::app::Ask::OpenTerminals { dirs }) = self.ask.take() {
                    self.terminals_in_new_window(&dirs);
                }
            }
            Some(i) if matches!(self.ask, Some(crate::app::Ask::OpenTerminals { .. })) => self.answer_ask(i == 2, ctx),
            // New Window(s) (This Window is "yes").
            Some(1) if matches!(self.ask, Some(crate::app::Ask::OpenFolders { .. })) => {
                if let Some(crate::app::Ask::OpenFolders { dirs }) = self.ask.take() {
                    self.open_folders_answered(dirs, false, ctx);
                }
            }
            Some(i) if matches!(self.ask, Some(crate::app::Ask::OpenFolders { .. })) => self.answer_ask(i == 2, ctx),
            // Copy (Open is "yes").
            Some(1) if matches!(self.ask, Some(crate::app::Ask::OpenUrl(_))) => {
                if let Some(crate::app::Ask::OpenUrl(url)) = self.ask.take() {
                    self.copy(ctx, url);
                    self.notify("Link copied");
                }
            }
            Some(i) if matches!(self.ask, Some(crate::app::Ask::OpenUrl(_))) => self.answer_ask(i == 2, ctx),
            Some(i) => self.answer_ask(i == 1, ctx),
            None => {}
        }
    }

    /// A centred dialog over a dimmed window: title, body, and buttons (the
    /// first on the left, the rest on the right). Owns the keyboard while up.
    /// Returns the index of the button chosen by click or key.
    /// With `input`, a text field sits under the body; `select` is the char
    /// range selected when it first appears.
    #[allow(clippy::too_many_arguments)]
    fn modal(
        &self,
        ctx: &egui::Context,
        glyph: &str,
        title: &str,
        body: &str,
        buttons: &[Btn],
        input: Option<(&mut String, usize, bool)>,
        more: Option<(&str, &[Btn])>,
        content: Option<&dyn Fn(&mut egui::Ui)>,
    ) -> Option<usize> {
        let pt = self.paint();
        let (c, s) = (&pt.c, pt.s);
        let extra = more.map_or(&[][..], |m| m.1);
        // A dialog that came up this frame leaves this frame's keys alone:
        // they're what opened it (an ↵ that opened it mustn't also answer it).
        let frame = ctx.cumulative_frame_nr();
        let since = self.modal_since.get().unwrap_or(frame);
        self.modal_since.set(Some(since));
        let fresh = since == frame;
        let by_key = ctx.input_mut(|i| {
            buttons
                .iter()
                .chain(extra)
                .position(|b| b.keys.iter().any(|k| i.consume_key(Modifiers::NONE, *k)))
        });
        let by_key = by_key.filter(|_| !fresh);
        // Keys the dialog doesn't use must not reach anything behind it (with
        // a text field, they're its typing).
        if input.is_none() {
            ctx.input_mut(|i| {
                i.events.retain(|e| {
                    !matches!(
                        e,
                        egui::Event::Key { .. } | egui::Event::Text(_) | egui::Event::Paste(_)
                    )
                })
            });
        }

        let screen = ctx.content_rect();
        let dim = Color32::from_black_alpha(if self.config.theme.dark { 110 } else { 50 });
        ctx.layer_painter(egui::LayerId::new(
            egui::Order::Middle,
            egui::Id::unique("modal-backdrop"),
        ))
        .rect_filled(screen, 0.0, dim);

        // At most 70% of the window either way; a long body scrolls.
        let width = (460.0 * s).min(screen.width() * 0.7 - 2.0);
        let pos = pos2(
            screen.center().x - width / 2.0,
            screen.top() + (140.0 * s).min(screen.height() * 0.15),
        );
        // A button with no label is only a key: the content draws what it
        // picks (About's links). With none drawn, there's no button row.
        let drawn_buttons = buttons.iter().any(|b| !b.label.is_empty());
        // The buttons don't fit side by side (a phone): one under another.
        let row_w: f32 = buttons
            .iter()
            .filter(|b| !b.label.is_empty())
            .map(|b| {
                let t = format!("{}  {}", b.label, b.hint);
                let g = ctx.fonts_mut(|f| f.layout_no_wrap(t, pt.font(13.0, Weight::Medium), c.text));
                g.size().x + 8.0 * s + 2.0 * ctx.global_style().spacing.button_padding.x
            })
            .sum();
        let stacked = row_w > width - 40.0 * s;
        // Title, field, buttons, second row.
        let chrome = (100.0
            + if input.is_some() { 50.0 } else { 0.0 }
            + if more.is_some() { 56.0 } else { 0.0 }
            + if stacked { 38.0 * buttons.len().saturating_sub(1) as f32 } else { 0.0 })
            * s;
        let body_max = (screen.height() * 0.7 - 40.0 * s - chrome).max(20.0 * s);
        let mut clicked = None;
        egui::Area::new(egui::Id::unique("modal"))
            .order(egui::Order::Foreground)
            .fixed_pos(pos)
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(c.elevated)
                    .stroke(Stroke::new(1.0, c.border))
                    .corner_radius(12.0 * s)
                    .inner_margin(egui::Margin::same((20.0 * s) as i8))
                    .shadow(egui::Shadow {
                        offset: [0, 12],
                        blur: 40,
                        spread: 0,
                        color: Color32::from_black_alpha(80),
                    })
                    .show(ui, |ui| {
                        ui.set_width(width - 40.0 * s);
                        ui.spacing_mut().item_spacing = vec2(8.0 * s, 6.0 * s);
                        // No title: the content is the whole dialog (About).
                        if !title.is_empty() { ui.horizontal_top(|ui| {
                            ui.label(
                                egui::RichText::new(glyph)
                                    .font(pt.font(18.0, Weight::Regular))
                                    .color(c.accent),
                            );
                            // A long file name wraps; it never widens the dialog.
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(title)
                                        .font(pt.font(16.0, Weight::SemiBold))
                                        .color(c.text),
                                )
                                .wrap(),
                            );
                        }); }
                        if !body.is_empty() {
                            egui::ScrollArea::vertical()
                                .max_height(body_max)
                                .show(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new(body)
                                            .font(pt.font(13.0, Weight::Regular))
                                            .color(c.text_muted),
                                    );
                                });
                        }
                        if let Some(draw) = content {
                            ui.add_space(8.0 * s);
                            draw(ui);
                        }
                        if let Some((text, select, hidden)) = input {
                            ui.add_space(6.0 * s);
                            let id = ui.scope_id().with("modal-input");
                            let field = egui::Frame::NONE
                                .fill(c.background)
                                .stroke(Stroke::new(1.0, c.accent.gamma_multiply(0.8)))
                                .corner_radius(8.0 * s)
                                .inner_margin(egui::Margin::symmetric(
                                    (10.0 * s) as i8,
                                    (8.0 * s) as i8,
                                ));
                            field.show(ui, |ui| {
                                let edit = egui::TextEdit::singleline(text)
                                    .password(hidden)
                                    .id(id)
                                    .frame(egui::Frame::NONE)
                                    .font(pt.font(14.0, Weight::Regular))
                                    .text_color(c.text)
                                    .desired_width(f32::INFINITY);
                                let resp = ui.add(edit);
                                // First frame: take the keyboard, select the name's stem.
                                if !resp.has_focus() {
                                    resp.request_focus();
                                    if let Some(mut state) = egui::TextEdit::load_state(ctx, id) {
                                        let range = egui::text::CCursorRange::two(
                                            egui::text::CCursor::new(0),
                                            egui::text::CCursor::new(select),
                                        );
                                        state.cursor.set_char_range(Some(range));
                                        state.store(ctx, id);
                                    }
                                }
                            });
                        }
                        let button = |ui: &mut egui::Ui, b: &Btn| {
                            let color = if b.primary { c.accent_text } else { c.text };
                            let text = egui::RichText::new(format!("{}  {}", b.label, b.hint))
                                .font(pt.font(13.0, Weight::Medium))
                                .color(color);
                            let widget = egui::Button::new(text)
                                .fill(if b.primary { c.accent } else { c.surface })
                                .stroke(Stroke::new(
                                    1.0,
                                    if b.primary { c.accent } else { c.border },
                                ))
                                .corner_radius(8.0 * s)
                                .min_size(vec2(0.0, 32.0 * s));
                            ui.add(widget).clicked()
                        };
                        if drawn_buttons {
                            ui.add_space(12.0 * s);
                        }
                        // Too narrow for the row (a phone): one under another,
                        // the main choice first.
                        if !drawn_buttons {
                        } else if stacked {
                            let order = (1..buttons.len()).rev().chain(buttons.first().map(|_| 0));
                            for i in order {
                                let Some(b) = buttons.get(i) else { continue };
                                let full = egui::Layout::top_down_justified(egui::Align::Center);
                                if ui.with_layout(full, |ui| button(ui, b)).inner {
                                    clicked = Some(i);
                                }
                            }
                        } else {
                            ui.horizontal(|ui| {

                                if let Some(first) = buttons.first()
                                    && button(ui, first)
                                {
                                    clicked = Some(0);
                                }
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        for (i, b) in buttons.iter().enumerate().skip(1).rev() {
                                            if button(ui, b) {
                                                clicked = Some(i);
                                            }
                                        }
                                    },
                                );
                            });
                        }
                        // A second row for choices that cover more than this one.
                        if let Some((caption, row)) = more {
                            ui.add_space(8.0 * s);
                            ui.separator();
                            let row_layout = egui::Layout::left_to_right(egui::Align::Center)
                                .with_main_wrap(true);
                            ui.with_layout(row_layout, |ui| {
                                ui.label(
                                    egui::RichText::new(caption)
                                        .font(pt.font(12.5, Weight::Regular))
                                        .color(c.text_subtle),
                                );
                                for (j, b) in row.iter().enumerate() {
                                    if button(ui, b) {
                                        clicked = Some(buttons.len() + j);
                                    }
                                }
                            });
                        }
                    });
            });
        by_key.or(clicked)
    }

    /// A slim, seamless bar: drag to move the window, double-click to zoom.
    /// Returns whether the sidebar button was clicked.
    /// The title bar: whether its sidebar button was clicked, and a part of
    /// the path clicked (to show in the tree).
    fn titlebar(&self, ui: &mut egui::Ui) -> (bool, Option<PathBuf>) {
        let pt = self.paint();
        let c = &pt.c;
        let height = 32.0_f32.max(22.0 * pt.s);
        let (rect, resp) =
            ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click_and_drag());
        let p = ui.painter();
        p.rect_filled(rect, 0.0, c.surface);
        p.hline(
            rect.x_range(),
            rect.bottom() - 0.5,
            Stroke::new(1.0, c.border),
        );

        // "project · file": the project bright, the file quieter, each a
        // click to show it in the file tree (the file's whole path on hover).
        // Too wide (a phone), the project goes. Centred, it keeps clear of
        // the window buttons either side.
        // Window buttons: macOS's on the left; elsewhere ours, on the right.
        let own_buttons = !cfg!(target_os = "macos") && !self.remote_pass;
        let side = if self.remote_pass { 8.0 } else if own_buttons { 3.0 * 46.0 * pt.s } else { 78.0 };
        let room = (rect.width() - 2.0 * (side + 32.0 * pt.s)).max(40.0);
        let mut shown = self.crumbs();
        let font = |w| pt.font(12.5, w);
        let sep = ui.fonts_mut(|f| f.layout_no_wrap("  \u{00b7}  ".to_string(), font(Weight::Regular), c.text_subtle));
        let width: f32 = shown.iter().map(|k| ui.fonts_mut(|f| f.layout_no_wrap(k.text.clone(), font(k.weight), c.text)).size().x).sum::<f32>()
            + sep.size().x * shown.len().saturating_sub(1) as f32;
        if width > room && shown.len() > 1 {
            shown.remove(0);
        }
        // The file alone still too wide: it ends in "…".
        let galleys: Vec<_> = shown
            .iter()
            .map(|k| {
                let mut job = LayoutJob::single_section(
                    k.text.clone(),
                    egui::TextFormat::simple(font(k.weight), if k.bright { c.text } else { c.text_muted }),
                );
                job.wrap = egui::text::TextWrapping { max_width: room, max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
                ui.fonts_mut(|f| f.layout_job(job))
            })
            .collect();
        let total: f32 = galleys.iter().map(|g| g.size().x).sum::<f32>() + sep.size().x * galleys.len().saturating_sub(1) as f32;
        let mut x = rect.center().x - total / 2.0;
        let mut picked = None;
        for (n, (g, k)) in galleys.into_iter().zip(&shown).enumerate() {
            if n > 0 {
                p.galley(pos2(x, rect.center().y - sep.size().y / 2.0), sep.clone(), c.text_subtle);
                x += sep.size().x;
            }
            let r = Rect::from_min_size(pos2(x, rect.center().y - g.size().y / 2.0), g.size());
            x += g.size().x;
            let Some(path) = &k.path else {
                p.galley(r.min, g, c.text);
                continue;
            };
            // Click only: a drag still moves the window.
            let hit = ui.interact(r.expand2(vec2(3.0, 6.0) * pt.s), egui::Id::unique(("crumb", n)), Sense::click());
            hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, &k.text));
            if hit.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            let color = if hit.hovered() || k.bright { c.text } else { c.text_muted };
            p.galley(r.min, g, color);
            let tip = match (k.file, self.folder_tip()) {
                (false, Some(tip)) => tip,
                _ => {
                    let key = self.shortcut(Command::FocusSidebar).map(|k| format!("  {k}")).unwrap_or_default();
                    format!("{}\n\nClick to show it in the file tree{key}", crate::ui::tilde(&path.to_string_lossy()))
                }
            };
            if hit.on_hover_text(tip).clicked() {
                picked = Some(path.clone());
            }
        }

        if resp.drag_started() {
            ui.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
        if resp.double_clicked() {
            crate::app::toggle_maximized(ui.ctx());
        }
        if own_buttons {
            self.window_buttons(ui, rect);
        }

        // The sidebar button, just right of the traffic lights.
        if self.project.is_none() {
            return (false, picked);
        }
        // Room for the macOS window buttons, which a browser's copy hasn't got.
        let buttons = cfg!(target_os = "macos") && !self.remote_pass;
        let x = rect.left() + if buttons { 78.0 } else { 8.0 };
        let size = if self.view().compact { 30.0 } else { 24.0 } * pt.s; // a finger on a phone
        let r = Rect::from_min_size(pos2(x, rect.center().y - size / 2.0), vec2(size, size));
        let b = ui.interact(r, egui::Id::unique("sidebar-button"), Sense::click());
        let on = self.sidebar_shown();
        if b.hovered() {
            ui.painter().rect_filled(r, 5.0 * pt.s, c.hover);
        }
        let color = if b.hovered() {
            c.text
        } else if on {
            c.text_muted
        } else {
            c.text_subtle
        };
        ui.painter().text(
            r.center(),
            Align2::CENTER_CENTER,
            icon::SIDEBAR,
            pt.font(14.0, Weight::Regular),
            color,
        );
        let keys = self
            .config
            .keymap
            .combo_for(Command::ToggleSidebar)
            .map(|k| format!("  {}", k.label()))
            .unwrap_or_default();
        let toggle = b
            .on_hover_text(format!("{} File Tree{keys}", if on { "Hide" } else { "Show" }))
            .clicked();
        (toggle, picked)
    }

    /// The title's parts: the project and the file in front (a file outside
    /// the project: its path, not a part a click takes to the tree).
    pub(crate) fn crumbs(&self) -> Vec<Crumb> {
        let part = |text: String, path: Option<PathBuf>, bright: bool, file: bool| Crumb {
            text,
            path,
            weight: if bright { Weight::Medium } else { Weight::Regular },
            bright,
            file,
        };
        let tab = self.active_tab();
        let Some(proj) = &self.project else {
            return vec![part("Roxaruu".into(), None, false, false)];
        };
        let mut out = vec![part(proj.name.clone(), Some(proj.root.clone()), true, false)];
        let Some(tab) = tab else { return out };
        match tab.path().filter(|p| p.starts_with(&proj.root)) {
            Some(path) => out.push(part(tab.name(), Some(path.clone()), false, true)),
            None => out.push(part(self.tab_rel(tab), None, false, true)),
        }
        out
    }

    /// Off macOS the window has no system frame (one title bar, ours): its
    /// minimize, maximize / restore and close, at the bar's right as on
    /// Windows, each with its key in the tooltip.
    fn window_buttons(&self, ui: &egui::Ui, bar: Rect) {
        let pt = self.paint();
        let (c, s) = (&pt.c, pt.s);
        let ctx = ui.ctx();
        let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        let key = |cmd: Command| self.shortcut(cmd).map(|k| format!("  {k}")).unwrap_or_default();
        let buttons = [
            (icon::WINDOW_MINIMIZE, "Minimize".to_string(), false),
            (
                if maximized { icon::WINDOW_RESTORE } else { icon::WINDOW_MAXIMIZE },
                format!("{}{}", if maximized { "Restore" } else { "Maximize" }, key(Command::MaximizeWindow)),
                false,
            ),
            (icon::WINDOW_CLOSE, format!("Close{}", key(Command::Quit)), true),
        ];
        let w = 46.0 * s;
        for (n, (glyph, tip, close)) in buttons.into_iter().enumerate() {
            let r = Rect::from_min_size(pos2(bar.right() - w * (3 - n) as f32, bar.top()), vec2(w, bar.height() - 1.0));
            let resp = ui.interact(r, egui::Id::unique(("window-button", n)), Sense::click());
            if resp.hovered() {
                // Close turns red, as everywhere.
                let bg = if close { Color32::from_rgb(196, 43, 28) } else { c.hover };
                ui.painter().rect_filled(r, 0.0, bg);
            }
            let color = if resp.hovered() && close { Color32::WHITE } else { c.text_muted };
            ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph, pt.font(13.0, Weight::Regular), color);
            if resp.on_hover_text(tip).clicked() {
                match n {
                    0 => crate::sys::minimize(ctx, true),
                    1 => crate::app::toggle_maximized(ctx),
                    // Through the close request: "Close this window?" asks first.
                    _ => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                }
            }
        }
    }

    /// Off macOS, with no system frame: the window's edges and corners
    /// resize it (the cursor says so), and a hairline marks its edge.
    fn window_edges(&self, ui: &egui::Ui) {
        if cfg!(target_os = "macos") || self.remote_pass {
            return;
        }
        let ctx = ui.ctx();
        let (maximized, fullscreen) = ctx.input(|i| {
            let v = i.viewport();
            (v.maximized.unwrap_or(false), v.fullscreen.unwrap_or(false))
        });
        if maximized || fullscreen {
            return;
        }
        let r = ctx.content_rect();
        let c = &self.config.theme.colors;
        ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("window-edge")))
            .rect_stroke(r, 0.0, Stroke::new(1.0, c.border), StrokeKind::Inside);
        use egui::ResizeDirection as D;
        let (e, k) = (5.0, 12.0); // an edge's grip, a corner's
        let edges = [
            (Rect::from_min_max(r.min, pos2(r.min.x + k, r.min.y + k)), D::NorthWest, CursorIcon::ResizeNorthWest),
            (Rect::from_min_max(pos2(r.max.x - k, r.min.y), pos2(r.max.x, r.min.y + k)), D::NorthEast, CursorIcon::ResizeNorthEast),
            (Rect::from_min_max(pos2(r.min.x, r.max.y - k), pos2(r.min.x + k, r.max.y)), D::SouthWest, CursorIcon::ResizeSouthWest),
            (Rect::from_min_max(pos2(r.max.x - k, r.max.y - k), r.max), D::SouthEast, CursorIcon::ResizeSouthEast),
            (Rect::from_min_max(r.min, pos2(r.max.x, r.min.y + e)), D::North, CursorIcon::ResizeNorth),
            (Rect::from_min_max(pos2(r.min.x, r.max.y - e), r.max), D::South, CursorIcon::ResizeSouth),
            (Rect::from_min_max(r.min, pos2(r.min.x + e, r.max.y)), D::West, CursorIcon::ResizeWest),
            (Rect::from_min_max(pos2(r.max.x - e, r.min.y), r.max), D::East, CursorIcon::ResizeEast),
        ];
        for (n, (rect, dir, cursor)) in edges.into_iter().enumerate() {
            let resp = ui.interact(rect, egui::Id::unique(("window-edge", n)), Sense::drag());
            if resp.hovered() || resp.dragged() {
                ctx.set_cursor_icon(cursor);
            }
            if resp.drag_started() {
                ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(dir));
            }
        }
    }

    /// The keys that matter where the keyboard is now: `(keys, what, command)`.
    /// A command's keys are its current binding, so remaps show up here.
    /// A key for `c`, if it can run now, with what it does here.
    fn hint(&self, c: Command, what: &'static str) -> Option<StatusHint> {
        let k = self.available(c).then(|| self.reaching_combo(c)).flatten()?;
        crate::keymap::note_shown(c);
        Some((k.label(), what, Some(c)))
    }

    /// `c`'s first key that gets to the app from where the keyboard is
    /// (off macOS a terminal's shell keeps plain Ctrl chords).
    pub(crate) fn reaching_combo(&self, c: Command) -> Option<crate::keymap::Combo> {
        self.config.keymap.combos(c).find(|k| self.key_reaches(c, k))
    }

    /// Whether `c`'s key gets to the app from where the keyboard is: it
    /// works there (`works_here`), and off macOS a terminal keeps plain
    /// Ctrl chords for its shell (but for `passes_the_shell`), so a hint
    /// there mustn't promise one.
    fn key_reaches(&self, c: Command, k: &crate::keymap::Combo) -> bool {
        let (key, m) = k.chord();
        self.works_here(c)
            && !(self.in_text_box() && crate::app::is_text_editing(c)) // the box's own keys, not ours
            && (!(self.terminal_focused() && crate::terminal::belongs_to_shell(key, m)) || crate::terminal::passes_the_shell(c))
    }

    /// Every key in the status bar: the tree's section, then the rest.
    #[cfg(test)]
    pub(crate) fn status_hints(&self) -> Vec<StatusHint> {
        let mut v = self.tree_hints();
        v.extend(self.bar_hints());
        v
    }

    /// The status bar under the file tree: the tree's keys only. With the
    /// keyboard in it, what it does; elsewhere, how to get in or hide it.
    pub(crate) fn tree_hints(&self) -> Vec<StatusHint> {
        let cmd = |c, what| self.hint(c, what);
        let raw = |keys: &str, what: &'static str| Some((keys.to_string(), what, None));
        let back = if self.sidebar.from_tree { "back to files" } else { "back to editor" };
        let mut list = if self.palette.is_some() || self.modal_open() || !self.sidebar_shown() {
            vec![]
        } else if self.changes.on {
            let mut list = self.change_hints();
            list.insert(0, mark(icon::SOURCE_CONTROL));
            return tidy(list);
        } else if self.focus != Focus::Sidebar {
            vec![
                self.focus_hint(Focus::Sidebar).and_then(|(c, what)| cmd(c, what)),
                cmd(Command::ToggleSidebar, "hide"),
            ]
        } else if self.sidebar.searching && self.sidebar.query.is_empty() {
            vec![raw("type", "search"), raw("↓", "browse"), raw("esc", back)]
        } else if !self.sidebar.query.is_empty() {
            vec![
                raw("↑↓", "choose"),
                raw("↵", "open"),
                cmd(Command::RenameFile, "rename"),
                cmd(Command::DeleteFile, "move to trash"),
                raw("esc", back),
            ]
        } else {
            // Most useful first: a narrow tree shows what fits.
            vec![
                raw("↵", "open"),
                cmd(Command::SourceControl, "source control"),
                cmd(Command::NewFile, "new file"),
                cmd(Command::NewFolder, "new folder"),
                cmd(Command::RenameFile, "rename"),
                cmd(Command::OpenInTerminal, "open in terminal"),
                cmd(Command::DeleteFile, "move to trash"),
                raw("space", "preview"),
                cmd(Command::CollapseFolders, "collapse all"),
                cmd(Command::ToggleSidebar, "hide"),
                // (Find by name's key is in the search box above.)
                raw("↑↓←→", "move around"),
            ]
        };
        list.insert(0, mark(icon::FOLDER));
        tidy(list)
    }

    /// The Changes view's keys: the way in from elsewhere; in it, what the
    /// message box or the chosen row can do, most useful first.
    fn change_hints(&self) -> Vec<Option<StatusHint>> {
        use crate::ui::changes::Row;
        let cmd = |c, what| self.hint(c, what);
        let raw = |keys: &str, what: &'static str| Some((keys.to_string(), what, None));
        // Elsewhere, its keys that work from there (`works_in`; Open the
        // Changed File shows on the editor's row).
        if !self.changes_focused() {
            return vec![
                cmd(Command::SourceControl, "go to"),
                cmd(Command::GitCommit, "commit"),
                cmd(Command::GitCommitAll, "commit all"),
                cmd(Command::GitPush, "push"),
                cmd(Command::GitPushAll, "push all"),
                cmd(Command::GitPull, "pull"),
                cmd(Command::GitPullAll, "pull all"),
                cmd(Command::GitDiscard, "discard"),
                cmd(Command::ToggleSidebar, "hide"),
            ];
        }
        let commit = [cmd(Command::GitCommit, "commit"), cmd(Command::GitCommitAll, "commit all"), cmd(Command::GitMenu, "more")];
        let fold = cmd(Command::CollapseFolders, if self.all_folded() { "expand all" } else { "collapse all" });
        if self.changes.typing {
            return commit.into_iter().chain([raw("↓", "to the changes"), raw("esc", "leave the message")]).collect();
        }
        let row = self.chosen_row();
        let staged = matches!(row, Some(Row::File(_, true, _) | Row::Section(_, true)));
        let open = match row {
            Some(Row::File(..)) => raw("↵", "show changes"),
            Some(Row::Commit(..)) => raw("↵", "show commit"),
            Some(Row::Repo(_) | Row::History(_)) => raw("↵", "open / close"),
            _ => None,
        };
        let stage = if self.can_stage() { raw("space", if staged { "unstage" } else { "stage" }) } else { None };
        // Most used first: a narrow sidebar shows what fits.
        let [commit, commit_all, more] = commit;
        let mut list = vec![stage, commit, cmd(Command::GitPush, "push"), open, commit_all, more];
        list.extend([
            cmd(Command::GitPushAll, "push all"),
            cmd(Command::GitPull, "pull"),
            cmd(Command::GitPullAll, "pull all"),
            cmd(Command::GitStageAll, "stage all"),
            cmd(Command::GitDiscard, "discard"),
            cmd(Command::GitOpenFile, "open file"),
            fold,
            raw("type", "message"),
            cmd(Command::FocusSidebar, "files"),
            raw("esc", "back to editor"),
        ]);
        list
    }

    /// The rest of the status bar: the terminal's keys, then the two that
    /// are for the whole app (every command, every shortcut).
    pub(crate) fn bar_hints(&self) -> Vec<StatusHint> {
        let cmd = |c, what| self.hint(c, what);
        if self.palette.is_some() || self.modal_open() {
            return Vec::new();
        }
        let shown = self.terminal_open && !self.terminals.is_empty();
        // A key shows once: the way back to the editor is on the editor's
        // own row when that's drawn, the terminal's tab keys on its row.
        let editor_row = !self.tabs.is_empty() && !self.terminal_max && !self.view().short;
        let mut list = if self.terminal_focused() {
            vec![
                mark(icon::FILE),
                cmd(Command::SwitchFocus, "go to").filter(|_| !editor_row),
                mark(icon::TERMINAL),
                cmd(Command::ToggleTerminal, "hide"),
                cmd(Command::MaximizeTerminal, if self.terminal_max { "restore size" } else { "maximize" }),
                cmd(Command::ZenTerminal, if self.zen.is_some() { "leave zen" } else { "zen" }),
                cmd(Command::SwitchTerminal, "switch"),
                cmd(Command::TerminalBottom, "to the bottom"),
                cmd(Command::ClearTerminal, "clear"),
                cmd(Command::CopyTerminalOutput, "copy output"),
                cmd(Command::OpenTerminalLink, "open a link"),
            ]
        } else if self.terminals.is_empty() {
            vec![
                mark(icon::TERMINAL),
                self.focus_hint(Focus::Terminal)
                    .and_then(|(c, what)| cmd(c, what))
                    .or_else(|| cmd(Command::ToggleTerminal, "open")),
                cmd(Command::MaximizeTerminal, "open maximized"),
                cmd(Command::ZenTerminal, "open zen"),
            ]
        } else {
            vec![
                mark(icon::TERMINAL),
                self.focus_hint(Focus::Terminal).and_then(|(c, what)| cmd(c, what)),
                cmd(Command::ToggleTerminal, if shown { "hide" } else { "show" }),
                cmd(Command::MaximizeTerminal, if shown { "maximize" } else { "show maximized" }).filter(|_| !self.terminal_max),
                cmd(Command::ZenTerminal, if shown { "zen" } else { "show zen" }).filter(|_| self.zen.is_none()),
                cmd(Command::NewTerminal, "new").filter(|_| !shown || self.view().short),
            ]
        };
        // The tree hidden: the bar starts with the way back to it.
        if !self.sidebar_shown() && self.project.is_some() {
            list.splice(0..0, [mark(icon::FOLDER), cmd(Command::ToggleSidebar, "show")]);
        }
        list.extend([
            mark(icon::KEYBOARD),
            cmd(Command::OpenFolder, "open…"),
            cmd(Command::Palette, "all commands"),
            cmd(Command::Help, "all shortcuts"),
            cmd(Command::ClipboardHistory, "clipboard history"),
            cmd(Command::Todos, "to-dos"),
        ]);
        tidy(list)
    }

    /// The row under the editor's tabs: the editor's keys (saving first,
    /// then finding and going places), then its tabs' keys.
    pub(crate) fn editor_hints(&self) -> Vec<Hint> {
        let cmd = |c, what| self.hint(c, what).map(|(k, w, _)| (vec![k], w));
        let raw = |keys: &str, what: &'static str| Some((vec![keys.to_string()], what));
        let unsaved = self.active_tab().is_some_and(|t| t.buf.modified);
        let others = self.tabs.iter().enumerate().any(|(i, t)| t.buf.modified && Some(i) != self.active);
        let mut list = vec![hint_mark(icon::FILE)];
        if self.focus == Focus::Find {
            list.extend([
                raw("↵", "next match"),
                raw("⇧↵", "previous match"),
                // A huge file is read-only: nothing to replace.
                if self.editable() { raw("⇥", "replace") } else { None },
                raw("esc", "close find"),
            ]);
        } else if self.active_tab().is_some_and(|t| t.diff.is_some()) {
            list.push(cmd(Command::GitOpenFile, "open the file"));
        }
        list.extend([
            cmd(Command::Save, "save").filter(|_| unsaved),
            cmd(Command::SaveAll, "save all").filter(|_| others),
        ]);
        if self.focus != Focus::Find {
            list.extend([
                cmd(Command::Find, "find"),
                cmd(Command::Replace, "replace"),
                cmd(Command::GoToLine, "go to line"),
                raw("right-click", "more actions"),
                hint_mark(icon::SEARCH),
                cmd(Command::GoToFile, "find file by name"),
                cmd(Command::SearchInFiles, "search all files"),
            ]);
        }
        let mut out: Vec<Hint> = list.into_iter().flatten().collect();
        out.extend(hint_mark(icon::TABS));
        out.extend(self.tab_hints(false));
        out
    }

    /// The command (and what to call it) that takes the keyboard to the
    /// editor, the file tree or the terminal from where it is now: none to
    /// where it already is, or while a list or dialog has it.
    pub(crate) fn focus_hint(&self, to: Focus) -> Option<(Command, &'static str)> {
        if self.palette.is_some() || self.modal_open() {
            return None;
        }
        let here = if self.terminal_focused() {
            Focus::Terminal
        } else if self.focus == Focus::Sidebar && self.sidebar_shown() {
            Focus::Sidebar
        } else {
            Focus::Editor // the find bar is the editor's
        };
        match to {
            _ if to == here => None,
            // ⇧⌘E goes into the tree, and back out of it.
            Focus::Editor if here == Focus::Sidebar => Some((Command::FocusSidebar, "go to")),
            Focus::Editor => Some((Command::SwitchFocus, "go to")),
            Focus::Sidebar => self.project.as_ref().map(|_| (Command::FocusSidebar, "go to")),
            _ => Some((Command::SwitchFocus, self.terminal_verb())),
        }
    }

    /// `focus_hint` as a key hint, for drawing on the area it goes to.
    pub(crate) fn go_hint(&self, to: Focus) -> Option<Hint> {
        let (c, what) = self.focus_hint(to)?;
        Some((vec![self.shortcut(c)?], what))
    }

    /// What ⌘J does from outside the terminal: shows it if need be.
    fn terminal_verb(&self) -> &'static str {
        if self.terminal_open && !self.terminals.is_empty() {
            "go to"
        } else {
            "open"
        }
    }

    /// Returns a command picked from the hints or the caret position.
    /// Where the caret is, for the status bar.
    pub(crate) fn status_position(&self) -> Option<String> {
        self.active_tab().map(|t| {
            if let Some(h) = &t.huge {
                return format!("Ln {} of {}  ·  read-only", h.cursor + 1, h.lines());
            }
            let b = &t.buf;
            let selected = b
                .selection()
                .map(|(a, e)| format!("  ({} selected)", e - a))
                .unwrap_or_default();
            format!(
                "Ln {}, Col {}{selected}",
                b.cursor_row() + 1,
                b.cursor_col() + 1
            )
        })
    }

    /// `tree_w`: how wide the file tree beside it is (0 with none): the
    /// tree's keys go under it, the terminal's beside them.
    fn status_bar(&self, ui: &mut egui::Ui, tree_w: f32) -> Option<Command> {
        let pt = self.paint();
        let (c, s) = (&pt.c, pt.s);
        let (rect, resp) =
            ui.allocate_exact_size(vec2(ui.available_width(), 26.0 * s), Sense::hover());
        let p = ui.painter();
        p.rect_filled(rect, 0.0, c.surface);
        p.hline(rect.x_range(), rect.top() + 0.5, Stroke::new(1.0, c.border));
        let font = pt.font(12.0, Weight::Regular);

        let mut picked = None;
        let position = self.status_position();
        // A terminal with the keyboard: what it's doing, where a file's
        // language would be.
        let lang = if self.terminal_focused() {
            self.terminal().map(|t| t.pane.pulse().map_or("idle".into(), Pulse::label))
        } else {
            self.active_tab().map(|t| crate::syntax::Lang::label(t.buf.lang, t.path().map(|p| p.as_path())))
        };
        // Remote access, with the key that shows its address and state.
        let key = self
            .shortcut(Command::ShowRemoteAddress)
            .map(|k| format!("  {k}"))
            .unwrap_or_default();
        // A compact view keeps what's about the file (and remote trouble);
        // the version and the meters are for a roomy window.
        let full = !self.view().compact;
        let remote = self.remote.on.then(|| match (&self.remote.problem, self.remote.clients) {
            (Some(_), _) if full => format!("{}  remote: needs attention{key}", icon::WARNING),
            (Some(_), _) => icon::WARNING.to_string(),
            (None, _) if !full => String::new(),
            (None, 0) => format!("{}  remote on{key}", icon::EYE),
            (None, n) => format!("{}  remote · {n} viewing{key}", icon::EYE),
        });
        // An update waiting: the version says so, in the accent.
        let news = match self.update_state() {
            crate::app::Update::Ready(v) => Some(format!("Roxaruu {v} is ready")),
            crate::app::Update::Installed(v) => Some(format!("Roxaruu {v} is installed")),
            crate::app::Update::ByHand(v) => Some(format!("Roxaruu {v} is out")),
            _ => None,
        };
        // Text bigger or smaller than the default (⌘= ⌘−): by how much;
        // a click puts it back.
        let (st, d) = (&self.config.settings, crate::config::Settings::default());
        let zoomed = (st.ui_font_size != d.ui_font_size || st.code_font_size != d.code_font_size)
            .then(|| format!("{}  {:.0}%", icon::FONT, st.ui_font_size / d.ui_font_size * 100.0));
        let stats = [
            full.then(|| match news {
                Some(_) => format!("v{}  {}", crate::VERSION, icon::DOWNLOAD),
                None => format!("v{}", crate::VERSION),
            }),
            zoomed,
            remote.filter(|r| !r.is_empty()),
            self.mem_kb
                .filter(|_| full)
                .map(|kb| format!("{}  {:.0} MB", icon::CHIP, kb as f64 / 1024.0)),
            // A browser's copy: the frames it gets, not this window's own.
            if self.remote_pass { self.remote.fps } else { self.fps }
                .filter(|_| full)
                .map(|f| format!("{}  {f:.1} fps", icon::PULSE)),
            lang,
        ];
        // Right to left, as many as fit. The version (the first) is About
        // Roxaruu on click, the text size Reset Text Size, and the position
        // Go to Line: only they look like buttons.
        let mut x = rect.right() - 12.0 * s;
        for (i, text) in stats.into_iter().enumerate() {
            let Some(text) = text else { continue };
            let color = if i == 0 && news.is_some() { c.accent } else { c.text_subtle };
            let g = ui.fonts_mut(|f| f.layout_no_wrap(text, font.clone(), color));
            if x - g.size().x < rect.left() + 12.0 * s {
                break;
            }
            x -= g.size().x;
            let button = match i {
                0 => Some((Command::About, "About Roxaruu")),
                1 => Some((Command::ResetZoom, "Reset Text Size")),
                _ => None,
            };
            if let Some((command, title)) = button {
                let r = Rect::from_min_size(
                    pos2(x - 6.0 * s, rect.top() + 3.0 * s),
                    vec2(g.size().x + 12.0 * s, rect.height() - 6.0 * s),
                );
                let b = ui.interact(r, egui::Id::unique(("status-button", i)), Sense::click());
                #[cfg(test)]
                drawn(ui, [], Some((r, command)));
                let mut keys = String::new();
                if b.hovered() {
                    keys = self.shortcut(command).map(|k| format!("  {k}")).unwrap_or_default();
                    p.rect_filled(r, 4.0 * s, c.hover);
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                let tip = match &news {
                    Some(n) if i == 0 => format!("{n} — {title}{keys}"),
                    _ => format!("{title}{keys}"),
                };
                if b.on_hover_text(tip).clicked() {
                    picked = Some(command);
                }
            }
            p.galley(pos2(x, rect.center().y - g.size().y / 2.0), g, c.text_subtle);
            x -= 20.0 * s;
        }
        if let Some(position) = position.filter(|_| x > rect.left() + 120.0 * s) {
            let g = ui.fonts_mut(|f| f.layout_no_wrap(position, font.clone(), c.text_subtle));
            let r = Rect::from_min_size(
                pos2(x - g.size().x - 6.0 * s, rect.top() + 3.0 * s),
                vec2(g.size().x + 12.0 * s, rect.height() - 6.0 * s),
            );
            // Clicking "Ln 12, Col 4" is Go to Line, as in VS Code.
            let go = ui.interact(r, egui::Id::unique("status-position"), Sense::click());
            // Its key only in the tooltip: from a terminal ⌃L is the shell's.
            let mut keys = String::new();
            if go.hovered() {
                keys = self.shortcut(Command::GoToLine).map(|k| format!("  {k}")).unwrap_or_default();
                ui.painter().rect_filled(r, 4.0 * s, c.hover);
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            ui.painter().galley(
                pos2(r.left() + 6.0 * s, rect.center().y - g.size().y / 2.0),
                g,
                c.text_subtle,
            );
            if go.on_hover_text(format!("Go to Line{keys}")).clicked() {
                picked = Some(Command::GoToLine);
            }
            x = r.left();
        }
        // The key hints get everything left of the stats.
        let stats_left = x;

        let left = match self.status_line() {
            Some(msg) => Some((format!("{}  {msg}", icon::ERROR), c.error)),
            None if self.indexing() => Some(("Indexing files…".to_string(), c.text_subtle)),
            None => None,
        };
        // Under the tree, its keys; a line between it and the rest.
        let split = rect.left() + tree_w;
        if tree_w > 0.0 {
            p.vline(split - 0.5, rect.y_range().shrink(5.0 * s), Stroke::new(1.0, c.border));
            picked = picked.or(self.tree_strip(ui, rect, rect.left() + 10.0 * s, split - 8.0 * s));
        }
        let from = if tree_w > 0.0 { split + 10.0 * s } else { rect.left() + 10.0 * s };
        if let Some((text, color)) = left {
            p.text(pos2(from + 2.0 * s, rect.center().y), Align2::LEFT_CENTER, text, font.clone(), color);
        } else {
            let mut hints = self.bar_hints();
            if tree_w <= 0.0 {
                // No tree beside: a drawer's keys (a compact view) go first.
                hints.splice(0..0, self.tree_hints());
            }
            picked = picked.or(self.hints_strip(ui, rect, from, stats_left - 16.0 * s, hints, "bar"));
        }

        // Hover lists every config problem, not just the first.
        if self.errors().next().is_some() {
            resp.on_hover_ui(|ui| {
                for e in self.errors() {
                    ui.label(egui::RichText::new(e).color(c.error));
                }
            });
        }
        picked
    }

    /// Status bar keys from `x0`, as many as fit before `x1`: a small keycap
    /// and what it does; click one to do it.
    fn hints_strip(
        &self,
        ui: &egui::Ui,
        rect: Rect,
        x0: f32,
        x1: f32,
        hints: Vec<StatusHint>,
        salt: &str,
    ) -> Option<Command> {
        self.hints_strip_fit(ui, rect, x0, x1, hints, salt, false).0
    }

    /// `hints_strip`, also saying how many of `hints` fit; `dry` only measures.
    #[allow(clippy::too_many_arguments)]
    fn hints_strip_fit(
        &self,
        ui: &egui::Ui,
        rect: Rect,
        x0: f32,
        x1: f32,
        hints: Vec<StatusHint>,
        salt: &str,
        dry: bool,
    ) -> (Option<Command>, usize) {
        let mut p = ui.painter().clone();
        if dry {
            p.set_invisible();
        }
        let mut fit = 0;
        let pt = self.paint();
        let (c, s) = (&pt.c, pt.s);
        let cap_font = fonts::keycap(10.5 * s);
        let mut picked = None;
        let mut x = x0;
        // Each group (`mark`: its icon, then its keys) sits in a faint box of
        // its own, so which keys are the terminal's, say, shows at a glance.
        // The box goes in under them once its width is known.
        let pad = 6.0 * s;
        let mut group: Option<(egui::layers::ShapeIdx, f32)> = None;
        let mut end = x0;
        let close = |group: &mut Option<(egui::layers::ShapeIdx, f32)>, end: f32| {
            if let Some((idx, start)) = group.take() {
                let r = Rect::from_min_max(pos2(start, rect.center().y - 11.0 * s), pos2(end + pad, rect.center().y + 11.0 * s));
                p.set(idx, egui::epaint::RectShape::new(r, 6.0 * s, c.hover, Stroke::new(1.0, c.border), StrokeKind::Inside));
            }
        };
        let mut hints = hints.into_iter().enumerate().peekable();
        while let Some((i, (keys, what, command))) = hints.next() {
            // A group's icon: drawn only with its first key beside it.
            if keys.is_empty() {
                let g = ui.fonts_mut(|f| f.layout_no_wrap(what.to_string(), pt.font(12.5, Weight::Regular), c.text_subtle));
                let next = hints.peek().map_or(f32::INFINITY, |(_, (k, w, _))| {
                    ui.fonts_mut(|f| f.layout_no_wrap(k.clone(), cap_font.clone(), c.text_muted).size().x + f.layout_no_wrap(w.to_string(), pt.font(11.5, Weight::Regular), c.text_subtle).size().x) + 15.0 * s
                });
                let at = if group.is_some() { x + 2.0 * pad - 14.0 * s + 14.0 * s } else { x + pad };
                if at + g.size().x + 7.0 * s + next + pad > x1 {
                    break;
                }
                close(&mut group, end);
                group = Some((p.add(egui::Shape::Noop), at - pad));
                p.galley(pos2(at, rect.center().y - g.size().y / 2.0), g.clone(), c.text_subtle);
                x = at + g.size().x + 7.0 * s;
                fit = i + 1;
                continue;
            }
            let kg = ui.fonts_mut(|f| f.layout_no_wrap(keys, cap_font.clone(), c.text_muted));
            let wg = ui.fonts_mut(|f| f.layout_no_wrap(what.to_string(), pt.font(11.5, Weight::Regular), c.text_subtle));
            let cap_w = kg.size().x + 10.0 * s;
            let w = cap_w + 5.0 * s + wg.size().x;
            if x + w + if group.is_some() { pad } else { 0.0 } > x1 {
                break;
            }
            let item = Rect::from_min_size(pos2(x - 4.0 * s, rect.top() + 3.0 * s), vec2(w + 8.0 * s, rect.height() - 6.0 * s));
            fit = i + 1;
            if dry {
                end = x + w;
                x += w + 14.0 * s;
                continue;
            }
            #[cfg(test)]
            drawn(ui, [kg.text().to_string()], command.map(|c| (item, c)));
            let sense = if command.is_some() { Sense::click() } else { Sense::hover() };
            let r = ui.interact(item, egui::Id::unique(("status-hint", salt, i)), sense);
            if r.hovered() && command.is_some() {
                p.rect_filled(item, 4.0 * s, c.hover);
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            let cap = Rect::from_min_size(pos2(x, rect.center().y - 8.5 * s), vec2(cap_w, 17.0 * s));
            p.rect(cap, 4.0 * s, c.background, Stroke::new(1.0, c.border), StrokeKind::Inside);
            p.galley(cap.center() - kg.size() / 2.0, kg, c.text_muted);
            p.galley(pos2(cap.right() + 5.0 * s, rect.center().y - wg.size().y / 2.0), wg, c.text_subtle);
            if r.clicked() {
                picked = command;
            }
            end = x + w;
            x += w + 14.0 * s;
        }
        close(&mut group, end);
        (picked, fit)
    }

    /// The tree's (or Source Control's) keys under it: the most useful that
    /// fit, then, when some don't, a "?" that lists them all on hover.
    fn tree_strip(&self, ui: &egui::Ui, rect: Rect, x0: f32, x1: f32) -> Option<Command> {
        let pt = self.paint();
        let (c, s) = (&pt.c, pt.s);
        let hints = self.tree_hints();
        let (_, fit) = self.hints_strip_fit(ui, rect, x0, x1, hints.clone(), "tree", true);
        if fit >= hints.len() {
            return self.hints_strip(ui, rect, x0, x1, hints, "tree");
        }
        let more_w = 22.0 * s;
        let (_, fit) = self.hints_strip_fit(ui, rect, x0, x1 - more_w - 6.0 * s, hints.clone(), "tree", true);
        let picked = self.hints_strip(ui, rect, x0, x1 - more_w - 6.0 * s, hints.get(..fit).unwrap_or_default().to_vec(), "tree");
        let cap = Rect::from_center_size(pos2(x1 - more_w / 2.0, rect.center().y), vec2(more_w - 4.0 * s, 17.0 * s));
        let resp = ui.interact(cap.expand(3.0 * s), egui::Id::unique("tree-keys-more"), Sense::hover());
        let p = ui.painter();
        p.rect(cap, 4.0 * s, if resp.hovered() { c.hover } else { c.background }, Stroke::new(1.0, c.border), StrokeKind::Inside);
        p.text(cap.center(), Align2::CENTER_CENTER, "?", fonts::keycap(10.5 * s), if resp.hovered() { c.text } else { c.text_muted });
        resp.on_hover_ui(|ui| {
            for (keys, what, _) in hints.iter().filter(|h| !h.0.is_empty()) {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(keys).font(fonts::keycap(11.0 * s)).color(c.text_muted));
                    ui.label(egui::RichText::new(*what).font(pt.font(12.0, Weight::Regular)).color(c.text));
                });
            }
        });
        picked
    }

    /// The app icon as a texture (decoded once), mipmapped so the 1024px
    /// image stays crisp when drawn small. `None` if it can't be decoded.
    fn app_icon_texture(&mut self, ctx: &egui::Context) -> Option<egui::TextureId> {
        if let Some((_, t)) = self.app_icon.iter().find(|(c, _)| c == ctx) {
            return Some(t.id());
        }
        {
            let icon = eframe::icon_data::from_png_bytes(crate::ICON).ok()?;
            let image = egui::ColorImage::from_rgba_unmultiplied(
                [icon.width as usize, icon.height as usize],
                &icon.rgba,
            );
            let options = egui::TextureOptions {
                mipmap_mode: Some(egui::TextureFilter::Linear),
                ..egui::TextureOptions::LINEAR
            };
            let texture = ctx.load_texture("app-icon", image, options);
            let id = texture.id();
            self.app_icon.push((ctx.clone(), texture));
            Some(id)
        }
    }

    /// The start screen: brand (or the open project) and a card of actions
    /// that works with the mouse and the keyboard (↑/↓, Enter). Returns the
    /// command to run, if one was chosen.
    /// A folder open, no file: a quiet page, the folder and the keys for
    /// what usually comes next (the launcher card is for no folder).
    fn project_home(&mut self, ui: &mut egui::Ui) -> Option<Command> {
        let project = self.project.as_ref()?;
        let pt = self.paint();
        let (c, s) = (&pt.c, pt.s);
        // One row, like every other row of keys, with only what no other
        // row shows (the status bar has the tree, the terminal, every
        // command and every shortcut; the tree's search box, Go to File).
        // Grouped like every row of keys: searching, then the folder.
        let actions = [
            (None, icon::SEARCH, true),
            (Some(Command::GoToFile), "find file by name", !self.sidebar_shown()),
            (Some(Command::SearchInFiles), "search all files", true),
            (None, icon::FOLDER, true),
            (Some(Command::CloseFolder), "close folder", true),
        ];
        let row: Vec<(Option<Command>, Hint)> = actions
            .into_iter()
            .filter(|(_, _, shown)| *shown)
            .filter_map(|(c, what, _)| match c {
                Some(c) => Some((Some(c), (vec![self.shortcut(c)?], what))),
                None => Some((None, (Vec::new(), what))),
            })
            .collect();
        let area = ui.max_rect();
        let p = ui.painter().clone();
        let layout = |text: String, font: FontId, color: Color32| {
            ui.fonts_mut(|f| f.layout_no_wrap(text, font, color))
        };
        let name = layout(
            project.name.clone(),
            pt.font(22.0, Weight::SemiBold),
            c.text_muted,
        );
        let path_font = pt.font(12.5, Weight::Regular);
        let room = area.width() - 32.0 * s;
        let path = elide_start(&tilde(&project.root.to_string_lossy()), |t| {
            layout(t.to_string(), path_font.clone(), c.text_subtle).size().x <= room
        });
        let path = layout(path, path_font.clone(), c.text_subtle);
        let row_h = 26.0 * s;
        let total = name.size().y + 6.0 * s + path.size().y + 24.0 * s + row_h;
        let cx = area.center().x;
        let mut y = (area.center().y - total / 2.0).max(area.top() + 16.0);
        p.galley(
            pos2(cx - name.size().x / 2.0, y),
            name.clone(),
            c.text_muted,
        );
        y += name.size().y + 6.0 * s;
        p.galley(
            pos2(cx - path.size().x / 2.0, y),
            path.clone(),
            c.text_subtle,
        );
        y += path.size().y + 24.0 * s;
        // Each hint is clickable, like the status bar's: where it is, from
        // the width of the row up to it.
        let mut hints: Vec<Hint> = row.iter().map(|(_, h)| h.clone()).collect();
        let upto = |hints: &[Hint], n: usize| pt.key_hints(ui, None, hints.get(..n).unwrap_or(hints), 12.0, Pos2::ZERO);
        // As many as fit (a phone), like every row of keys.
        let fit = (0..=hints.len()).rev().find(|&n| upto(&hints, n) <= room).unwrap_or(0);
        hints.truncate(fit);
        let upto = |n: usize| upto(&hints, n);
        let x0 = cx - upto(hints.len()) / 2.0;
        let mut chosen = None;
        for (i, (command, hint)) in row.iter().enumerate().take(hints.len()) {
            let Some(command) = command else { continue };
            let hit = Rect::from_x_y_ranges(x0 + upto(i)..=x0 + upto(i + 1), y..=y + row_h);
            let resp = ui.interact(hit, ui.scope_id().with(("home", hint.1)), Sense::click());
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if resp.clicked() {
                chosen = Some(*command);
            }
        }
        pt.key_hints(ui, Some(&p), &hints, 12.0, pos2(x0, y + row_h / 2.0));
        chosen
    }

    fn welcome(&mut self, ui: &mut egui::Ui) -> Option<Command> {
        if self.project.is_some() {
            return self.project_home(ui);
        }
        // (Every command and every shortcut are in the status bar.)
        // Installing `rox` too, until it is.
        let rox = (!self.rox_installed).then_some(Command::InstallRox);
        let actions: &[Command] = &[Command::OpenFolder, Command::NewTerminal, Command::Settings]
            .into_iter()
            .chain(rox)
            .chain([Command::Quit])
            .collect::<Vec<_>>();
        let pt = self.paint();
        let (c, s) = (&pt.c, pt.s);
        let area = ui.max_rect();
        let mark = 56.0 * s;
        let row_h = 40.0 * s;
        let pad = 6.0 * s;
        let card_h = row_h * actions.len() as f32 + pad * 2.0;
        // The folders opened last, under the actions: as many as the window
        // has room for, up to five.
        let recent = self
            .welcome_recent
            .get_or_insert_with(|| {
                crate::recent::list()
                    .into_iter()
                    .take(5)
                    .map(|(d, at)| {
                        let branch = crate::git::branch_of(&d);
                        (d, at, branch)
                    })
                    .collect()
            })
            .clone();
        let fixed = mark + 14.0 * s + 18.0 * s + 36.0 * s + card_h + 20.0 * s + 16.0 * s + 32.0;
        // The RECENT line: its label and keys, with room above the card.
        let head_h = 34.0 * s;
        let recent_head = 20.0 * s + head_h + pad * 2.0;
        let fits = ((area.height() - fixed - recent_head) / row_h).floor().max(0.0) as usize;
        let recent = recent.get(..fits.min(recent.len())).unwrap_or_default();
        let recent_h = if recent.is_empty() { 0.0 } else { recent_head + row_h * recent.len() as f32 };
        let n = actions.len() + recent.len();
        // Keys are the welcome card's only while nothing else has them (the
        // palette, a prompt, or a focused terminal below it).
        let keyboard = self.palette.is_none() && !self.modal_open() && self.focus == Focus::Editor;
        // Used up, not just read: ↵ here opens a list (Recent Folders) that
        // would otherwise take the same ↵ as "open the first one".
        // On a recent folder, space or ⇥ / ⇧⇥ tick it (and move on) to open
        // several at once, as in Open….
        let on_recent = self.welcome_selected >= actions.len();
        // Esc lets go of the ticked ones.
        if keyboard && !self.welcome_ticked.is_empty() && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.welcome_ticked.clear();
        }
        let (down, up, enter, tick, tab, back) = if keyboard {
            ui.input_mut(|i| {
                let space = on_recent && i.consume_key(Modifiers::NONE, Key::Space);
                let tab = on_recent && i.consume_key(Modifiers::NONE, Key::Tab);
                let back = on_recent && i.consume_key(Modifiers::SHIFT, Key::Tab);
                let mut k = |key| i.consume_key(Modifiers::NONE, key);
                (k(Key::ArrowDown), k(Key::ArrowUp), k(Key::Enter), space || tab || back, tab, back)
            })
        } else {
            (false, false, false, false, false, false)
        };
        // Only folders still listed stay ticked.
        self.welcome_ticked.retain(|d| recent.iter().any(|(r, ..)| r == d));
        if tick && let Some((d, ..)) = recent.get(self.welcome_selected.wrapping_sub(actions.len())) {
            toggle(&mut self.welcome_ticked, d);
        }
        if down || tab {
            self.welcome_selected = (self.welcome_selected + 1) % n;
        }
        if up || back {
            self.welcome_selected = (self.welcome_selected + n - 1) % n;
        }
        self.welcome_selected %= n;
        let mut chosen = enter.then(|| actions.get(self.welcome_selected).copied()).flatten();
        let mut open = enter
            .then(|| recent.get(self.welcome_selected.wrapping_sub(actions.len())))
            .flatten()
            .map(|(d, ..)| d.clone());

        let card_w = (440.0 * s).min(area.width() - 32.0);

        let (title, subtitle, tile_icon): (String, String, _) = (
            "Roxaruu".into(),
            "Your code and all its terminals, in one window.".into(),
            icon::TERMINAL,
        );
        let layout = |text: String, font: FontId, color: Color32| {
            ui.fonts_mut(|f| f.layout_no_wrap(text, font, color))
        };
        let wordmark = layout(title, pt.font(30.0, Weight::SemiBold), c.text);
        let tagline = layout(subtitle, pt.font(14.0, Weight::Regular), c.text_muted);
        let config_part = format!("{}  themes, fonts and keys live in ~/.config/roxaruu   ·   ", icon::GEAR);
        // Where the version starts: from there a click is About Roxaruu.
        let version_at = config_part.chars().count();
        let footer_text = format!("{config_part}v{}", crate::VERSION);
        // Wraps (centred) where it's too long for the window, as on a phone.
        let mut job = LayoutJob::simple(
            footer_text,
            pt.font(12.0, Weight::Regular),
            c.text_subtle,
            area.width() - 32.0 * s,
        );
        job.halign = egui::Align::Center;
        let footer = ui.fonts_mut(|f| f.layout_job(job));

        let total = mark
            + 14.0 * s
            + tagline.size().y
            + 36.0 * s
            + card_h
            + recent_h
            + 20.0 * s
            + footer.size().y;
        let cx = area.center().x;
        let mut y = (area.center().y - total / 2.0).max(area.top() + 16.0);
        let p = ui.painter().clone();

        // Brand: an accent tile, then the wordmark.
        let gap = 14.0 * s;
        let tile = Rect::from_min_size(
            pos2(cx - (mark + gap + wordmark.size().x) / 2.0, y),
            vec2(mark, mark),
        );
        match self.app_icon_texture(ui.ctx()) {
            // The icon's art fills 824 of its 1024 pixels (Apple's grid,
            // with room for the shadow): scale so the art is `mark` wide.
            Some(id) => {
                let full = Rect::from_center_size(tile.center(), tile.size() * (1024.0 / 824.0));
                let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
                p.image(id, full, uv, Color32::WHITE);
            }
            None => {
                p.rect_filled(tile, 12.0 * s, c.accent);
                p.text(
                    tile.center(),
                    Align2::CENTER_CENTER,
                    tile_icon,
                    pt.font(22.0, Weight::Regular),
                    c.accent_text,
                );
            }
        }
        p.galley(
            pos2(
                tile.right() + gap,
                tile.center().y - wordmark.size().y / 2.0,
            ),
            wordmark,
            c.text,
        );
        y += mark + 14.0 * s;
        p.galley(
            pos2(cx - tagline.size().x / 2.0, y),
            tagline.clone(),
            c.text_muted,
        );
        y += tagline.size().y + 36.0 * s;

        let card = Rect::from_min_size(pos2(cx - card_w / 2.0, y), vec2(card_w, card_h));
        p.rect(
            card,
            12.0 * s,
            c.elevated,
            Stroke::new(1.0, c.border),
            StrokeKind::Inside,
        );
        for (i, command) in actions.iter().enumerate() {
            let row = Rect::from_min_size(
                pos2(card.left() + pad, card.top() + pad + row_h * i as f32),
                vec2(card_w - pad * 2.0, row_h),
            );
            let resp = ui.interact(row, ui.scope_id().with(("welcome", i)), Sense::click());
            if resp.hovered() && keyboard {
                self.welcome_selected = i;
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if resp.clicked() {
                chosen = Some(*command);
            }
            let t = ui
                .ctx()
                .animate_bool_with_time(resp.id, self.welcome_selected == i, 0.12);
            let caps = self
                .config
                .keymap
                .combo_for(*command)
                .map(|k| k.caps())
                .unwrap_or_default();
            let title = crate::keymap::COMMANDS
                .iter()
                .find(|ci| ci.command == *command)
                .map_or("", |ci| ci.title);
            pt.row(
                ui,
                &p,
                row,
                t,
                (icon::for_command(*command), None),
                pt.label(title, &[], c.text),
                "",
                &caps,
                &[],
                0.0,
            );
        }
        y += card_h;

        if !recent.is_empty() {
            y += 20.0 * s;
            p.text(
                pos2(cx - card_w / 2.0 + 4.0 * s, y + 13.0 * s),
                Align2::LEFT_CENTER,
                "RECENT",
                pt.font(11.0, Weight::SemiBold),
                c.text_subtle,
            );
            // Its keys, on its own line, while the keyboard's on it.
            if keyboard && on_recent && recent.len() > 1 {
                let many = self.welcome_ticked.len();
                let open_what = if many > 0 { "open selected" } else { "open" };
                let mut hints: Vec<Hint> = vec![(vec!["↵".into()], open_what), (vec!["space".into(), "⇥".into()], "select several")];
                if many > 0 {
                    hints.push((vec!["esc".into()], "deselect all"));
                }
                let w = pt.key_hints(ui, None, &hints, 10.5, Pos2::ZERO);
                pt.key_hints(ui, Some(&p), &hints, 10.5, pos2(cx + card_w / 2.0 - 4.0 * s - w, y + 13.0 * s));
            }
            y += head_h;
            let card = Rect::from_min_size(
                pos2(cx - card_w / 2.0, y),
                vec2(card_w, row_h * recent.len() as f32 + pad * 2.0),
            );
            p.rect(card, 12.0 * s, c.elevated, Stroke::new(1.0, c.border), StrokeKind::Inside);
            let now = crate::update::now();
            let number: Vec<String> = (1..=recent.len()).map(|n| n.to_string()).collect();
            for (k, (dir, at, branch)) in recent.iter().enumerate() {
                let i = actions.len() + k;
                let row = Rect::from_min_size(
                    pos2(card.left() + pad, card.top() + pad + row_h * k as f32),
                    vec2(card_w - pad * 2.0, row_h),
                );
                let resp = ui.interact(row, ui.scope_id().with(("welcome", i)), Sense::click());
                // A checkbox on the right, under the pointer (and on every
                // row once one's ticked): click it to pick several.
                let ticked = self.welcome_ticked.contains(dir);
                let boxed = ui.rect_contains_pointer(row) || !self.welcome_ticked.is_empty();
                let check = boxed.then(|| {
                    let r = pt.checkbox_rect(row).expand(6.0 * s);
                    ui.interact(r, ui.scope_id().with(("welcome-check", i)), Sense::click())
                        .on_hover_text(if ticked { "Deselect" } else { "Select, to open several at once" })
                });
                if (resp.hovered() || check.as_ref().is_some_and(|c| c.hovered())) && keyboard {
                    self.welcome_selected = i;
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if check.as_ref().is_some_and(|c| c.clicked()) {
                    toggle(&mut self.welcome_ticked, dir);
                }
                if resp.clicked() {
                    // ⌘-click ticks one, ⇧-click every one from the last
                    // ticked; a plain click opens (the ticked ones, if any).
                    let m = ui.input(|i| i.modifiers);
                    if m.shift {
                        let from = self.welcome_ticked.last().and_then(|l| recent.iter().position(|(r, ..)| r == l)).unwrap_or(k);
                        for (r, ..) in recent.get(from.min(k)..=from.max(k)).unwrap_or_default() {
                            if !self.welcome_ticked.contains(r) {
                                self.welcome_ticked.push(r.clone());
                            }
                        }
                    } else if m.command {
                        toggle(&mut self.welcome_ticked, dir);
                    } else {
                        open = Some(dir.clone());
                    }
                }
                let t = ui.ctx().animate_bool_with_time(resp.id, self.welcome_selected == i, 0.12);
                // Its branch, when you were last in it, then where it is
                // (the part a narrow card cuts).
                let mut detail: Vec<String> = branch.iter().cloned().collect();
                if *at > 0 {
                    detail.push(crate::recent::ago(now.saturating_sub(*at)));
                }
                detail.push(crate::ui::tilde(&dir.parent().unwrap_or(dir).to_string_lossy()));
                let name = crate::app::display_name(dir);
                resp.on_hover_text(crate::ui::tilde(&dir.to_string_lossy()));
                pt.check_row(
                    ui,
                    &p,
                    row,
                    t,
                    // Ticked: its place in the order they open in.
                    match self.welcome_ticked.iter().position(|d| d == dir) {
                        Some(n) => (number.get(n).map_or("•", String::as_str), Some(c.accent)),
                        None => (icon::FOLDER, None),
                    },
                    pt.label(&name, &[], c.text),
                    &detail.join("  ·  "),
                    &[],
                    boxed,
                );
                if let Some(check) = &check {
                    pt.checkbox(&p, row, self.welcome_ticked.contains(dir), check.hovered());
                    check.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, self.welcome_ticked.contains(dir), format!("Select {name}")));
                }
            }
            y += card.height();
        }
        y += 20.0 * s;

        let footer_at = pos2(cx, y);
        let footer_rect = footer.rect.translate(footer_at.to_vec2());
        let resp = ui.interact(
            footer_rect,
            ui.scope_id().with("welcome-footer"),
            Sense::click(),
        );
        #[cfg(test)]
        {
            let v = footer.pos_from_cursor(egui::text::CCursor::new(version_at)).translate(footer_at.to_vec2());
            drawn(ui, [], Some((Rect::from_min_size(v.min, vec2(8.0 * s, v.height())), Command::About)));
        }
        // The version opens About Roxaruu; the rest, the config folder.
        let on_version = resp
            .hover_pos()
            .is_some_and(|at| footer.cursor_from_pos(at - footer_at).index >= egui::text::CharIndex(version_at));
        let (command, tip) = if on_version {
            (Command::About, "About Roxaruu")
        } else {
            (Command::OpenConfigFolder, "Open Config Folder")
        };
        if let Some(dir) = open.take() {
            let ctx = ui.ctx().clone();
            let dirs = match std::mem::take(&mut self.welcome_ticked) {
                ticked if ticked.is_empty() => vec![dir],
                ticked => ticked,
            };
            self.open_folders(dirs, &ctx);
        }
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let keys = self.shortcut(command).map(|k| format!("  {k}")).unwrap_or_default();
        if resp.clone().on_hover_text(format!("{tip}{keys}")).clicked() {
            chosen = Some(command);
        }
        p.galley(
            footer_at,
            footer,
            if resp.hovered() {
                c.text_muted
            } else {
                c.text_subtle
            },
        );

        chosen
    }

    /// One tab's editor, filling `ui`: gutter, highlighted text, find
    /// matches, selections and carets, with typing (when `keyboard`) and the
    /// mouse. Lines are laid out as screen rows — a whole line each, or its
    /// wrapped pieces with word wrap on — and only visible rows are built, so
    /// a 100k-line file costs the same per frame as a 10-line one. Returns
    /// whether it was clicked (so split view can focus it).
    fn editor_tile(&mut self, ui: &mut egui::Ui, i: usize, keyboard: bool) -> bool {
        self.load_tab(i); // shown now, so read now
        if self.tabs.get(i).is_some_and(|t| t.huge.is_some()) {
            return self.huge_tile(ui, i, keyboard);
        }
        let c = self.config.theme.colors.clone();
        let size = self.config.settings.code_font_size;
        let font = FontId::monospace(size);
        let row_h = (size * 1.6).round();
        let char_w = ui.fonts_mut(|f| f.glyph_width(&font, '0'));
        let view = ui.available_size();
        let page = ((view.y / row_h) as usize).saturating_sub(2).max(1);
        let now = ui.input(|inp| inp.time);
        let wrap = self.config.settings.word_wrap;
        let v = self.remote_pass;
        // The right-click menu, made before the tab is borrowed for drawing.
        let menu = self.editor_menu();
        let keys: Vec<(Command, String)> = menu
            .iter()
            .flat_map(|(_, g)| g.iter().filter(|e| e.2).filter_map(|e| Some((e.0, self.shortcut(e.0)?))))
            .collect();
        let Some(tab) = self.tabs.get_mut(i) else {
            return false;
        };

        if keyboard {
            let events = ui.input(|inp| inp.events.clone());
            if events.iter().any(|e| {
                // Pressing ⇧ (to ⇧-click after scrolling away) isn't typing:
                // it mustn't jump back to the caret.
                matches!(e, egui::Event::Key { pressed: true, key, .. } if !crate::keymap::is_modifier(*key))
                    || matches!(e, egui::Event::Text(_) | egui::Event::Paste(_))
            }) {
                tab.input(&events, page);
                tab.reveal = true;
                tab.caret_epoch = now;
            }
        }
        tab.refresh(Some(ui.ctx()));
        // A reveal is for every view; each takes it when it next draws.
        if std::mem::take(&mut tab.reveal) {
            tab.reveal_in = [true; 2];
        }

        let digits = tab.buf.line_count().to_string().len().max(3);
        let gutter = digits as f32 * char_w + 36.0;
        let text_x = gutter + 8.0;
        // Screen rows: (line, first char column, end char column). A big
        // file lays out only the lines near the view (or the caret, about
        // to be revealed); `shift` keeps the view still when that moves.
        let wrap_cols = ((view.x - text_x - 24.0) / char_w).floor().max(20.0) as usize;
        let (rows, shift) = if wrap {
            let crow = tab.buf.cursor_row();
            let near = if *side(&mut tab.reveal_in, v) { crow..crow + 1 } else { tab.view.clone() };
            let (layout, shift) = tab.wrap_layout(wrap_cols, near);
            (layout.clone(), shift)
        } else {
            Default::default()
        };
        let n_rows = if wrap {
            rows.len()
        } else {
            tab.buf.line_count()
        };
        let row_at = |r: usize| if wrap { rows.row(r) } else { (r, 0, usize::MAX) };
        let content_w = if wrap {
            view.x
        } else {
            text_x + tab.max_cols as f32 * char_w + 64.0
        };

        let b = &tab.buf;
        let line_text = |l: usize| {
            let s = b.rope.line(l).to_string();
            s.trim_end_matches(['\n', '\r']).to_string()
        };
        // A diff: its lines numbered as in the file, added and removed tinted.
        let diff_lines = tab.diff.as_ref().map(|d| &d.lines);
        let crow = b.cursor_row();
        let ccol_char = b.cursor_col();
        // The screen row the caret is on.
        let caret_row = if wrap {
            rows.row_of(crow, ccol_char)
        } else {
            crow
        };
        let caret_x = {
            let (_, s0, _) = row_at(caret_row);
            let line = line_text(crow);
            let seg: String = line.chars().skip(s0).collect();
            text_x + char_to_col(&seg, ccol_char.saturating_sub(s0)) as f32 * char_w
        };

        // Keep the caret in view after keyboard edits and moves.
        let mut area = if wrap {
            egui::ScrollArea::vertical()
        } else {
            egui::ScrollArea::both()
        }
        .id_salt(("editor", tab.path().cloned(), wrap))
        .auto_shrink(false)
        .scroll_source(
            egui::scroll_area::ScrollSource::MOUSE_WHEEL
                | egui::scroll_area::ScrollSource::SCROLL_BAR,
        );
        if std::mem::take(side(&mut tab.restore_in, v)) {
            area = area.vertical_scroll_offset(side(&mut tab.scroll, v).y.max(0.0));
            if !wrap {
                area = area.horizontal_scroll_offset(side(&mut tab.scroll, v).x.max(0.0));
            }
        }
        let revealing = std::mem::take(side(&mut tab.reveal_in, v));
        if revealing {
            let (top, bottom) = (caret_row as f32 * row_h, (caret_row + 1) as f32 * row_h);
            let mut y = side(&mut tab.scroll, v).y;
            if top < y {
                y = top;
            } else if bottom > y + view.y - row_h {
                y = bottom - view.y + row_h;
            }
            area = area.vertical_scroll_offset(y.max(0.0));
            if !wrap {
                let mut x = side(&mut tab.scroll, v).x;
                if caret_x - text_x - 4.0 * char_w < x {
                    x = (caret_x - text_x - 4.0 * char_w).max(0.0);
                } else if caret_x + 4.0 * char_w > x + view.x {
                    x = caret_x + 4.0 * char_w - view.x;
                }
                area = area.horizontal_scroll_offset(x.max(0.0));
            }
        }

        if shift != 0 && !revealing {
            area = area.vertical_scroll_offset((side(&mut tab.scroll, v).y + shift as f32 * row_h).max(0.0));
        }

        // Caret: solid while typing, then blinking; none while the keyboard is elsewhere.
        let focused = ui.input(|inp| inp.viewport().focused.unwrap_or(true));
        let since = now - tab.caret_epoch;
        let caret_on = keyboard && (!focused || since < 0.5 || ((since / 0.53) as i64) % 2 == 0);
        if focused && keyboard {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_secs_f64(0.53 - since % 0.53));
        }

        let found: &[(usize, usize)] = match &self.find {
            Some(f) if !f.query.is_empty() && self.active == Some(i) => &f.matches,
            _ => &[],
        };
        let show_current_line = self.config.settings.current_line && b.selection().is_none();
        let show_guides = self.config.settings.indent_guides;
        let unit = b.indent_unit().max(1);
        let sel = b.selection();
        let extra: Vec<(usize, (usize, usize))> = b
            .extra_carets()
            .iter()
            .map(|k| (k.cursor, k.bounds()))
            .collect();
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        // Scroll past the end by half a screen, so the last line can sit
        // clear of the bottom edge (and of a horizontal scrollbar).
        let tail = ((view.y / row_h) as usize / 2).max(2);
        let mut shown = 0..0;
        let out = area.show_rows(ui, row_h, n_rows + tail, |ui, visible| {
            ui.set_min_width(content_w);
            let last = visible.end.min(n_rows);
            if visible.start < last {
                shown = row_at(visible.start).0..row_at(last - 1).0 + 1;
            }
            for r in visible {
                if r >= n_rows {
                    ui.allocate_exact_size(vec2(1.0, row_h), Sense::hover());
                    continue;
                }
                let (l, seg_start, seg_end) = row_at(r);
                let (rect, _) = ui.allocate_exact_size(
                    vec2(content_w.max(ui.available_width()), row_h),
                    Sense::hover(),
                );
                let p = ui.painter();
                let y = rect.center().y;
                let tx = rect.left() + text_x;
                let full = line_text(l);
                let full_len = full.chars().count();
                let (s0, e0) = (seg_start.min(full_len), seg_end.min(full_len));
                let last_piece = e0 >= full_len;
                // This row's slice of the line, as chars and as a byte range.
                let byte = |ch: usize| full.char_indices().nth(ch).map_or(full.len(), |(b, _)| b);
                let (b0, b1) = (byte(s0), byte(e0));
                let line = &full[b0..b1];
                let line_start = b.rope.line_to_char(l);
                let start = line_start + s0;
                let len = e0 - s0;

                if s0 == 0 {
                    let num_color = if l == crow {
                        c.text_muted
                    } else {
                        c.text_subtle
                    };
                    let number = match diff_lines {
                        Some(d) => d.get(l).copied().flatten().map(|n| (n + 1).to_string()).unwrap_or_default(),
                        None => (l + 1).to_string(),
                    };
                    p.text(
                        pos2(rect.left() + gutter - 16.0, y),
                        Align2::RIGHT_CENTER,
                        number,
                        font.clone(),
                        num_color,
                    );
                }
                if diff_lines.is_some() {
                    let tint = match full.as_bytes().first() {
                        _ if full.starts_with("+++ ") || full.starts_with("--- ") => None,
                        Some(b'+') => Some(c.ansi_2.gamma_multiply(0.16)),
                        Some(b'-') => Some(c.ansi_1.gamma_multiply(0.16)),
                        _ if full.starts_with("@@") => Some(c.accent.gamma_multiply(0.08)),
                        _ => None,
                    };
                    if let Some(tint) = tint {
                        p.rect_filled(rect, 0.0, tint);
                    }
                }
                if l == crow && show_current_line {
                    p.rect_filled(rect, 0.0, c.line_highlight);
                }
                if show_guides && s0 == 0 {
                    let level = guide_cols(b, l);
                    let mut col = unit;
                    while col < level {
                        let x = (tx + col as f32 * char_w).round() + 0.5;
                        p.vline(x, rect.y_range(), Stroke::new(1.0, c.indent_guide));
                        col += unit;
                    }
                }

                // Find matches on this row (they're sorted: skip to the first).
                let first = found.partition_point(|m| m.1 <= start);
                for &(a, e) in found.iter().skip(first).take_while(|m| m.0 <= start + len) {
                    let x0 = tx + char_to_col(line, a.max(start) - start) as f32 * char_w;
                    let x1 = tx + char_to_col(line, e.min(start + len) - start) as f32 * char_w;
                    let r =
                        Rect::from_x_y_ranges(x0..=x1.max(x0 + 2.0), rect.y_range().shrink(2.0));
                    p.rect(
                        r,
                        3.0,
                        c.accent.gamma_multiply(0.14),
                        Stroke::new(1.0, c.accent.gamma_multiply(0.45)),
                        StrokeKind::Inside,
                    );
                }

                // Selections (primary and extra carets) on this row.
                let ranges = sel
                    .into_iter()
                    .chain(extra.iter().map(|e| e.1).filter(|(a, e)| a != e));
                for (a, e) in ranges {
                    if e < start || a > start + len {
                        continue;
                    }
                    let (sa, se) = (
                        a.max(start) - start,
                        (e.min(start + len + 1) - start).min(len),
                    );
                    let x0 = tx + char_to_col(line, sa) as f32 * char_w;
                    // A selected line break shows as a little extra width.
                    let nl = if last_piece && e > start + len {
                        char_w * 0.6
                    } else {
                        0.0
                    };
                    let x1 = tx + char_to_col(line, se) as f32 * char_w + nl;
                    if x1 > x0 {
                        p.rect_filled(
                            Rect::from_x_y_ranges(x0..=x1, rect.y_range()),
                            3.0,
                            c.accent.gamma_multiply(0.28),
                        );
                    }
                }

                // Text, coloured by the (possibly a moment stale) highlight.
                let job = line_job(&full, (b0, b1), tab.line_spans(l), &font, &c);
                let g = ui.fonts_mut(|f| f.layout_job(job));
                p.galley(pos2(tx, y - g.size().y / 2.0), g, c.text);

                // Carets. One at the end of a wrapped piece belongs to the next row.
                if caret_on {
                    let carets = std::iter::once(b.cursor).chain(extra.iter().map(|e| e.0));
                    for pos in carets.filter(|&pos| {
                        pos >= start && (pos < start + len || (pos == start + len && last_piece))
                    }) {
                        let x = tx + char_to_col(line, pos - start) as f32 * char_w;
                        let h = row_h * 0.72;
                        p.rect_filled(
                            Rect::from_min_size(pos2(x - 1.0, y - h / 2.0), vec2(2.0, h)),
                            1.0,
                            c.accent,
                        );
                    }
                }
            }
        });
        *side(&mut tab.scroll, v) = out.state.clamped_offset();
        tab.view = shown;

        // Mouse: click places the caret, drag selects, Shift+click extends,
        // double-click selects a word, triple-click a line.
        let viewport = out.inner_rect;
        let resp = ui.interact(
            viewport,
            ui.scope_id().with(("editor-mouse", i)),
            Sense::click_and_drag(),
        );
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::Text);
        }
        // Right-click: what you can do here, each with its key.
        let key = |c: Command| keys.iter().find(|k| k.0 == c).map(|k| k.1.clone());
        resp.context_menu(|ui| {
            if let Some(c) = sectioned_menu(ui, &menu, &key) {
                self.editor_pick = Some(c);
            }
        });
        // A right-click makes this the tab (and the editor) its menu acts on.
        if resp.secondary_clicked() {
            return true;
        }
        let Some(ptr) = ui.input(|inp| inp.pointer.interact_pos()) else {
            return false;
        };
        let pressed = resp.hovered() && ui.input(|inp| inp.pointer.primary_pressed());
        let dragging = resp.dragged_by(egui::PointerButton::Primary);
        if !(pressed || dragging || resp.double_clicked() || resp.triple_clicked()) {
            return false;
        }
        let r = (((ptr.y - viewport.top() + side(&mut tab.scroll, v).y) / row_h)
            .floor()
            .max(0.0) as usize)
            .min(n_rows.saturating_sub(1));
        let (l, s0, e0) = row_at(r);
        let b = &mut tab.buf;
        let full = {
            let s = b
                .rope
                .line(l.min(b.line_count().saturating_sub(1)))
                .to_string();
            s.trim_end_matches(['\n', '\r']).to_string()
        };
        let piece: String = full.chars().skip(s0).take(e0.saturating_sub(s0)).collect();
        let col = (ptr.x - viewport.left() + side(&mut tab.scroll, v).x - text_x) / char_w;
        let idx = b.rope.line_to_char(l) + s0 + col_to_char(&piece, col.max(0.0));
        let shift = ui.input(|inp| inp.modifiers.shift);
        if resp.triple_clicked() {
            b.select_line_at(idx);
        } else if resp.double_clicked() {
            b.select_word_at(idx);
        } else if pressed {
            b.clear_extra_carets();
            if shift {
                b.begin_selection();
                tab.drag_from = None;
            } else {
                b.clear_selection();
                tab.drag_from = Some(idx); // a drag selects from here
            }
            b.cursor = idx;
        } else if dragging {
            if let Some(from) = tab.drag_from {
                b.anchor = Some(from);
            }
            b.cursor = idx;
            // Dragging past an edge scrolls toward it.
            if !viewport.contains(ptr) {
                tab.reveal = true;
            }
        }
        let b = &mut tab.buf;
        b.goal_col = b.cursor_col();
        tab.caret_epoch = now;
        pressed
    }

    /// A file too big to hold (`crate::huge`), drawn straight from disk:
    /// only the lines on screen are read. Read-only: the arrows and page
    /// keys move a line caret, ←/→ scroll sideways, and a note says which
    /// key loads it whole for editing.
    fn huge_tile(&mut self, ui: &mut egui::Ui, i: usize, keyboard: bool) -> bool {
        let pt = self.paint();
        let c = &pt.c;
        let size = self.config.settings.code_font_size;
        let font = FontId::monospace(size);
        let row_h = (size * 1.6).round();
        let char_w = ui.fonts_mut(|f| f.glyph_width(&font, '0'));
        let rect = ui.available_rect_before_wrap();
        let rows = ((rect.height() / row_h) as usize).max(1);
        let show_current_line = self.config.settings.current_line;
        let note = "Read-only: too big to edit here";
        let query = match &self.find {
            Some(f) if !f.query.is_empty() && self.active == Some(i) => {
                let fold = |s: &str| if f.case { s.to_string() } else { s.to_ascii_lowercase() };
                Some((fold(&f.query), f.case))
            }
            _ => None,
        };
        let Some(tab) = self.tabs.get_mut(i) else {
            return false;
        };
        let lang = tab.buf.lang;
        let Some(h) = tab.huge.as_mut() else {
            return false;
        };
        let n = h.lines();
        let last = n.saturating_sub(1);
        let max_top = n.saturating_sub(rows / 2);

        if keyboard {
            let page = rows.saturating_sub(2).max(1);
            let events = ui.input(|inp| inp.events.clone());
            for e in &events {
                let egui::Event::Key { key, pressed: true, modifiers: m, .. } = e else {
                    continue;
                };
                let cmd = m.ctrl || m.mac_cmd;
                match key {
                    Key::ArrowUp | Key::Home if cmd => h.cursor = 0,
                    Key::ArrowDown | Key::End if cmd => h.cursor = last,
                    Key::ArrowUp => h.cursor = h.cursor.saturating_sub(1),
                    Key::ArrowDown => h.cursor = (h.cursor + 1).min(last),
                    Key::PageUp => h.cursor = h.cursor.saturating_sub(page),
                    Key::PageDown => h.cursor = (h.cursor + page).min(last),
                    Key::ArrowLeft => h.col = h.col.saturating_sub(4),
                    Key::ArrowRight => h.col = (h.col + 4).min(h.index.longest),
                    Key::Home => h.col = 0,
                    _ => continue,
                }
                if matches!(key, Key::ArrowUp | Key::ArrowDown | Key::PageUp | Key::PageDown)
                    || cmd
                {
                    h.keep_cursor_in_view(rows);
                }
            }
        }

        // Mouse: the wheel scrolls, a click puts the caret on a line, the
        // bar at the right edge jumps (and drags) through the file.
        let resp = ui.allocate_rect(rect, Sense::click_and_drag());
        let bar = Rect::from_min_max(pos2(rect.right() - 14.0, rect.top()), rect.max);
        if resp.hovered() {
            let d = ui.input(|inp| inp.smooth_scroll_delta);
            h.wheel -= d.y / row_h;
            let whole = h.wheel.trunc();
            h.wheel -= whole;
            h.top = (h.top as f64 + whole as f64).max(0.0) as usize;
            h.col = (h.col as f32 - d.x / char_w).max(0.0) as usize;
        }
        let pressed = resp.hovered() && ui.input(|inp| inp.pointer.primary_pressed());
        if resp.is_pointer_button_down_on()
            && let Some(p) = ui.input(|inp| inp.pointer.interact_pos())
        {
            let from_bar = ui
                .input(|inp| inp.pointer.press_origin())
                .is_some_and(|o| bar.contains(o));
            if from_bar {
                let f = ((p.y - rect.top()) / rect.height()).clamp(0.0, 1.0) as f64;
                h.top = ((f * n as f64) as usize).saturating_sub(rows / 2);
            } else if pressed {
                h.cursor = (h.top + ((p.y - rect.top()) / row_h).max(0.0) as usize).min(last);
            }
        }
        h.top = h.top.min(max_top);

        let digits = n.to_string().len().max(3);
        let gutter = digits as f32 * char_w + 36.0;
        let text_x = rect.left() + gutter + 8.0;
        let cols = ((rect.right() - 14.0 - text_x) / char_w).max(1.0) as usize;
        h.cols_shown = cols;
        let top = h.top;
        let lines = h.shown(top..top + rows + 1).map(<[String]>::to_vec).unwrap_or_default();
        // Highlight what's on screen, on its own.
        // ponytail: a string or comment opened above the screen may colour it wrong.
        if !matches!(&h.spans, Some((t, k, _)) if *t == top && *k == lines.len()) {
            let short = lines.iter().all(|l| l.len() <= 2000); // else plain text
            let spans = if short {
                crate::syntax::highlight(&lines.join("\n"), lang).spans
            } else {
                Vec::new()
            };
            h.spans = Some((top, lines.len(), spans));
        }

        let p = ui.painter_at(rect);
        for (k, full) in lines.iter().enumerate() {
            let l = top + k;
            let row = Rect::from_min_size(
                pos2(rect.left(), rect.top() + k as f32 * row_h),
                vec2(rect.width(), row_h),
            );
            let y = row.center().y;
            if l == h.cursor && show_current_line {
                p.rect_filled(row, 0.0, c.line_highlight);
            }
            p.text(
                pos2(rect.left() + gutter - 16.0, y),
                Align2::RIGHT_CENTER,
                (l + 1).to_string(),
                font.clone(),
                if l == h.cursor { c.text_muted } else { c.text_subtle },
            );
            // Only the columns on screen are laid out.
            let byte = |ch: usize| full.char_indices().nth(ch).map_or(full.len(), |(b, _)| b);
            let (b0, b1) = (byte(h.col), byte(h.col + cols + 1));
            let x_of = |ch: usize| {
                let shown = char_to_col(full, ch) as f32 - char_to_col(full, h.col) as f32;
                text_x + shown * char_w
            };
            if let Some((q, case)) = &query {
                let hay = if *case { full.clone() } else { full.to_ascii_lowercase() };
                for (at, _) in hay.match_indices(q.as_str()) {
                    if at + q.len() < b0 || at > b1 {
                        continue;
                    }
                    let s0 = full[..at].chars().count();
                    let current = h.found.is_some_and(|f| f.0 == l && f.1 == s0);
                    let r = Rect::from_x_y_ranges(
                        x_of(s0)..=x_of(s0 + q.chars().count()),
                        row.y_range().shrink(2.0),
                    );
                    let fill = c.accent.gamma_multiply(if current { 0.3 } else { 0.14 });
                    let stroke = Stroke::new(1.0, c.accent.gamma_multiply(0.45));
                    p.rect(r, 3.0, fill, stroke, StrokeKind::Inside);
                }
            }
            let spans = h
                .spans
                .as_ref()
                .and_then(|(_, _, s)| s.get(k))
                .map(Vec::as_slice)
                .unwrap_or_default();
            let job = line_job(full, (b0, b1), spans, &font, c);
            let g = ui.fonts_mut(|f| f.layout_job(job));
            p.galley(pos2(text_x, y - g.size().y / 2.0), g, c.text);
        }

        // Where in the file this is.
        let thumb_h = (rows as f32 / n.max(1) as f32 * rect.height()).clamp(24.0, rect.height());
        let y = rect.top() + top as f32 / max_top.max(1) as f32 * (rect.height() - thumb_h);
        p.rect_filled(
            Rect::from_min_size(pos2(rect.right() - 9.0, y), vec2(6.0, thumb_h)),
            3.0,
            c.text_subtle.gamma_multiply(0.6),
        );
        // Why it can't be edited, and the key that changes that.
        let s = pt.s;
        let g = ui.fonts_mut(|f| {
            f.layout_no_wrap(note.to_string(), pt.font(12.0, Weight::Regular), c.text_muted)
        });
        let pill = Rect::from_min_size(
            pos2(
                rect.right() - g.size().x - 44.0 * s,
                rect.bottom() - g.size().y - 26.0 * s,
            ),
            g.size() + vec2(20.0 * s, 10.0 * s),
        );
        p.rect(pill, 6.0 * s, c.elevated, Stroke::new(1.0, c.border), StrokeKind::Inside);
        p.galley(pill.min + vec2(10.0 * s, 5.0 * s), g, c.text_muted);
        pressed
    }

    /// The keys for tabs, shown on the strip they act on: editor tabs, or
    /// (`terminal`) terminal tabs. Most useful first; only what applies.
    pub(crate) fn tab_hints(&self, terminal: bool) -> Vec<Hint> {
        let n = if terminal { self.terminals.len() } else { self.tabs.len() };
        let caps = |cs: &[Command]| -> Vec<String> { cs.iter().filter_map(|c| self.shortcut(*c)).collect() };
        let close: &[Command] = if terminal { &[Command::CloseTerminal] } else { &[Command::CloseTab] };
        // The row's icon says whose tabs (`tab_hint_row`).
        let mut v: Vec<(&[Command], &'static str, bool)> = vec![
            (close, "close", n > 0),
            (&[Command::CloseTabsToLeft, Command::CloseTabsToRight], "close left / right", n > 1),
            (&[Command::CloseOtherTabs], "close others", n > 1),
        ];
        if terminal {
            let grid = if self.terminal_grid { "show as tabs" } else { "side by side" };
            v.extend([
                (&[Command::NewTerminal][..], "new", true),
                (&[Command::NextTab, Command::PrevTab], "next / previous", n > 1),
                (&[Command::MoveTabLeft, Command::MoveTabRight], "move", n > 1),
                (&[Command::ToggleTerminalGrid], grid, n > 1),
            ]);
        } else {
            let split = if self.editor_grid { "show as tabs" } else { "side by side" };
            v.extend([
                (&[Command::CloseAllTabs][..], "close all", n > 1),
                (&[Command::CloseSavedTabs], "close saved", self.available(Command::CloseSavedTabs) && n > 1),
                (&[Command::NextTab, Command::PrevTab], "next / previous", n > 1),
                (&[Command::MoveTabLeft, Command::MoveTabRight], "move", n > 1),
                (&[Command::ToggleSplit], split, n > 1),
                (&[Command::ReopenTab], "reopen closed", self.available(Command::ReopenTab)),
            ]);
        }
        // Only the keys that apply are looked up (and so shown).
        v.into_iter()
            .filter(|(_, _, applies)| *applies)
            .map(|(cs, what, _)| (caps(cs), what))
            .filter(|(caps, _)| !caps.is_empty())
            .collect()
    }

    /// The right-click menu of editor tab `i` (on its tab, or its title in
    /// split view). Right-click makes it the active tab, so these act on it.
    fn tab_menu(&self, i: usize) -> MenuGroups {
        let n = self.tabs.len();
        let has_path = self.tabs.get(i).is_some_and(|t| t.path().is_some());
        vec![
            vec![
                (Command::CloseTab, "Close", true),
                (Command::CloseOtherTabs, "Close Others", n > 1),
                (Command::CloseTabsToRight, "Close to the Right", i + 1 < n),
                (Command::CloseTabsToLeft, "Close to the Left", i > 0),
                (
                    Command::CloseSavedTabs,
                    "Close Saved",
                    self.tabs.iter().any(|t| !t.buf.modified),
                ),
                (Command::CloseAllTabs, "Close All", true),
            ],
            vec![
                (Command::TogglePinTab, if self.tabs.get(i).is_some_and(|t| t.pinned) { "Unpin" } else { "Pin" }, true),
                (
                    Command::ReopenTab,
                    "Reopen Closed Tab",
                    self.available(Command::ReopenTab),
                ),
                (Command::MoveTabLeft, "Move Left", i > 0),
                (Command::MoveTabRight, "Move Right", i + 1 < n),
            ],
            vec![
                (Command::RenameFile, "Rename…", has_path),
                (Command::CopyPath, "Copy Path", has_path),
                (Command::CopyRelativePath, "Copy Relative Path", has_path),
                (Command::RevealInFinder, crate::keymap::REVEAL_TITLE, has_path),
                (Command::OpenInDefaultApp, "Open in Default App", has_path && !self.remote_pass),
                (Command::OpenInTerminal, "Open in Terminal", has_path),
                (Command::FocusSidebar, "Show in File Tree", has_path),
            ],
        ]
    }

    /// The editor's right-click menu: editing, finding, lines, cursors,
    /// saving, the view, each with its key; an item is on when its command
    /// can run, as its key would.
    fn editor_menu(&self) -> MenuSections {
        use Command::*;
        let group = |title: Option<&'static str>, items: &[(Command, &'static str)]| {
            (title, items.iter().map(|&(c, t)| (c, t, self.available(c))).collect())
        };
        vec![
            group(None, &[(Undo, "Undo"), (Redo, "Redo")]),
            group(None, &[(Cut, "Cut"), (Copy, "Copy"), (Paste, "Paste"), (SelectAll, "Select All")]),
            group(None, &[(Find, "Find"), (Replace, "Replace"), (GoToLine, "Go to Line…")]),
            group(
                Some("Lines"),
                &[
                    (ToggleComment, "Comment / Uncomment"),
                    (MoveLineUp, "Move Up"),
                    (MoveLineDown, "Move Down"),
                    (DuplicateLineUp, "Duplicate Up"),
                    (DuplicateLineDown, "Duplicate Down"),
                    (DeleteLine, "Delete"),
                    (InsertLineAbove, "New Line Above"),
                    (InsertLineBelow, "New Line Below"),
                    (IndentLines, "Indent"),
                    (OutdentLines, "Outdent"),
                ],
            ),
            group(
                Some("Cursors"),
                &[
                    (AddNextOccurrence, "Add Cursor at Next Match"),
                    (AddCursorAbove, "Add Cursor Above"),
                    (AddCursorBelow, "Add Cursor Below"),
                ],
            ),
            group(None, &[(Save, "Save"), (SaveAll, "Save All")]),
            group(None, &[(ToggleWordWrap, "Word Wrap On / Off"), (ToggleSplit, "Split View On / Off")]),
        ]
    }

    /// Run what the editor's right-click menu picked (on the file in front).
    fn run_editor_pick(&mut self, ctx: &egui::Context) {
        if let Some(c) = self.editor_pick.take() {
            self.focus = Focus::Editor;
            self.run(c, ctx);
        }
    }

    /// The right-click menu of terminal `i` (its tab, or its title side by
    /// side). Right-click focuses that terminal, so these act on it.
    fn terminal_menu(&self, i: usize) -> MenuGroups {
        let n = self.terminals.len();
        vec![
            vec![(Command::NewTerminal, "New Terminal", true)],
            vec![
                (Command::CloseTerminal, "Close", true),
                (Command::CloseOtherTabs, "Close Others", n > 1),
                (Command::CloseTabsToRight, "Close to the Right", i + 1 < n),
                (Command::CloseTabsToLeft, "Close to the Left", i > 0),
            ],
            vec![
                (Command::TogglePinTab, if self.terminals.get(i).is_some_and(|t| t.pinned) { "Unpin" } else { "Pin" }, true),
                (Command::MoveTabLeft, "Move Left", i > 0),
                (Command::MoveTabRight, "Move Right", i + 1 < n),
            ],
            vec![
                (Command::Copy, "Copy", true),
                (Command::Paste, "Paste", true),
                (Command::SelectAll, "Select All", true),
                (Command::OpenTerminalLink, "Open a Link…", true),
                (Command::CopyTerminalOutput, "Copy the Last Output", self.terminals.get(i).is_some_and(|t| t.pane.has_run())),
            ],
            vec![(Command::OpenNotificationSettings, "Notification Settings…", true)],
            vec![
                (Command::ClearTerminal, "Clear", true),
                (Command::MaximizeTerminal, "Maximize / Restore", true),
                (Command::ZenTerminal, "Zen On / Off", true),
                (Command::ToggleTerminalGrid, "Side by Side / as Tabs", n > 1),
            ],
        ]
    }

    /// The key that runs `c`, as keycaps ("⇧⌘W").
    fn shortcut(&self, c: Command) -> Option<String> {
        self.config.keymap.combo_for(c).map(|k| k.label())
    }

    /// A button's key, for its tooltip ("  ⇧⌘M"). The button shows whatever
    /// has the keyboard, its key works once you're where the button is: it
    /// counts as shown (`visible_keys_work`) only while it runs from here.
    fn tip_keys(&self, c: Command) -> String {
        if self.available(c) {
            crate::keymap::note_shown(c);
        }
        self.config.keymap.combos(c).next().map(|k| format!("  {}", k.label())).unwrap_or_default()
    }

    /// The editor area: the active tab, or — in split view — every open tab
    /// tiled, the active one outlined. Returns the active tile's rect.
    fn editors(&mut self, ui: &mut egui::Ui) -> Rect {
        let keyboard = self.palette.is_none() && !self.modal_open() && self.focus == Focus::Editor;
        let area = ui.max_rect();
        let Some(active) = self.active else {
            return area;
        };
        if !(self.editor_grid && self.tabs.len() > 1) {
            if self.editor_tile(ui, active, keyboard) {
                self.focus = Focus::Editor;
            }
            self.run_editor_pick(ui.ctx());
            return area;
        }
        let pt = self.paint();
        let (c, s) = (&pt.c, pt.s);
        let tiles = crate::terminal::grid_rects(area.shrink(6.0 * s), self.tabs.len(), 6.0 * s);
        let mut active_rect = area;
        let mut clicked = None;
        let mut tile_pick = None;
        for (i, tile) in tiles.into_iter().enumerate() {
            let is_active = i == active;
            let border = if is_active && self.focus == Focus::Editor {
                c.accent.gamma_multiply(0.7)
            } else {
                c.border
            };
            ui.painter().rect(
                tile,
                8.0 * s,
                c.background,
                Stroke::new(1.0, border),
                StrokeKind::Inside,
            );
            let title = Rect::from_min_size(tile.min, vec2(tile.width(), 26.0 * s));
            ui.painter().hline(
                title.x_range().shrink(1.0),
                title.bottom(),
                Stroke::new(1.0, c.border),
            );
            let title_resp = ui.interact(title, ui.scope_id().with(("tile-title", i)), Sense::click());
            if title_resp.clicked() || title_resp.secondary_clicked() {
                clicked = Some(i);
            }
            title_resp.context_menu(|ui| {
                tile_pick = tile_pick.or(command_menu(ui, &self.tab_menu(i), &|c| self.shortcut(c)));
            });
            let (name, modified) = self.tabs.get(i).map_or_else(Default::default, |t| (t.name(), t.buf.modified));
            let dot = if modified {
                "  ●"
            } else {
                ""
            };
            ui.painter().with_clip_rect(title.shrink(4.0)).text(
                pos2(title.left() + 12.0 * s, title.center().y),
                Align2::LEFT_CENTER,
                format!("{name}{dot}"),
                pt.font(12.5, Weight::Medium),
                if is_active { c.text } else { c.text_muted },
            );
            let inner = Rect::from_min_max(
                pos2(tile.left() + 2.0, title.bottom() + 2.0),
                tile.max - vec2(2.0, 2.0),
            );
            if is_active {
                active_rect = inner;
            }
            let pressed = ui
                .scope_builder(
                    egui::UiBuilder::new().max_rect(inner).id_salt(("tile", i)),
                    |ui| {
                        ui.set_clip_rect(inner);
                        self.editor_tile(ui, i, keyboard && is_active)
                    },
                )
                .inner;
            if pressed {
                clicked = Some(i);
            }
        }
        if let Some(i) = clicked {
            self.active = Some(i);
            self.focus = Focus::Editor;
        }
        if let Some(c) = tile_pick {
            self.focus = Focus::Editor; // the menu acts on the active tab
            let ctx = ui.ctx().clone();
            self.run(c, &ctx);
        }
        self.run_editor_pick(ui.ctx());
        active_rect
    }

    /// Find / replace, floating at the editor's top right. Enter / ⇧Enter step
    /// through matches (in the replace field: replace one / replace all),
    /// Tab swaps fields, Esc closes.
    fn find_bar(&mut self, ctx: &egui::Context, area: Rect) {
        let Some(i) = self.active else {
            return self.close_find();
        };
        let pt = self.paint();
        let (c, s) = (&pt.c, pt.s);
        let focused = self.focus == Focus::Find && self.palette.is_none() && !self.modal_open();
        let caps = |cmd: Command| {
            self.config
                .keymap
                .combo_for(cmd)
                .map(|k| format!("  ({})", k.label()))
                .unwrap_or_default()
        };
        let tip_replace = format!("Toggle replace{}", caps(Command::Replace));

        let (mut close, mut note) = (false, None);
        let (Some(f), Some(tab)) = (self.find.as_mut(), self.tabs.get_mut(i)) else {
            return;
        };
        if focused {
            let (enter, back, esc, tab_key) = ctx.input_mut(|inp| {
                // ⇧Enter first: egui's key matching ignores Shift unless asked,
                // so a plain-Enter check would swallow it.
                let back = inp.consume_key(
                    Modifiers {
                        shift: true,
                        ..Modifiers::NONE
                    },
                    Key::Enter,
                );
                (
                    !back && inp.consume_key(Modifiers::NONE, Key::Enter),
                    back,
                    inp.consume_key(Modifiers::NONE, Key::Escape),
                    inp.consume_key(Modifiers::NONE, Key::Tab),
                )
            });
            close = esc;
            if tab_key && f.replace_open {
                f.in_replace = !f.in_replace;
            }
            if let Some(h) = &mut tab.huge {
                // Read-only, searched on disk: ↵ / ⇧↵ find the next / previous.
                if enter || back {
                    let _ = h.find(&f.query, f.case, Some(enter));
                }
            } else {
            match (f.in_replace, enter, back) {
                (false, true, _) => f.step(&mut tab.buf, 1),
                (false, _, true) => f.step(&mut tab.buf, -1),
                (true, true, _) => f.replace_one(&mut tab.buf, i),
                (true, _, true) => {
                    note = Some(format!(
                        "Replaced {} matches",
                        f.replace_all(&mut tab.buf, i)
                    ))
                }
                _ => {}
            }
            }
            if enter || back {
                tab.reveal = true;
            }
        }
        let huge = tab.huge.is_some();
        if huge {
            f.replace_open = false;
        }

        let width = 476.0 * s;
        let pos = pos2(area.right() - width - 22.0 * s, area.top() + 10.0 * s);
        let mut grab_focus = false;
        egui::Area::new(egui::Id::unique("find-bar"))
            .order(egui::Order::Foreground)
            .fixed_pos(pos)
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(c.elevated)
                    .stroke(Stroke::new(1.0, c.border))
                    .corner_radius(10.0 * s)
                    .inner_margin(egui::Margin::same((6.0 * s) as i8))
                    .shadow(egui::Shadow {
                        offset: [0, 6],
                        blur: 20,
                        spread: 0,
                        color: Color32::from_black_alpha(60),
                    })
                    .show(ui, |ui| {
                        ui.set_width(width - 12.0 * s);
                        ui.spacing_mut().item_spacing = vec2(4.0 * s, 4.0 * s);
                        let field = |ui: &mut egui::Ui,
                                     text: &mut String,
                                     hint: &str,
                                     active: bool| {
                            let edit = egui::TextEdit::singleline(text)
                                .font(pt.font(13.5, Weight::Regular))
                                .text_color(c.text)
                                .hint_text(egui::RichText::new(hint).color(c.text_subtle))
                                .background_color(c.background)
                                .margin(egui::Margin::symmetric((8.0 * s) as i8, (5.0 * s) as i8))
                                .desired_width(220.0 * s);
                            let resp = ui.add(edit);
                            if active {
                                resp.request_focus();
                            }
                            resp
                        };
                        ui.horizontal(|ui| {
                            let chevron = if f.replace_open {
                                icon::CHEVRON_DOWN
                            } else {
                                icon::CHEVRON_RIGHT
                            };
                            if !huge && pt.icon_button(ui, chevron, &tip_replace, false) {
                                f.replace_open = !f.replace_open;
                                f.in_replace = f.replace_open;
                                grab_focus = true;
                            }
                            let resp = field(ui, &mut f.query, "Find", focused && !f.in_replace);
                            if resp.changed() {
                                huge_find(tab, f, None);
                                f.refresh(&tab.buf, i);
                                f.jump_from_origin(&mut tab.buf);
                                tab.reveal = true;
                            }
                            if resp.clicked() {
                                f.in_replace = false;
                                grab_focus = true;
                            }
                            let toggles = [
                                (icon::CASE, "Match case  ⌥⌘C", f.case),
                                (icon::WHOLE_WORD, "Whole word  ⌥⌘W", f.word),
                            ];
                            for (n, (glyph, tip, on)) in toggles.into_iter().enumerate() {
                                if pt.icon_button(ui, glyph, tip, on) {
                                    if n == 0 {
                                        f.case = !f.case;
                                    } else {
                                        f.word = !f.word;
                                    }
                                    huge_find(tab, f, None);
                                    f.refresh(&tab.buf, i);
                                    f.jump_from_origin(&mut tab.buf);
                                    tab.reveal = true;
                                    grab_focus = true;
                                }
                            }
                            // A huge file is searched one match at a time: no count.
                            let (count, none) = match (&tab.huge, f.query.is_empty()) {
                                (_, true) => (String::new(), false),
                                (Some(h), false) => match h.found {
                                    Some((l, ..)) => (format!("Ln {}", l + 1), false),
                                    None => ("No results".to_string(), true),
                                },
                                (None, false) => match f.matches.len() {
                                    0 => ("No results".to_string(), true),
                                    n => (format!("{} of {n}", f.current + 1), false),
                                },
                            };
                            let color = if none {
                                c.error
                            } else {
                                c.text_muted
                            };
                            let (r, _) =
                                ui.allocate_exact_size(vec2(74.0 * s, 24.0 * s), Sense::hover());
                            ui.painter().text(
                                r.center(),
                                Align2::CENTER_CENTER,
                                count,
                                pt.font(12.0, Weight::Regular),
                                color,
                            );
                            if pt.icon_button(ui, icon::ARROW_UP, "Previous match (⇧↵)", false)
                            {
                                huge_find(tab, f, Some(false));
                                f.step(&mut tab.buf, -1);
                                tab.reveal = true;
                            }
                            if pt.icon_button(ui, icon::ARROW_DOWN, "Next match (↵)", false) {
                                huge_find(tab, f, Some(true));
                                f.step(&mut tab.buf, 1);
                                tab.reveal = true;
                            }
                            if pt.icon_button(ui, icon::CLOSE, "Close (esc)", false) {
                                close = true;
                            }
                        });
                        if f.replace_open {
                            ui.horizontal(|ui| {
                                ui.add_space(24.0 * s);
                                let resp =
                                    field(ui, &mut f.replace, "Replace", focused && f.in_replace);
                                if resp.clicked() {
                                    f.in_replace = true;
                                    grab_focus = true;
                                }
                                if pt.icon_button(
                                    ui,
                                    icon::REPLACE,
                                    "Replace (↵ in this field)",
                                    false,
                                ) {
                                    f.replace_one(&mut tab.buf, i);
                                    tab.reveal = true;
                                }
                                if pt.icon_button(
                                    ui,
                                    icon::REPLACE_ALL,
                                    "Replace all (⇧↵ in this field)",
                                    false,
                                ) {
                                    note = Some(format!(
                                        "Replaced {} matches",
                                        f.replace_all(&mut tab.buf, i)
                                    ));
                                }
                            });
                        }
                    });
            });
        if grab_focus {
            self.focus = Focus::Find;
        }
        if let Some(n) = note {
            self.notify(n);
        }
        if close {
            self.close_find();
        }
    }

    /// The terminal panel: a strip of terminal tabs with the panel's
    /// buttons, then the active terminal — or, in grid mode, all of them.
    fn terminal_panel(&mut self, ui: &mut egui::Ui) {
        let pt = self.paint();
        let (c, s) = (&pt.c, pt.s);
        let focused = self.focus == Focus::Terminal && self.palette.is_none() && !self.modal_open();

        // Header: terminal tabs, then buttons on the right; finger-sized
        // (≥ 40 px) in a compact view, likely a phone.
        let touch = self.view().compact;
        let (btn, gap) = if touch { (40.0 * s, 42.0 * s) } else { (24.0 * s, 28.0 * s) };
        let head_h = if touch { 44.0 } else { 32.0 } * s;
        let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), head_h), Sense::hover());
        let p = ui.painter().clone();
        p.rect_filled(head, 0.0, c.surface);
        p.hline(head.x_range(), head.top() + 0.5, Stroke::new(1.0, c.border));
        p.hline(
            head.x_range(),
            head.bottom() - 0.5,
            Stroke::new(1.0, c.border),
        );

        let buttons: [(&str, &str, Command); 5] = [
            (
                icon::CHEVRON_DOWN,
                "Hide terminals",
                Command::ToggleTerminal,
            ),
            (
                if self.terminal_max {
                    icon::RESTORE
                } else {
                    icon::MAXIMIZE
                },
                if self.terminal_max { "Restore size" } else { "Maximize" },
                Command::MaximizeTerminal,
            ),
            (icon::GRID, if self.terminal_grid { "Show as tabs" } else { "Show side by side" }, Command::ToggleTerminalGrid),
            (icon::ADD, "New terminal", Command::NewTerminal),
            (icon::FOLDER_OPEN, "Open a folder, or ⌘↵ a terminal in one", Command::OpenFolder),
        ];
        let mut run = None;
        let mut bx = head.right() - 6.0 * s - btn / 2.0;
        for (n, (glyph, tip, command)) in buttons.iter().enumerate() {
            let r = Rect::from_center_size(pos2(bx, head.center().y), vec2(btn, btn));
            bx -= gap;
            let resp = ui.interact(r, ui.scope_id().with(("term-btn", n)), Sense::click());
            let on = *command == Command::ToggleTerminalGrid && self.terminal_grid;
            if resp.hovered() || on {
                p.rect_filled(r, 5.0 * s, c.hover);
            }
            let color = if on {
                c.accent
            } else if resp.hovered() {
                c.text
            } else {
                c.text_subtle
            };
            p.text(
                r.center(),
                Align2::CENTER_CENTER,
                *glyph,
                pt.font(14.0, Weight::Regular),
                color,
            );
            let keys = self
                .config
                .keymap
                .combo_for(*command)
                .map(|k| format!("  ({})", k.label()))
                .unwrap_or_default();
            if resp.clone().on_hover_text(format!("{tip}{keys}")).clicked() {
                run = Some(*command);
            }
        }

        let labels = crate::terminal::labels(&self.terminal_names());
        let tabs_right = bx + 8.0 * s;
        let galleys: Vec<_> = labels
            .iter()
            .enumerate()
            .map(|(i, label)| {
                let active = i == self.active_terminal;
                let number = if i < 9 { format!("{}  ", i + 1) } else { String::new() };
                let mut job = LayoutJob::default();
                job.append(&number, 0.0, egui::TextFormat::simple(pt.font(11.5, Weight::Medium), c.text_subtle));
                job.append(
                    label,
                    0.0,
                    egui::TextFormat::simple(pt.font(12.5, Weight::Medium), if active { c.text } else { c.text_muted }),
                );
                ui.fonts_mut(|f| f.layout_job(job))
            })
            .collect();
        let widths: Vec<f32> = galleys
            .iter()
            .map(|g| 12.0 * s + g.size().x + 30.0 * s + if touch { 16.0 * s } else { 0.0 })
            .collect();
        // More than fit: the strip scrolls (and tabs drag to a new place).
        let inset = if touch { 2.0 } else { 4.0 } * s;
        let room = Rect::from_x_y_ranges(head.left() + 6.0 * s..=tabs_right, head.top() + inset..=head.bottom() - inset);
        let mut strip = self.view().terms;
        let lay = strip.layout(ui, room, &widths, 4.0 * s, Strip::end_width(s), Some(self.active_terminal));
        let p = p.with_clip_rect(room.expand2(vec2(0.0, inset)));
        let (mut select, mut close, mut menu_pick, mut grab) = (None, None, None, None);
        let dragged = strip.drag.map(|d| d.from);
        let order = (0..labels.len()).filter(|i| Some(*i) != dragged).chain(dragged);
        for i in order {
            let (Some(label), Some(g), Some(&rect)) = (labels.get(i), galleys.get(i).cloned(), lay.rects.get(i)) else {
                continue;
            };
            if !rect.intersects(room) {
                continue;
            }
            let active = i == self.active_terminal;
            let resp = ui.interact(rect.intersect(room), ui.scope_id().with(("term-tab", i)), Sense::click_and_drag());
            if resp.drag_started()
                && let Some(at) = resp.interact_pointer_pos()
            {
                grab = Some((i, at.x - rect.left()));
            }
            let close_rect = if touch {
                Rect::from_x_y_ranges(rect.right() - 32.0 * s..=rect.right(), rect.y_range())
            } else {
                Rect::from_center_size(pos2(rect.right() - 13.0 * s, rect.center().y), vec2(16.0 * s, 16.0 * s))
            };
            let over_close = resp.hovered()
                && ui.input(|inp| {
                    inp.pointer
                        .hover_pos()
                        .is_some_and(|ptr| close_rect.contains(ptr))
                });
            if resp.clicked() {
                if over_close {
                    close = Some(i)
                } else {
                    select = Some(i)
                }
            }
            if resp.middle_clicked() {
                close = Some(i);
            }
            if resp.secondary_clicked() {
                select = Some(i);
            }
            let key = |c: Command| self.shortcut(c);
            let tip = if over_close {
                format!(
                    "Close terminal{}",
                    key(Command::CloseTerminal)
                        .filter(|_| active)
                        .map(|k| format!("  {k}"))
                        .unwrap_or_default()
                )
            } else {
                let jump = if i < 9 {
                    key(Command::JumpTerminal(i as u8 + 1))
                } else {
                    None
                };
                let status = self.terminals.get(i).and_then(|t| t.pane.pulse()).map_or("idle".into(), Pulse::label);
                // Switch Terminal's list only with more than one.
                let all = self
                    .available(Command::SwitchTerminal)
                    .then(|| key(Command::SwitchTerminal))
                    .flatten()
                    .map(|k| format!(" · {k} list all terminals"))
                    .unwrap_or_default();
                let drag = if labels.len() > 1 { " · drag to move it" } else { "" };
                // How its notification went, and the way to its settings.
                let notified = self.terminals.get(i).and_then(|t| t.pane.notified.as_ref()).map_or(String::new(), |(at, d)| {
                    let ago = match at.elapsed().as_secs() / 60 {
                        0 => "just now".to_string(),
                        1 => "a minute ago".to_string(),
                        m => format!("{m} minutes ago"),
                    };
                    let settings = key(Command::OpenNotificationSettings)
                        .map(|k| format!("\n{k} open notification settings"))
                        .unwrap_or_default();
                    format!("\n\nNotification, {ago}: {}{settings}", d.note)
                });
                match jump {
                    Some(k) => format!("{label} · {status}\n{k} switch to this terminal{all}{drag}{notified}"),
                    None => format!("{label} · {status}{drag}{notified}"),
                }
            };
            let resp = if dragged.is_some() { resp } else { resp.on_hover_text(tip) };
            // Right-click focuses the terminal, so these act on it.
            resp.context_menu(|ui| {
                menu_pick = menu_pick.or(command_menu(ui, &self.terminal_menu(i), &key));
            });
            if dragged == Some(i) {
                // Lifted: it follows the pointer, over the gap it would fill.
                p.rect(rect, 6.0 * s, c.hover, Stroke::new(1.0, c.accent.gamma_multiply(0.6)), StrokeKind::Inside);
            } else if active {
                p.rect(
                    rect,
                    6.0 * s,
                    c.background,
                    Stroke::new(
                        1.0,
                        if focused {
                            c.accent.gamma_multiply(0.6)
                        } else {
                            c.border
                        },
                    ),
                    StrokeKind::Inside,
                );
            } else if resp.hovered() {
                p.rect_filled(rect, 6.0 * s, c.hover);
            }
            p.galley(
                pos2(rect.left() + 10.0 * s, rect.center().y - g.size().y / 2.0),
                g,
                c.text,
            );
            // Right slot: × on hover; else what it's doing, in the accent:
            // printing (the dot breathes), running but quiet (it holds
            // still), or finished unseen (✓).
            let Some(t) = self.terminals.get(i) else { continue };
            let pulse = t.pane.pulse();
            let (glyph, color, size) = if resp.hovered() {
                (
                    icon::CLOSE,
                    if over_close { c.text } else { c.text_subtle },
                    12.0,
                )
            } else if t.pane.attention {
                // Red when its notification wasn't sent or likely wasn't
                // seen (hover says why and what to do).
                let trouble = t.pane.notified.as_ref().is_some_and(|(_, d)| d.trouble);
                (icon::BELL, if trouble { c.error } else { c.accent }, 12.0)
            } else if pulse == Some(Pulse::Printing) {
                // A slow breath between faint and full. Its output already
                // wakes the window (5 times a second at most) while it's on
                // screen; a background tab's doesn't, so it asks as often.
                let breath = 0.6 + 0.4 * (ui.input(|i| i.time) * std::f64::consts::TAU / 1.6).cos() as f32;
                if !t.visible.load(std::sync::atomic::Ordering::Relaxed) {
                    ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
                }
                (icon::DOT, c.accent.gamma_multiply(breath.max(0.2)), 8.0)
            } else if pulse.is_some() {
                (icon::DOT, c.accent, 8.0)
            } else if t.pane.finished_unseen() {
                (icon::PASS, c.accent, 12.0)
            } else if t.pinned {
                (icon::PIN, c.text_subtle, 12.0)
            } else {
                ("", c.text, 8.0)
            };
            if over_close {
                p.rect_filled(close_rect, 4.0 * s, c.hover);
            }
            p.text(
                close_rect.center(),
                Align2::CENTER_CENTER,
                glyph,
                pt.font(size, Weight::Regular),
                color,
            );
            // It turns from printing to running to quiet with no output to
            // wake the window: look again then.
            if let Some(d) = t.pane.pulse_changes_in() {
                ui.ctx().request_repaint_after(d);
            }
        }
        if lay.hidden_left + lay.hidden_right > 0 {
            let keys = [Command::SwitchTerminal; 2].map(|c| self.shortcut(c).unwrap_or_default());
            strip.ends(ui, &pt, room, &lay, keys);
        }
        if let Some((i, at)) = grab {
            strip.start_drag(i, at);
            select = Some(i); // a tab picked up is the one you're on
        }
        self.view_mut().terms = strip;
        if let Some((from, to)) = lay.moved {
            self.reorder(true, from, to);
        }
        // Its tab keys, on their own row below.
        // (The way in, ⌘J, is in the status bar below, with the terminal's
        // other keys.)
        let hints: Vec<Hint> = hint_mark(icon::TERMINAL).into_iter().chain(self.tab_hints(true)).collect();
        pt.tab_hint_row(ui, icon::TERMINAL, &hints, focused && self.palette.is_none(), None);

        // Body.
        let (body, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
        let mut clicked = None;
        let mut tile_pick = None;
        let mut body_pick = None;
        if self.terminal_grid && self.terminals.len() > 1 {
            let tiles =
                crate::terminal::grid_rects(body.shrink(6.0 * s), self.terminals.len(), 6.0 * s);
            for (i, tile) in tiles.into_iter().enumerate() {
                let active = i == self.active_terminal;
                let border = if active && focused {
                    c.accent.gamma_multiply(0.7)
                } else {
                    c.border
                };
                p.rect(
                    tile,
                    8.0 * s,
                    c.background,
                    Stroke::new(1.0, border),
                    StrokeKind::Inside,
                );
                let title = Rect::from_min_size(tile.min, vec2(tile.width(), 24.0 * s));
                p.hline(
                    title.x_range().shrink(1.0),
                    title.bottom(),
                    Stroke::new(1.0, c.border),
                );
                let title_resp =
                    ui.interact(title, ui.scope_id().with(("term-title", i)), Sense::click());
                if title_resp.clicked() || title_resp.secondary_clicked() {
                    clicked = Some(i);
                }
                title_resp.context_menu(|ui| {
                    tile_pick =
                        tile_pick.or(command_menu(ui, &self.terminal_menu(i), &|c| self.shortcut(c)));
                });
                let label = format!("{}  {}", i + 1, labels.get(i).map_or("", String::as_str));
                p.with_clip_rect(title.shrink(4.0)).text(
                    pos2(title.left() + 10.0 * s, title.center().y),
                    Align2::LEFT_CENTER,
                    label,
                    pt.font(12.0, Weight::Medium),
                    if active { c.text } else { c.text_muted },
                );
                let inner = Rect::from_min_max(
                    pos2(tile.left() + 2.0, title.bottom() + 1.0),
                    tile.max - vec2(2.0, 2.0),
                );
                let (hit, pick) = self.draw_terminal(ui, i, inner, focused && active);
                if hit {
                    clicked = Some(i);
                }
                body_pick = body_pick.or(pick);
            }
        } else {
            let i = self.active_terminal;
            let (hit, pick) = self.draw_terminal(ui, i, body, focused);
            if hit {
                clicked = Some(i);
            }
            body_pick = body_pick.or(pick);
        }
        // Seen only if you're looking: drawn in a window you're in another
        // app from, its bell (and how its notification went) has to wait
        // for you (as the alerts themselves judge "looking"). A browser's
        // copy counts itself focused.
        let looking = self.remote_pass || ui.ctx().input(|i| i.focused);
        for (i, t) in self.terminals.iter_mut().enumerate() {
            if looking && (self.terminal_grid || i == self.active_terminal) {
                t.pane.mark_viewed();
            }
        }

        let ctx = ui.ctx().clone();
        if let Some(i) = clicked.or(select) {
            self.active_terminal = i;
            self.focus = Focus::Terminal;
        }
        if let Some(t) = close.and_then(|i| self.terminals.get(i)) {
            self.begin_close_terminals(vec![t.id]);
        }
        if let Some(command) = run {
            self.run(command, &ctx);
        }
        if let Some(command) = menu_pick.or(tile_pick).or(body_pick) {
            self.focus = Focus::Terminal; // the menu acts on the active terminal
            self.run(command, &ctx);
        }
    }

    /// One terminal's screen in `rect`: fits the PTY to it, takes input when
    /// `keyboard`, handles the mouse, and draws it. Returns whether it was
    /// clicked (so the caller can focus it), and what its right-click menu
    /// picked (run once it has the keyboard).
    fn draw_terminal(&mut self, ui: &mut egui::Ui, i: usize, rect: Rect, keyboard: bool) -> (bool, Option<Command>) {
        let c = self.config.theme.colors.clone();
        let size = self.config.settings.code_font_size;
        let font = FontId::monospace(size);
        let char_w = ui.fonts_mut(|f| f.glyph_width(&font, '0'));
        let row_h = (size * 1.4).round();
        let s = self.config.settings.ui_font_size / 14.0;
        self.terminal_rects.push((i, rect));
        // For the hint on a link: the key that lists them all.
        let all_links = self
            .shortcut(Command::OpenTerminalLink)
            .map(|k| format!("\n{k} list every link in this terminal"))
            .unwrap_or_default();
        let Some(term) = self.terminals.get_mut(i) else {
            return (false, None);
        };
        let p = ui.painter().clone();

        let resp = ui.interact(
            rect,
            ui.scope_id().with(("terminal-body", i)),
            Sense::click_and_drag(),
        );
        // ⌘ held over a link: underline it; ⌘+click offers to open it.
        let link_mod = ui.input(|inp| inp.modifiers.command || inp.modifiers.ctrl);
        let inner = rect.shrink2(vec2(10.0 * s, 6.0 * s));
        let rows = ((inner.height() / row_h).floor() as u16).max(1);
        let cols = ((inner.width() / char_w).floor() as u16).max(1);
        term.pane.resize(rows, cols);
        if keyboard {
            let events = ui.input(|inp| inp.events.clone());
            term.input(&events);
        }
        term.pane.pump();

        let cell_at = |pos: Pos2| {
            let r = ((pos.y - inner.top()) / row_h)
                .floor()
                .clamp(0.0, (rows - 1) as f32) as u16;
            let col = ((pos.x - inner.left()) / char_w)
                .floor()
                .clamp(0.0, (cols - 1) as f32) as u16;
            (r, col)
        };
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::Text);
            let (dy, shift, ptr) = ui.input(|inp| {
                (
                    inp.smooth_scroll_delta.y,
                    inp.modifiers.shift,
                    inp.pointer.hover_pos(),
                )
            });
            if dy != 0.0
                && let Some(ptr) = ptr
            {
                term.wheel(dy / row_h, cell_at(ptr), shift);
            }
        }
        let (pressed, released, shift, ptr) = ui.input(|inp| {
            (
                inp.pointer.primary_pressed(),
                inp.pointer.primary_released(),
                inp.modifiers.shift,
                inp.pointer.interact_pos(),
            )
        });
        let mut clicked = false;
        let mut link = None;
        let mut hover_link = None;
        let mut plain_link = None; // over a link without ⌘: say how to open it
        // A `file:line` under the pointer (a compiler's error): opened in
        // the editor, at that line.
        let mut file_link = None;
        let mut file_here = None;
        if let Some(ptr) = ptr {
            let (r, col) = cell_at(ptr);
            let pane = &mut term.pane;
            let url_here = resp.hovered() && pane.url_at(r, col).is_some();
            if resp.hovered() && !url_here {
                file_here = pane.file_at(r, col);
            }
            if url_here || file_here.is_some() {
                if link_mod {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    hover_link = Some((r, col));
                } else {
                    plain_link = Some((r, col));
                }
            }
            if pressed && resp.hovered() && hover_link.is_some() {
                link = pane.url_at(r, col);
                file_link = file_here.clone().filter(|_| link.is_none());
                // A file opens in the editor, which keeps the keyboard.
                clicked = file_link.is_none();
            } else if pressed && resp.hovered() {
                clicked = true;
                term.mouse_forward = pane.wants_mouse() && !shift;
                if term.mouse_forward {
                    pane.send_mouse(0, col, r, false);
                } else if shift {
                    pane.extend_selection(r, col);
                } else {
                    pane.begin_selection(r, col);
                }
            } else if resp.dragged_by(egui::PointerButton::Primary) {
                if term.mouse_forward {
                    if pane.wants_mouse_motion() {
                        pane.send_mouse(32, col, r, false);
                    }
                } else {
                    pane.update_selection(r, col);
                }
            }
            if released && term.mouse_forward {
                pane.send_mouse(0, col, r, true);
                term.mouse_forward = false;
            }
            if !term.mouse_forward {
                if resp.triple_clicked() {
                    pane.select_line_cell(r);
                } else if resp.double_clicked() {
                    pane.select_word_cell(r, col);
                }
            }
        }

        let pane = &term.pane;
        let screen = pane.screen();
        let color = |col: vt100::Color, fg: bool, bold: bool| -> Option<Color32> {
            match col {
                vt100::Color::Default => fg.then_some(c.text),
                // Bold with a basic colour brightens it, as xterm does.
                vt100::Color::Idx(i) if i < 8 && bold && fg => Some(c.ansi(i + 8)),
                vt100::Color::Idx(i) if i < 16 => Some(c.ansi(i)),
                vt100::Color::Idx(i) => Some(xterm_256(i)),
                vt100::Color::Rgb(r, g, b) => Some(Color32::from_rgb(r, g, b)),
            }
        };
        let sel_bg = c.accent.gamma_multiply(0.35);
        // Per row: resolve each cell's style, paint merged background runs,
        // then lay out merged text runs. Runs of same-styled ASCII share one
        // layout (a busy screen is thousands of cells); anything else gets its
        // own, placed at its cell so wide and fallback glyphs stay aligned.
        // A cell's text is borrowed from the screen: no allocation per cell.
        struct Cell<'a> {
            col: u16,
            text: &'a str,
            fg: Color32,
            bg: Option<Color32>,
            italic: bool,
            underline: bool,
            wide: bool,
        }
        let mut cells: Vec<Cell> = Vec::with_capacity(cols as usize);
        for r in 0..rows {
            let y = inner.top() + r as f32 * row_h;
            cells.clear();
            for col in 0..cols {
                let Some(cell) = screen.cell(r, col) else {
                    break;
                };
                if cell.is_wide_continuation() {
                    continue;
                }
                let (mut fg, mut bg) = (
                    color(cell.fgcolor(), true, cell.bold()).unwrap_or(c.text),
                    color(cell.bgcolor(), false, false),
                );
                if cell.inverse() {
                    let old_fg = fg;
                    fg = bg.unwrap_or(c.background);
                    bg = Some(old_fg);
                }
                if pane.is_selected(r, col) {
                    bg = Some(sel_bg);
                }
                // A program's colours made for the other kind of background
                // (Claude Code's on a light theme): readable all the same.
                if fg != c.text || bg.is_some() {
                    let under = bg.map_or(c.background, |b| {
                        let [r, g, bl, a] = b.to_srgba_unmultiplied();
                        crate::theme::mix(c.background, Color32::from_rgb(r, g, bl), a as f32 / 255.0)
                    });
                    fg = crate::theme::readable(fg, under, MIN_CONTRAST);
                }
                if cell.dim() {
                    fg = fg.gamma_multiply(0.6);
                }
                let text = cell.contents();
                cells.push(Cell {
                    col,
                    text: if text.is_empty() { " " } else { text },
                    fg,
                    bg,
                    italic: cell.italic(),
                    underline: cell.underline(),
                    wide: cell.is_wide(),
                });
            }
            let x_of = |col: u16| inner.left() + col as f32 * char_w;
            // Backgrounds.
            for run in cells.chunk_by(|a, b| a.bg == b.bg) {
                let (Some(first), Some(last)) = (run.first(), run.last()) else { continue };
                if let Some(bg) = first.bg {
                    let end = last.col + if last.wide { 2 } else { 1 };
                    p.rect_filled(
                        Rect::from_x_y_ranges(x_of(first.col)..=x_of(end), y..=y + row_h),
                        0.0,
                        bg,
                    );
                }
            }
            // Text.
            let simple = |k: &Cell| k.text.is_ascii() && !k.wide;
            let style = |k: &Cell| (k.fg, k.italic, k.underline);
            for run in cells.chunk_by(|a, b| simple(a) && simple(b) && style(a) == style(b)) {
                let Some(first) = run.first() else { continue };
                let text: String = run.iter().map(|k| k.text).collect();
                if !text.trim().is_empty() || first.underline {
                    let mut fmt = egui::TextFormat::simple(font.clone(), first.fg);
                    fmt.italics = first.italic;
                    if first.underline {
                        fmt.underline = Stroke::new(1.0, first.fg);
                    }
                    let g = ui.fonts_mut(|f| f.layout_job(LayoutJob::single_section(text, fmt)));
                    p.galley(
                        pos2(x_of(first.col), y + (row_h - g.size().y) / 2.0),
                        g,
                        first.fg,
                    );
                }
            }
        }
        if !screen.hide_cursor() && pane.scroll_offset() == 0 && !pane.copy_mode() {
            let (cr, cc) = screen.cursor_position();
            let r = Rect::from_min_size(
                pos2(
                    inner.left() + cc as f32 * char_w,
                    inner.top() + cr as f32 * row_h,
                ),
                vec2(char_w, row_h),
            );
            if keyboard {
                p.rect_filled(r, 1.0, c.accent.gamma_multiply(0.85));
                let ch = screen
                    .cell(cr, cc)
                    .map(|cell| cell.contents().to_string())
                    .unwrap_or_default();
                if !ch.is_empty() {
                    p.text(
                        r.center(),
                        Align2::CENTER_CENTER,
                        ch,
                        font.clone(),
                        c.background,
                    );
                }
            } else {
                p.rect_stroke(r, 1.0, Stroke::new(1.0, c.text_subtle), StrokeKind::Inside);
            }
        }
        if let Some((cr, cc)) = pane.copy_cursor() {
            let r = Rect::from_min_size(
                pos2(
                    inner.left() + cc as f32 * char_w,
                    inner.top() + cr as f32 * row_h,
                ),
                vec2(char_w, row_h),
            );
            p.rect_stroke(r, 1.0, Stroke::new(1.5, c.accent), StrokeKind::Inside);
        }
        // A link: faint underline, then (once the pointer rests) how to open
        // it; with ⌘ held, a bold one.
        let link_mod_key = if crate::keymap::mac_keys() { "⌘" } else { "Ctrl" };
        for ((r, col), held) in [(hover_link, true), (plain_link, false)]
            .into_iter()
            .filter_map(|(at, held)| Some((at?, held)))
        {
            // Every row the link runs over, not only the one under the pointer.
            let mut spans = crate::terminalpane::url_rows_at(&screen, r, col);
            if spans.is_empty() {
                spans = file_here.as_ref().map(|f| f.2.clone()).unwrap_or_default();
            }
            if spans.is_empty() {
                continue;
            }
            let what = match &file_here {
                Some((path, at, _)) => {
                    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    match at {
                        Some((line, _)) => format!("{link_mod_key}-click to open {name} at line {line}"),
                        None if crate::app::files::viewed(path) && !self.remote_pass => format!("{link_mod_key}-click to open {name} in its app"),
                        None => format!("{link_mod_key}-click to open {name}"),
                    }
                }
                None => format!("{link_mod_key}-click to open this link{all_links}"),
            };
            let stroke = if held {
                Stroke::new(1.5, c.accent)
            } else {
                Stroke::new(1.0, c.accent.gamma_multiply(0.45))
            };
            for (row, span) in &spans {
                let y = inner.top() + (row + 1) as f32 * row_h - 2.0;
                let xs = inner.left() + span.start as f32 * char_w..=inner.left() + span.end as f32 * char_w;
                p.hline(xs, y, stroke);
            }
            if !held {
                if ui.input(|i| i.pointer.time_since_last_movement()) > 0.4 {
                    egui::Tooltip::always_open(
                        ui.ctx().clone(),
                        ui.layer_id(),
                        ui.scope_id().with("link-hint"),
                        egui::PopupAnchor::Pointer,
                    )
                    .show(|ui| ui.label(what));
                } else {
                    ui.ctx().request_repaint_after(std::time::Duration::from_millis(450));
                }
            }
        }
        drop(screen);
        if let Some(url) = link {
            self.offer_url(url);
        }
        if let Some((path, at, _)) = file_link {
            self.open_terminal_file(&path, at);
        }
        // Scrolled up: where in the history (a thin bar at the edge), and how
        // much is below, which a click goes back to (as typing does).
        let bottom_key = self.tip_keys(Command::TerminalBottom);
        if let Some(t) = self.terminals.get_mut(i)
            && t.pane.scroll_offset() > 0
        {
            let (below, history) = t.pane.scroll_extent();
            let (h, all) = (inner.height(), (history + rows as usize).max(1) as f32);
            let thumb_h = (h * rows as f32 / all).max(16.0 * s);
            let top = inner.top() + (h - thumb_h) * (history - below.min(history)) as f32 / history.max(1) as f32;
            let bar = Rect::from_min_size(pos2(rect.right() - 5.0 * s, top), vec2(3.0 * s, thumb_h));
            p.rect_filled(bar, 1.5 * s, c.text_subtle.gamma_multiply(0.6));
            let text = format!("↓  {below} line{} below", if below == 1 { "" } else { "s" });
            let g = ui.fonts_mut(|f| f.layout_no_wrap(text.clone(), FontId::proportional(12.0 * s), c.text));
            // In the corner, where lines are seldom long.
            let size = g.size() + vec2(20.0 * s, 10.0 * s);
            let pill = Rect::from_min_size(inner.right_bottom() - size - vec2(8.0 * s, 4.0 * s), size);
            let r = ui.interact(pill, ui.scope_id().with(("terminal-below", i)), Sense::click());
            r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &text));
            let fill = if r.hovered() { c.hover } else { c.elevated };
            p.rect(pill, pill.height() / 2.0, fill, Stroke::new(1.0, c.border), StrokeKind::Inside);
            p.galley(pill.center() - g.size() / 2.0, g, c.text);
            if r.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if r.on_hover_text(format!("Back to the bottom (typing goes there too){bottom_key}")).clicked() {
                t.pane.scroll_to_bottom();
            }
        }
        // Right-click: copy what's selected, or paste. Each with its key
        // only where that key gets past the shell (off macOS ^C is the
        // shell's interrupt, so Copy shows none there).
        let selected = self.terminals.get(i).is_some_and(|t| t.pane.selection_active());
        let reaches = |c: Command| {
            self.config.keymap.combo_for(c).filter(|k| {
                let (key, m) = k.chord();
                !crate::terminal::belongs_to_shell(key, m) || crate::terminal::passes_the_shell(c)
            })
        };
        let mut pick = None;
        resp.context_menu(|ui| {
            let menu = [vec![(Command::Copy, "Copy", selected), (Command::Paste, "Paste", true)]];
            pick = command_menu(ui, &menu, &|c| reaches(c).map(|k| k.label()));
        });
        (clicked || pick.is_some(), pick)
    }

    /// Ticking several rows (see `Mode::multi`): space (with nothing typed)
    /// flips the selected one, ⇥ / ⇧⇥ flip it and move down / up, ⇧↓ / ⇧↑
    /// tick on the way.
    fn tick_keys(&mut self, ctx: &egui::Context, empty: bool) {
        let Some(pal) = &mut self.palette else { return };
        let shift = Modifiers::SHIFT;
        let (space, tab, back, down, up) = ctx.input_mut(|i| {
            let space = empty && i.consume_key(Modifiers::NONE, Key::Space);
            if space {
                // Not a space in the search box too.
                i.events.retain(|e| !matches!(e, egui::Event::Text(t) if t == " "));
            }
            (
                space,
                i.consume_key(Modifiers::NONE, Key::Tab),
                i.consume_key(shift, Key::Tab),
                i.consume_key(shift, Key::ArrowDown),
                i.consume_key(shift, Key::ArrowUp),
            )
        });
        let at = pal.selected;
        if space || tab || back {
            pal.toggle_tick(at);
        }
        if tab || back {
            pal.step(if tab { 1 } else { -1 });
        }
        if down || up {
            pal.extend_tick(if down { 1 } else { -1 });
        }

    }

    /// Keys that only mean something in one kind of list. Returns true when
    /// the palette closed.
    fn palette_mode_keys(&mut self, ctx: &egui::Context, mode: Mode) -> bool {
        // Keyboard Shortcuts waiting for a key: the next press is it.
        if self.capturing() {
            let press = ctx.input_mut(|i| {
                // The chord's key, not the ⌘ or ⇧ pressed on the way to it.
                let press = i.events.iter().find_map(|e| match e {
                    egui::Event::Key {
                        key,
                        physical_key,
                        pressed: true,
                        modifiers,
                        ..
                    } if !crate::keymap::is_modifier(physical_key.unwrap_or(*key)) => {
                        Some((*key, *physical_key, *modifiers))
                    }
                    _ => None,
                });
                i.events.retain(|e| {
                    !matches!(
                        e,
                        egui::Event::Key { .. } | egui::Event::Text(_) | egui::Event::Paste(_)
                    )
                });
                press
            });
            if let Some((key, physical, m)) = press
                && let Some(command) = self.palette.as_mut().and_then(|p| p.capture.take())
                && key != Key::Escape
            {
                self.record_binding(
                    command,
                    crate::keymap::Combo::from_press(key, physical, m),
                    ctx,
                );
            }
            return false;
        }
        let empty = self.palette.as_ref().is_some_and(|p| p.query.is_empty());
        let cmd_shift = Modifiers::COMMAND | Modifiers::SHIFT;
        if mode.multi() {
            self.tick_keys(ctx, empty);
        }
        // A folder's ⌘↵: a terminal there, not the folder.
        if matches!(mode, Mode::Open | Mode::Folders) && ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Enter)) {
            self.open_as_terminals(ctx);
            return self.palette.is_none();
        }
        match mode {
            Mode::Todos => {
                // A pasted list: one task per line.
                let list = ctx.input_mut(|i| {
                    let at = i.events.iter().position(
                        |e| matches!(e, egui::Event::Paste(t) if t.trim().contains('\n')),
                    )?;
                    match i.events.remove(at) {
                        egui::Event::Paste(t) => Some(t),
                        _ => None,
                    }
                });
                if let Some(list) = list {
                    self.todo_add(&list);
                }
                let (clear, delete, edit) = ctx.input_mut(|i| {
                    (
                        i.consume_key(cmd_shift, Key::Backspace),
                        empty && i.consume_key(Modifiers::COMMAND, Key::Backspace),
                        i.consume_key(Modifiers::COMMAND, Key::E),
                    )
                });
                if clear || delete {
                    self.todo_remove(clear);
                }
                if edit {
                    self.todo_edit_file(ctx);
                    return true;
                }
            }
            Mode::Open if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::S)) => self.sort_open_list(ctx),
            Mode::Clipboard => {
                let clear = ctx.input_mut(|i| empty && i.consume_key(Modifiers::COMMAND, Key::Backspace));
                if clear {
                    self.clip_clear();
                }
            }
            Mode::Settings => {
                let (left, right) = ctx.input_mut(|i| {
                    (
                        i.consume_key(Modifiers::NONE, Key::ArrowLeft),
                        i.consume_key(Modifiers::NONE, Key::ArrowRight),
                    )
                });
                if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Backspace)) {
                    self.reset_setting(ctx);
                }
                if let (true, Some(Pick::Setting(set))) = (
                    left || right,
                    self.palette
                        .as_ref()
                        .and_then(|p| p.selected_pick().cloned()),
                ) {
                    self.change_setting(set, if right { 1 } else { -1 }, ctx);
                }
            }
            Mode::Keybindings => {
                let (reset, into) = ctx.input_mut(|i| {
                    (
                        i.consume_key(Modifiers::COMMAND, Key::Backspace),
                        i.consume_key(Modifiers::NONE, Key::Tab) || (empty && i.consume_key(Modifiers::NONE, Key::ArrowRight)),
                    )
                });
                if reset {
                    self.reset_binding(ctx);
                }
                // → (or ⇥): where its keys work.
                if into && let Some(Pick::Binding(c)) = self.palette.as_ref().and_then(|p| p.selected_pick().cloned()) {
                    self.open_where(c, ctx);
                    return true;
                }
            }
            // ⌘⌫ on a theme of your own: deleted.
            Mode::Themes => {
                if let Some(name) = self.selected_own_theme()
                    && ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Backspace))
                {
                    self.delete_theme(&name, ctx);
                }
            }
            Mode::Where => {
                self.sync_places(ctx);
                let (reset, back) = ctx.input_mut(|i| {
                    (
                        i.consume_key(Modifiers::COMMAND, Key::Backspace),
                        i.consume_key(Modifiers::NONE, Key::Escape) || (empty && i.consume_key(Modifiers::NONE, Key::ArrowLeft)),
                    )
                });
                if reset {
                    self.reset_places(ctx);
                }
                // Back to the shortcut, in Keyboard Shortcuts.
                if back {
                    let target = self.palette.as_ref().and_then(|p| p.target);
                    self.open_palette(Mode::Keybindings, ctx);
                    if let Some(p) = &mut self.palette
                        && let Some(at) = p.items.iter().position(|it| Some(&it.pick) == target.map(Pick::Binding).as_ref())
                    {
                        p.selected = at;
                    }
                    return true;
                }
            }
            Mode::Folders => {
                // ⇥ into the selected folder, ⇧⇥ up out of the one typed.
                let (up, into) = ctx.input_mut(|i| {
                    (i.consume_key(Modifiers::SHIFT, Key::Tab), i.consume_key(Modifiers::NONE, Key::Tab))
                });
                let Some(pal) = &mut self.palette else { return false };
                let home = crate::config::home().unwrap_or_default();
                let to = match pal.selected_pick() {
                    Some(Pick::Folder(dir)) if into => Some(dir.clone()),
                    _ if up => {
                        let (dir, filter) = crate::palette::folder_query(&pal.query, &home);
                        // With a name half typed, ⇧⇥ first drops the name.
                        if filter.is_empty() { dir.parent().map(std::path::Path::to_path_buf) } else { Some(dir) }
                    }
                    _ => None,
                };
                if let Some(to) = to {
                    pal.query = crate::app::folder_text(&to);
                    pal.to_end = true;
                    pal.selected = 0;
                    pal.scroll = 0;
                    self.refresh_items();
                }
            }
            _ => {}
        }
        false
    }

    /// Notifications, stacked in the bottom-right corner; they fade out.
    fn toasts_ui(&self, ctx: &egui::Context) {
        // The F1 sheet reaches the corner; toasts would sit on top of it.
        if self.toasts.is_empty() || self.help {
            return;
        }
        let pt = self.paint();
        let (c, s) = (&pt.c, pt.s);
        let screen = ctx.content_rect();
        let p = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Tooltip,
            egui::Id::unique("toasts"),
        ));
        let mut bottom = screen.bottom() - 26.0 * s - 12.0 * s;
        let mut next_change = std::time::Duration::from_secs(60);
        for t in self.toasts.iter().rev() {
            let age = t.born.elapsed();
            let left = t.ttl().saturating_sub(age);
            let fade_in = (age.as_secs_f32() / 0.15).min(1.0);
            let fade_out = (left.as_secs_f32() / 0.4).min(1.0);
            let alpha = fade_in.min(fade_out);
            next_change = next_change.min(if alpha < 1.0 {
                std::time::Duration::ZERO
            } else {
                left.saturating_sub(std::time::Duration::from_millis(400))
            });

            let (glyph, tint) = if t.error {
                (icon::ERROR, c.error)
            } else {
                (icon::CHECK, c.accent)
            };
            let text = p.layout(
                t.msg.clone(),
                pt.font(13.0, Weight::Regular),
                c.text.gamma_multiply(alpha),
                360.0 * s,
            );
            let pad = vec2(14.0 * s, 10.0 * s);
            let size = vec2(text.size().x + 26.0 * s, text.size().y.max(18.0 * s)) + pad * 2.0;
            let rise = (1.0 - fade_in) * 8.0 * s;
            let rect = Rect::from_min_size(
                pos2(screen.right() - 16.0 * s - size.x, bottom - size.y + rise),
                size,
            );
            p.add(
                egui::Shadow {
                    offset: [0, 6],
                    blur: 24,
                    spread: 0,
                    color: Color32::from_black_alpha((60.0 * alpha) as u8),
                }
                .as_shape(rect, 10.0 * s),
            );
            p.rect(
                rect,
                10.0 * s,
                c.elevated.gamma_multiply(alpha),
                Stroke::new(
                    1.0,
                    if t.error { c.error } else { c.border }.gamma_multiply(alpha),
                ),
                StrokeKind::Inside,
            );
            p.text(
                pos2(rect.left() + pad.x, rect.top() + pad.y + 9.0 * s),
                Align2::LEFT_CENTER,
                glyph,
                pt.font(14.0, Weight::Regular),
                tint.gamma_multiply(alpha),
            );
            p.galley(
                pos2(rect.left() + pad.x + 26.0 * s, rect.top() + pad.y),
                text,
                c.text,
            );
            bottom = rect.top() - 8.0 * s;
        }
        ctx.request_repaint_after(next_change.max(std::time::Duration::from_millis(16)));
    }

    /// F1: every shortcut, with the ones for where you are first.
    fn help_ui(&mut self, ctx: &egui::Context) {
        let close_combo = self.config.keymap.combo_for(Command::Help);
        let close = ctx.input_mut(|i| {
            let hit = i.events.iter().any(|e| match e {
                egui::Event::Key {
                    key: Key::Escape,
                    pressed: true,
                    ..
                } => true,
                egui::Event::Key {
                    key,
                    physical_key,
                    pressed: true,
                    modifiers,
                    ..
                } => close_combo.is_some_and(|k| {
                    crate::keymap::Combo::from_press(*key, *physical_key, *modifiers) == k
                }),
                _ => false,
            });
            let enter = i.key_pressed(Key::Enter);
            i.events.retain(|e| {
                !matches!(
                    e,
                    egui::Event::Key { .. } | egui::Event::Text(_) | egui::Event::Paste(_)
                )
            });
            (hit, enter)
        });
        let (close, customize_key) = close;
        if customize_key {
            self.help = false;
            return self.open_palette(Mode::Keybindings, ctx);
        }
        if close {
            self.help = false;
            return;
        }
        let pt = self.paint();
        let (c, s) = (&pt.c, pt.s);
        let screen = ctx.content_rect();
        let (here, extra, groups) = self.help_context();
        let sections = help_sections(&self.config.keymap);
        let keys = |cmd: Command| {
            self.config
                .keymap
                .combo_for(cmd)
                .map(|k| k.caps())
                .unwrap_or_default()
        };

        ctx.layer_painter(egui::LayerId::new(
            egui::Order::Middle,
            egui::Id::unique("help-backdrop"),
        ))
        .rect_filled(
            screen,
            0.0,
            Color32::from_black_alpha(if self.config.theme.dark { 110 } else { 50 }),
        );
        // At most 70% of the window either way; the list scrolls.
        let width = (880.0 * s).min(screen.width() * 0.7 - 2.0);
        let height = screen.height() * 0.7 - 2.0 - 44.0 * s;
        let pos = pos2(
            screen.center().x - width / 2.0,
            screen.top() + screen.height() * 0.15,
        );
        let mut customize = false;
        egui::Area::new(egui::Id::unique("help"))
            .order(egui::Order::Foreground)
            .fixed_pos(pos)
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(c.elevated)
                    .stroke(Stroke::new(1.0, c.border))
                    .corner_radius(14.0 * s)
                    .inner_margin(egui::Margin::same((22.0 * s) as i8))
                    .shadow(egui::Shadow {
                        offset: [0, 16],
                        blur: 48,
                        spread: 0,
                        color: Color32::from_black_alpha(90),
                    })
                    .show(ui, |ui| {
                        ui.set_width(width - 44.0 * s);
                        ui.set_max_height(height);
                        ui.spacing_mut().item_spacing = vec2(8.0 * s, 4.0 * s);
                        // Narrow (a phone): one column, the button under the title.
                        let narrow = width < 560.0 * s;
                        let change = |ui: &mut egui::Ui| {
                            let b = egui::Button::new(
                                egui::RichText::new("Change shortcuts…  ↵")
                                    .font(pt.font(12.5, Weight::Medium))
                                    .color(c.text),
                            )
                            .fill(c.surface)
                            .stroke(Stroke::new(1.0, c.border))
                            .corner_radius(7.0 * s);
                            ui.add(b).clicked()
                        };
                        let esc = |ui: &mut egui::Ui| {
                            ui.label(
                                egui::RichText::new("esc")
                                    .font(pt.font(12.0, Weight::Regular))
                                    .color(c.text_subtle),
                            )
                        };
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(icon::KEYBOARD)
                                    .font(pt.font(18.0, Weight::Regular))
                                    .color(c.accent),
                            );
                            ui.label(
                                egui::RichText::new("Keyboard Shortcuts")
                                    .font(pt.font(17.0, Weight::SemiBold))
                                    .color(c.text),
                            );
                            if !narrow {
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        esc(ui);
                                        customize = change(ui);
                                    },
                                );
                            }
                        });
                        if narrow {
                            ui.add_space(4.0 * s);
                            ui.horizontal(|ui| {
                                customize = change(ui);
                                esc(ui);
                            });
                        }
                        ui.add_space(10.0 * s);
                        egui::ScrollArea::vertical()
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                // Where you are: its own keys first, on a tinted card.
                                egui::Frame::NONE
                                    .fill(c.accent.gamma_multiply(0.07))
                                    .stroke(Stroke::new(1.0, c.accent.gamma_multiply(0.35)))
                                    .corner_radius(10.0 * s)
                                    .inner_margin(egui::Margin::same((14.0 * s) as i8))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "HERE · {}",
                                                here.to_uppercase()
                                            ))
                                            .font(pt.font(11.0, Weight::SemiBold))
                                            .color(c.accent),
                                        );
                                        ui.add_space(4.0 * s);
                                        let mut rows: Vec<(String, Vec<String>)> = extra
                                            .iter()
                                            .map(|(k, what)| {
                                                (what.to_string(), vec![k.to_string()])
                                            })
                                            .collect();
                                        for (title, list) in &sections {
                                            if groups.contains(title) {
                                                rows.extend(
                                                    list.iter().map(|(cmd, t)| {
                                                        (t.to_string(), keys(*cmd))
                                                    }),
                                                );
                                            }
                                        }
                                        help_rows(ui, &pt, &rows);
                                    });
                                ui.add_space(14.0 * s);
                                let (left, right): (Vec<_>, Vec<_>) =
                                    sections.iter().enumerate().partition(|(i, _)| i % 2 == 0);
                                ui.columns(if narrow { 1 } else { 2 }, |cols| {
                                    // One column: every section, in order.
                                    let halves = if narrow {
                                        let mut all: Vec<_> = left.into_iter().chain(right).collect();
                                        all.sort_by_key(|(i, _)| *i);
                                        vec![all]
                                    } else {
                                        vec![left, right]
                                    };
                                    for (col, half) in cols.iter_mut().zip(halves) {
                                        for (_, (title, list)) in half {
                                            col.label(
                                                egui::RichText::new(title.to_uppercase())
                                                    .font(pt.font(11.0, Weight::SemiBold))
                                                    .color(c.text_subtle),
                                            );
                                            let rows: Vec<(String, Vec<String>)> = list
                                                .iter()
                                                .map(|(cmd, t)| (t.to_string(), keys(*cmd)))
                                                .collect();
                                            help_rows(col, &pt, &rows);
                                            col.add_space(14.0 * s);
                                        }
                                    }
                                });
                            });
                    });
            });
        if customize {
            self.help = false;
            self.open_palette(Mode::Keybindings, ctx);
        }
    }

    /// The F1 sheet's "here" card: a name for where the keyboard is, the keys
    /// that only work there, and which command sections belong with it.
    fn help_context(
        &self,
    ) -> (
        &'static str,
        Vec<(&'static str, &'static str)>,
        Vec<&'static str>,
    ) {
        let mode = self.palette.as_ref().map(|p| p.mode);
        match mode {
            Some(Mode::Todos) => (
                "To-do list",
                vec![
                    ("↵", "Add what you typed, or tick the selected task"),
                    ("⌘⌫", "Delete the selected task"),
                    ("⇧⌘⌫", "Clear finished tasks"),
                    ("⌘E", "Edit the list as a text file"),
                    ("⌘V", "Paste a list — one task per line"),
                ],
                vec![],
            ),
            Some(Mode::Clipboard) => (
                "Clipboard history",
                vec![
                    ("↵", "Paste where you were (the selected ones, if any)"),
                    ("space  ⇥", "Select entries to paste several"),
                    ("⇧↑  ⇧↓", "Select a range of them"),
                    ("⌘-click  ⇧-click", "Select one, or a range"),
                    ("⌘⌫", "Clear the history"),
                ],
                vec![],
            ),
            Some(Mode::Open) => (
                "Open",
                vec![
                    ("↵", "Open the folder (the selected ones, if any, each in its own window)"),
                    ("⌘↵", "Open a terminal in it instead (the selected ones side by side, in their order)"),
                    ("space  ⇥", "Select folders, numbered in the order they'll open"),
                    ("⇧↑  ⇧↓", "Select a range of them"),
                    ("⌘-click  ⇧-click", "Select one, or a range"),
                    ("⌘S", "Sort by name, or by when last used"),
                ],
                vec![],
            ),
            Some(Mode::Folders) => (
                "Browse to a folder",
                vec![
                    ("↵", "Open the selected folder"),
                    ("⌘↵", "Open a terminal in it instead"),
                    ("⇥", "Go into it, to list its folders"),
                    ("⇧⇥", "Go up a folder"),
                    ("~/", "Start from your home folder"),
                ],
                vec![],
            ),
            Some(Mode::Keybindings) => (
                "Keyboard Shortcuts",
                vec![
                    ("↵", "Record a new shortcut"),
                    ("→", "Where it works"),
                    ("⌘⌫", "Back to the default"),
                ],
                vec![],
            ),
            Some(Mode::Where) => (
                "Where a Shortcut Works",
                vec![
                    ("space ↵", "Tick or untick a place"),
                    ("⌘⌫", "Back to the default"),
                    ("esc", "Back to Keyboard Shortcuts"),
                ],
                vec![],
            ),
            Some(Mode::Settings) => (
                "Settings",
                vec![
                    ("← →", "Change the value"),
                    ("↵", "Next value, or open the picker"),
                    ("⌘⌫", "Back to the default"),
                ],
                vec![],
            ),
            Some(_) => (
                "Palette",
                vec![("↑ ↓", "Move"), ("↵", "Choose"), ("esc", "Close")],
                vec![],
            ),
            None if self.terminal_focused() => (
                "Terminal",
                vec![
                    ("⌘-click", "Open a link (asks first)"),
                    ("⇧-drag", "Select, even when a program uses the mouse"),
                    ("⌘C  ⌘V", "Copy the selection, paste"),
                    ("⌃C  ⌃R …", "Go straight to the shell"),
                    ("drop a file", "Types its path"),
                ],
                vec!["Terminals"],
            ),
            None if self.focus == Focus::Sidebar && self.sidebar_shown() => (
                "Sidebar",
                vec![
                    ("type", "Search files and folders by name (↑ ↓ ↵ pick one)"),
                    ("↑ ↓", "Move"),
                    ("← →", "Fold / unfold a folder"),
                    ("↵", "Open the file and go to it"),
                    ("space", "Open the file, stay in the tree"),
                    ("right-click", "New, rename, reveal, open in terminal, copy path, trash"),
                    ("esc", "Back to the editor"),
                ],
                vec!["Files"],
            ),
            None if self.focus == Focus::Find => (
                "Find bar",
                vec![
                    ("↵  ⇧↵", "Next / previous match"),
                    ("↵  ⇧↵", "In Replace: replace one / all"),
                    ("⇥", "Switch fields"),
                    ("esc", "Close"),
                ],
                vec![],
            ),
            None if self.active.is_some() => (
                "Editor",
                vec![
                    ("⇧ + arrows", "Select"),
                    ("⌥ ← →", "Move by word"),
                    ("⌘ ← →", "Start / end of line"),
                    ("⇥  ⇧⇥", "Indent / outdent"),
                    ("double / triple click", "Select word / line"),
                    ("esc", "Back to one cursor"),
                    ("right-click", "Edit, find, lines, cursors, save: each with its key"),
                ],
                vec!["Editing"],
            ),
            None => (
                "Welcome",
                vec![("↑ ↓  ↵", "Pick an action")],
                vec!["General"],
            ),
        }
    }

    /// The palette overlay: dimmed backdrop, search box, results, key hints.
    fn palette_ui(&mut self, ctx: &egui::Context) {
        let Some(mode) = self.palette.as_ref().map(|p| p.mode) else {
            return;
        };
        let pt = self.paint();
        let (c, s) = (&pt.c, pt.s);
        let screen = ctx.content_rect();
        let searching = self.searching();
        let search_summary = self.search_summary();
        let build = self.config.settings.search_ignored;
        let footer = self.palette_footer(mode);
        let no_match_hint = match self.ignored_hint() {
            Some(hint) => format!("No matches — {hint}"),
            None => "No matches".to_string(),
        };

        if self.palette_mode_keys(ctx, mode) {
            return;
        }
        let todo_summary = self.todo_summary();
        let conflicts = if mode == Mode::Keybindings {
            crate::keymap::COMMANDS
                .iter()
                .filter(|c| !self.config.keymap.conflicts(c.command).is_empty())
                .count()
        } else {
            0
        };
        let capture_title = self
            .palette
            .as_ref()
            .and_then(|p| p.capture)
            .and_then(|c| crate::keymap::COMMANDS.iter().find(|i| i.command == c))
            .map(|i| i.title);

        // A list never acts on keys from the moment it opened: those were
        // meant for whatever opened it (they're used up all the same).
        let fresh = self
            .palette
            .as_ref()
            .is_some_and(|p| p.opened == ctx.cumulative_frame_nr());
        // Navigation keys, taken before the search box can see them.
        let (up, down, enter, esc) = ctx.input_mut(|i| {
            let mut k = |key| i.consume_key(Modifiers::NONE, key);
            (k(Key::ArrowUp), k(Key::ArrowDown), k(Key::Enter), k(Key::Escape))
        });
        let (up, down, enter, esc) = if fresh {
            (false, false, false, false)
        } else {
            (up, down, enter, esc)
        };
        // With rows ticked, esc lets go of them first.
        if esc && let Some(p) = self.palette.as_mut().filter(|p| !p.ticked.is_empty()) {
            p.ticked.clear();
            p.tick_from = None;
        } else if esc {
            return self.close_palette(false, ctx);
        }
        if up || down {
            if let Some(p) = &mut self.palette {
                p.step(if up { -1 } else { 1 });
            }
            self.palette_moved(ctx);
        }
        if enter {
            return self.palette_accept(ctx);
        }

        let backdrop =
            egui::LayerId::new(egui::Order::Middle, egui::Id::unique("palette-backdrop"));
        let dim = Color32::from_black_alpha(if self.config.theme.dark { 90 } else { 40 });
        ctx.layer_painter(backdrop).rect_filled(screen, 0.0, dim);

        // Lists you browse get most of the window (70% each way); short
        // pickers stay compact, so a theme or font previews around them.
        let big = !matches!(
            mode,
            Mode::Themes
                | Mode::UiFonts
                | Mode::CodeFonts
                | Mode::Line
                | Mode::Terminals
                | Mode::Links
        );
        let row_h = 36.0 * s;
        let (bar_h, foot_h) = (48.0 * s, 36.0 * s);
        // Never more than 70% of the window either way; the list scrolls.
        let max_h = screen.height() * 0.7 - 2.0; // the border is outside
        let (width, top) = if big {
            (
                screen.width() * 0.7 - 2.0,
                screen.top() + (screen.height() - max_h) / 2.0,
            )
        } else {
            (
                (620.0 * s).min(screen.width() * 0.7 - 2.0),
                screen.top() + (64.0 * s).min(screen.height() * 0.15),
            )
        };
        let pos = pos2(screen.center().x - width / 2.0, top);
        let (mut moved, mut accept, mut query_changed) = (false, false, false);
        let mut delete: Option<String> = None;
        let own_themes: Vec<String> = self.config.themes.iter().filter(|t| t.file.is_some()).map(|t| t.name.clone()).collect();
        let delete_key = if crate::keymap::mac_keys() { "  ⌘⌫" } else { "  Ctrl+Backspace" };

        let area = egui::Area::new(egui::Id::unique("palette"))
            .order(egui::Order::Foreground)
            .fixed_pos(pos);
        let inner = area.show(ctx, |ui| {
            let frame = egui::Frame::NONE
                .fill(c.elevated)
                .stroke(Stroke::new(1.0, c.border))
                .corner_radius(12.0 * s)
                .shadow(egui::Shadow {
                    offset: [0, 12],
                    blur: 40,
                    spread: 0,
                    color: Color32::from_black_alpha(70),
                });
            frame.show(ui, |ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                // Footer layout first: its height sets how many rows fit.
                // The keys, in a grid spread over the full width: as many
                // columns as fit, each as wide as its widest hint, the
                // spare room shared out between them.
                let hints: Vec<Hint> = footer.into_iter().filter(|h| h.1 != "│").collect();
                let room = width - 36.0 * s;
                let widths: Vec<f32> = hints
                    .iter()
                    .map(|h| pt.key_hints(ui, None, std::slice::from_ref(h), 12.0, Pos2::ZERO))
                    .collect();
                let col_widths = |cols: usize| -> Vec<f32> {
                    (0..cols)
                        .map(|c| {
                            widths
                                .iter()
                                .skip(c)
                                .step_by(cols)
                                .fold(0.0, |a: f32, w| a.max(*w))
                        })
                        .collect()
                };
                let min_gap = 24.0 * s;
                let cols = (1..=hints.len())
                    .rev()
                    .find(|&n| col_widths(n).iter().sum::<f32>() + min_gap * (n - 1) as f32 <= room)
                    .unwrap_or(1);
                // Balanced rows: 6 hints that fit 5 across go 3 and 3, not 5 and 1.
                let lines = hints.len().div_ceil(cols).max(1);
                let cols = hints.len().div_ceil(lines).max(1);
                let col_w = col_widths(cols);
                let used: f32 = col_w.iter().sum();
                let gap = if cols > 1 {
                    ((room - used) / (cols - 1) as f32).min(96.0 * s)
                } else {
                    0.0
                };
                let x0 = 18.0 * s + (room - used - gap * (cols - 1) as f32) / 2.0;
                let line_h = 28.0 * s;
                let foot_total = foot_h + line_h * (lines - 1) as f32;
                let fit = ((max_h - bar_h - foot_total - 12.0 * s) / row_h).floor().max(1.0) as usize;
                let rows = if big { fit } else { fit.min(PALETTE_ROWS) };
                let Some(pal) = &mut self.palette else { return };

                // Search box.
                let (bar, _) = ui.allocate_exact_size(vec2(width, bar_h), Sense::hover());
                let icon_pos = pos2(bar.left() + 18.0 * s, bar.center().y);
                ui.painter().text(
                    icon_pos,
                    Align2::LEFT_CENTER,
                    icon::SEARCH,
                    pt.font(16.0, Weight::Regular),
                    c.text_subtle,
                );
                // How many there are, at the search box's end.
                let count = if mode == Mode::Search && !pal.query.is_empty() && !searching {
                    search_summary.clone()
                } else if pal.items.len() > rows {
                    format!("{} results", pal.items.len())
                } else {
                    String::new()
                };
                let count = match mode {
                    Mode::Search if build => {
                        format!("{count}  + ignored files").trim().to_string()
                    }
                    Mode::Todos => todo_summary.clone(),
                    m if m.multi() && m != Mode::Where && !pal.ticked.is_empty() => {
                        format!("{} selected", pal.ticked.len())
                    }
                    // Whose places these are.
                    Mode::Where => {
                        let title = crate::keymap::COMMANDS.iter().find(|i| Some(i.command) == pal.target).map_or("", |i| i.title);
                        format!("{title} · saved to keybindings.json")
                    }
                    Mode::Settings => "saved to settings.json".into(),
                    Mode::Keybindings if conflicts > 0 => format!("{conflicts} clashing"),
                    _ => count,
                };
                let count_r = ui.painter().text(
                    pos2(bar.right() - 18.0 * s, bar.center().y),
                    Align2::RIGHT_CENTER,
                    count,
                    pt.font(12.5, Weight::Regular),
                    c.text_subtle,
                );
                let edit_rect = Rect::from_min_max(
                    pos2(bar.left() + 46.0 * s, bar.top()),
                    pos2(count_r.left() - 16.0 * s, bar.bottom()),
                );
                let hint = egui::RichText::new(mode.placeholder())
                    .color(c.text_subtle)
                    .font(pt.font(15.0, Weight::Regular));
                let edit = egui::TextEdit::singleline(&mut pal.query)
                    .frame(egui::Frame::NONE)
                    .font(pt.font(15.0, Weight::Regular))
                    .text_color(c.text)
                    .hint_text(hint)
                    .align(Align2::LEFT_CENTER)
                    .desired_width(edit_rect.width());
                if let Some(title) = capture_title {
                    // Recording a shortcut: the box becomes the prompt.
                    let msg = format!("Press the new shortcut for {title}…");
                    ui.painter().text(
                        edit_rect.left_center(),
                        Align2::LEFT_CENTER,
                        msg,
                        pt.font(15.0, Weight::Medium),
                        c.accent,
                    );
                } else {
                    let resp = ui.put(edit_rect, edit);
                    resp.request_focus();
                    if std::mem::take(&mut pal.to_end)
                        && let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), resp.id)
                    {
                        let end = egui::text::CCursor::new(pal.query.chars().count());
                        state.cursor.set_char_range(Some(egui::text::CCursorRange::one(end)));
                        state.store(ui.ctx(), resp.id);
                    }
                    if resp.changed() {
                        // To-do's box is for new tasks, not a filter: keep the selection.
                        if mode != Mode::Todos {
                            pal.selected = 0;
                            pal.scroll = 0;
                        }
                        query_changed = true;
                    }
                }
                ui.painter().hline(
                    bar.x_range(),
                    bar.bottom() - 0.5,
                    Stroke::new(1.0, c.border),
                );

                // Results.
                pal.follow(rows);
                let shown = pal.items.len().saturating_sub(pal.scroll).min(rows);
                // A big list keeps its size as results come and go.
                let list_h = if big { rows } else { shown.max(1) } as f32 * row_h;
                let (list, list_resp) =
                    ui.allocate_exact_size(vec2(width, list_h + 12.0 * s), Sense::hover());
                let list = list.shrink(6.0 * s);
                if list_resp.hovered() {
                    let dy = ui.input(|i| i.smooth_scroll_delta.y);
                    let max = pal.items.len().saturating_sub(rows) as f32;
                    if dy.abs() > 0.5 {
                        pal.scroll =
                            (pal.scroll as f32 - (dy / row_h).round()).clamp(0.0, max) as usize;
                    }
                }
                if pal.items.is_empty() {
                    let msg = match mode {
                        Mode::Todos => "Nothing to do — type a task and press ↵",
                        Mode::Clipboard if pal.query.is_empty() => {
                            "Nothing copied yet — what you copy here shows up in this list"
                        }
                        Mode::Search
                            if !build && !pal.query.is_empty() && !searching =>
                        {
                            no_match_hint.as_str()
                        }
                        Mode::Search if pal.query.is_empty() => {
                            "Type to search every file in the project"
                        }
                        Mode::Search if searching => "Searching…",
                        Mode::Folders => "No folder here — ⇧⇥ goes up",
                        _ => "No matches",
                    };
                    ui.painter().text(
                        list.center(),
                        Align2::CENTER_CENTER,
                        msg,
                        pt.font(13.0, Weight::Regular),
                        c.text_subtle,
                    );
                }
                let row_rect = |n: usize| {
                    Rect::from_min_size(
                        pos2(list.left(), list.top() + n as f32 * row_h),
                        vec2(list.width(), row_h),
                    )
                };
                let pointer_moved = ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO);
                // Lists of several: a checkbox on the right of the row under
                // the pointer (on every row once one's ticked) picks it.
                let mut boxes: Vec<Option<bool>> = Vec::new();
                // Select Theme: a trash button on a theme of your own, under the pointer.
                let mut bins: Vec<Option<bool>> = Vec::new();
                for (n, idx) in (pal.scroll..pal.scroll + shown).enumerate() {
                    let r = ui.interact(
                        row_rect(n),
                        ui.scope_id().with(("palette-row", idx)),
                        Sense::click(),
                    );
                    let boxed = mode.multi() && pal.tickable(idx) && (ui.rect_contains_pointer(row_rect(n)) || !pal.ticked.is_empty() || mode == Mode::Where);
                    let check = boxed.then(|| {
                        let on = pal.is_ticked(idx);
                        let name = pal.items.get(idx).map_or("", |i| i.label.as_str());
                        let b = ui.interact(pt.checkbox_rect(row_rect(n)).expand(6.0 * s), ui.scope_id().with(("palette-check", idx)), Sense::click());
                        b.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, on, format!("Select {name}")));
                        b.on_hover_text(if on { "Deselect" } else { "Select, to do several at once" })
                    });
                    boxes.push(check.as_ref().map(|c| c.hovered()));
                    let own = match pal.items.get(idx).map(|it| &it.pick) {
                        Some(Pick::Theme(name)) if mode == Mode::Themes && own_themes.contains(name) => Some(name.clone()),
                        _ => None,
                    };
                    let bin = own.filter(|_| ui.rect_contains_pointer(row_rect(n))).map(|name| {
                        let b = ui.interact(pt.checkbox_rect(row_rect(n)).expand(6.0 * s), ui.scope_id().with(("palette-trash", idx)), Sense::click());
                        b.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Delete {name}")));
                        let b = b.on_hover_text(format!("Delete this theme (to the Trash){}", delete_key));
                        if b.clicked() {
                            delete = Some(name);
                        }
                        b.hovered()
                    });
                    bins.push(bin);
                    if let Some(check) = &check {
                        if check.hovered() && pointer_moved && pal.selected != idx {
                            pal.selected = idx;
                            moved = true;
                        }
                        if check.clicked() {
                            pal.toggle_tick(idx);
                            pal.selected = idx;
                        }
                    }
                    if r.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        // Only a moving pointer steals the selection from the keyboard.
                        if pointer_moved && pal.selected != idx {
                            pal.selected = idx;
                            moved = true;
                        }
                    }
                    if r.clicked() {
                        // ⌘-click ticks one, ⇧-click a run of them (in lists
                        // of several); a plain click opens.
                        let m = ui.input(|i| i.modifiers);
                        if mode.multi() && (m.command || m.shift) {
                            if m.shift {
                                pal.tick_range(idx);
                            } else {
                                pal.toggle_tick(idx);
                            }
                            pal.selected = idx;
                        } else {
                            pal.selected = idx;
                            accept = true;
                        }
                    }
                }
                let painter = ui.painter().clone();
                for (n, idx) in (pal.scroll..pal.scroll + shown).enumerate() {
                    let Some(item) = pal.items.get(idx) else { break };
                    let t = if idx == pal.selected { 1.0 } else { 0.0 };
                    let color = if item.dim { c.text_subtle } else { c.text };
                    // A font picker's row: the name in that font, once it's
                    // installed (`fonts::install`'s previews).
                    let preview = match &item.pick {
                        Pick::UiFont(n) | Pick::CodeFont(n) => Some(crate::fonts::preview_family(n)),
                        _ => None,
                    }
                    .filter(|f| ui.fonts(|x| x.definitions().families.contains_key(f)));
                    let label = match preview {
                        Some(f) => pt.label_in(&item.label, &item.matched, color, FontId::new(15.0 * s, f)),
                        None => pt.label(&item.label, &item.matched, color),
                    };
                    // A ticked row (lists of several) shows its place in the
                    // order they're done in.
                    let number = pal.tick_number(idx).filter(|_| mode != Mode::Where).map(|n| n.to_string());
                    let glyph = if let Some(n) = &number {
                        (n.as_str(), Some(c.accent))
                    } else {
                        (
                            item.icon,
                            item.tint.map(|t| if item.dim { t.gamma_multiply(0.5) } else { t }),
                        )
                    };
                    let waiting = [String::from("press a key…")];
                    let caps = if capture_title.is_some() && idx == pal.selected {
                        &waiting[..]
                    } else {
                        &item.caps[..]
                    };
                    let check = boxes.get(n).copied().flatten();
                    let bin = bins.get(n).copied().flatten();
                    pt.check_row(ui, &painter, row_rect(n), t, glyph, label, &item.detail, caps, check.is_some() || bin.is_some());
                    if let Some(hot) = check {
                        pt.checkbox(&painter, row_rect(n), pal.is_ticked(idx), hot);
                    }
                    if let Some(hot) = bin {
                        let at = pt.checkbox_rect(row_rect(n)).center();
                        painter.text(at, Align2::CENTER_CENTER, icon::TRASH, pt.font(14.0, Weight::Regular), if hot { c.error } else { c.text_muted });
                    }
                }

                // Footer: key hints and the result count.
                let (foot, _) = ui.allocate_exact_size(vec2(width, foot_total), Sense::hover());
                ui.painter()
                    .hline(foot.x_range(), foot.top() + 0.5, Stroke::new(1.0, c.border));
                for (i, h) in hints.iter().enumerate() {
                    let (row, col) = (i / cols, i % cols);
                    let x = foot.left() + x0 + col_w.iter().take(col).sum::<f32>() + gap * col as f32;
                    pt.key_hints(
                        ui,
                        Some(ui.painter()),
                        std::slice::from_ref(h),
                        12.0,
                        pos2(x, foot.top() + foot_h / 2.0 + line_h * row as f32),
                    );
                }
            });
        });

        // A click outside closes (and cancels any preview).
        let armed = match &mut self.palette {
            Some(p) => {
                p.armed |=
                    ctx.cumulative_frame_nr() > p.opened && ctx.input(|i| i.pointer.any_pressed());
                p.armed
            }
            None => false,
        };
        let outside = armed
            && ctx.input(|i| i.pointer.any_click())
            && ctx
                .pointer_interact_pos()
                .is_some_and(|p| !inner.response.rect.contains(p));

        if query_changed {
            self.refresh_items();
        }
        if query_changed || moved {
            self.palette_moved(ctx);
        }
        if let Some(name) = delete {
            self.delete_theme(&name, ctx);
        } else if accept {
            self.palette_accept(ctx);
        } else if outside {
            self.close_palette(false, ctx);
        }
    }
}

impl App {
    /// The palette's footer: the keys that work here, with their current
    /// bindings.
    fn palette_footer(&self, mode: Mode) -> Vec<Hint> {
        let k = |s: &str| s.split(' ').map(String::from).collect::<Vec<_>>();
        // With rows ticked, esc lets go of them first.
        let esc = (k("esc"), if self.ticked().is_empty() { "close" } else { "deselect all" });
        match mode {
            Mode::Themes | Mode::UiFonts | Mode::CodeFonts => {
                let mut v = vec![(k("↑ ↓"), "try each one"), (k("↵"), "keep this one")];
                if self.selected_own_theme().is_some() {
                    v.push((k("⌘⌫"), "delete theme"));
                }
                v.push((k("esc"), "cancel"));
                v
            }
            Mode::Todos => vec![
                (k("↵"), "add task · mark done"),
                (k("⌘⌫"), "delete task"),
                (k("⇧⌘⌫"), "remove finished tasks"),
                (k("⌘E"), "edit the list as text"),
                esc,
            ],
            Mode::Clipboard => vec![
                (k("↵"), if self.ticked().is_empty() { "paste" } else { "paste selected" }),
                (k("space ⇥"), "select several to paste"),
                (k("⇧↑ ⇧↓"), "select a range"),
                (k("⌘⌫"), "clear history"),
                esc,
            ],
            Mode::Settings => vec![
                (k("← →"), "change value"),
                (k("↵"), "next value · open its list"),
                (k("⌘⌫"), "reset to default"),
                esc,
            ],
            Mode::Keybindings if self.capturing() => {
                vec![
                    (Vec::new(), "Press any key combination"),
                    (k("esc"), "cancel"),
                ]
            }
            Mode::Keybindings => vec![
                (k("↵"), "change shortcut"),
                (k("→"), "where it works"),
                (k("⌘⌫"), "reset to default"),
                esc,
            ],
            Mode::Where => vec![
                (k("space ↵"), "tick / untick"),
                (k("⌘⌫"), "back to default"),
                (k("esc"), "back to shortcuts"),
            ],
            Mode::Commands => vec![(k("↑ ↓"), "move"), (k("↵"), "run command"), esc],
            Mode::Open => {
                let several = !self.ticked().is_empty();
                vec![
                    (k("↵"), if several { "open selected folders" } else { "open folder" }),
                    (k("⌘↵"), if several { "terminals in them, in order" } else { "terminal in it" }),
                    (k("space ⇥"), "select several"),
                    (k("⌘S"), if self.config.settings.open_list_by_name { "sort by date" } else { "sort by name" }),
                    esc,
                ]
            }
            Mode::Folders => vec![
                (k("↵"), "open folder"),
                (k("⌘↵"), "terminal in it"),
                (k("⇥"), "go into folder"),
                (k("⇧⇥"), "go up a folder"),
                esc,
            ],
            Mode::Search => {
                vec![(k("↑ ↓"), "move"), (k("↵"), "open file at match"), esc]
            }
            Mode::Terminals => vec![(k("↑ ↓"), "move"), (k("↵"), "switch to terminal"), esc],
            Mode::Links => vec![(k("↑ ↓"), "move"), (k("↵"), "open in browser"), esc],
            Mode::Line => vec![(k("↵"), "go to line"), esc],
            Mode::Git => vec![(k("↑ ↓"), "move"), (k("↵"), "run"), esc],
        }
    }
}

/// Commands grouped for the F1 sheet, by their id's prefix.
pub(crate) fn help_sections(
    km: &crate::keymap::Keymap,
) -> Vec<(&'static str, Vec<(Command, &'static str)>)> {
    let section = |id: &str| match id.split('.').next().unwrap_or("") {
        "file" | "folder" => "Files",
        "tab" => "Tabs",
        "edit" => "Editing",
        "search" => "Search",
        "view" => "View",
        "terminal" => "Terminals",
        "git" => "Source Control",
        _ => "General",
    };
    let mut out: Vec<(&'static str, Vec<(Command, &'static str)>)> = [
        "General",
        "Files",
        "Tabs",
        "Editing",
        "Search",
        "View",
        "Terminals",
        "Source Control",
    ]
    .iter()
    .map(|t| (*t, Vec::new()))
    .collect();
    for c in crate::keymap::COMMANDS {
        // Only what has a key; ⌥1…⌥9 make one row.
        if km.combo_for(c.command).is_none()
            || matches!(c.command, Command::JumpTerminal(n) | Command::GoToTab(n) if n > 1)
        {
            continue;
        }
        let title = match c.command {
            Command::JumpTerminal(_) => "Go to terminal 1…9",
            Command::GoToTab(_) => "Go to tab 1…8, last",
            _ => c.title,
        };
        if let Some((_, list)) = out.iter_mut().find(|(t, _)| *t == section(c.id)) {
            list.push((c.command, title));
        }
    }
    out.retain(|(_, l)| !l.is_empty());
    out
}

/// Label-left, keycaps-right rows for the F1 sheet.
fn help_rows(ui: &mut egui::Ui, pt: &Paint, rows: &[(String, Vec<String>)]) {
    let (c, s) = (&pt.c, pt.s);
    for (label, caps) in rows {
        let (rect, _) =
            ui.allocate_exact_size(vec2(ui.available_width(), 26.0 * s), Sense::hover());
        let p = ui.painter();
        // Commands get keycaps; free-form hints ("⌘-click") read better as text.
        let caps_w = if let [only] = caps.as_slice()
            && only.chars().count() > 3
        {
            p.text(
                rect.right_center(),
                Align2::RIGHT_CENTER,
                only,
                pt.font(12.5, Weight::Medium),
                c.text,
            )
            .width()
        } else if rect.width() < 300.0 * s {
            // Narrow (a phone): a combo's caps run into one.
            pt.keycaps(ui, p, &[crate::keymap::joined(caps)], rect.right_center())
        } else {
            pt.keycaps(ui, p, caps, rect.right_center())
        };
        // The label ends in "…" before the keys, never under them.
        let mut job = LayoutJob::simple_singleline(
            label.clone(),
            pt.font(13.0, Weight::Regular),
            c.text_muted,
        );
        job.wrap = egui::text::TextWrapping {
            max_width: (rect.width() - caps_w - 8.0 * s).max(0.0),
            max_rows: 1,
            break_anywhere: true,
            overflow_character: Some('…'),
        };
        let g = ui.fonts_mut(|f| f.layout_job(job));
        p.galley(pos2(rect.left(), rect.center().y - g.size().y / 2.0), g, c.text_muted);
    }
}

impl App {
    /// Where the open folder is, and how to change it: the title bar's and
    /// the sidebar header's tooltip.
    pub(crate) fn folder_tip(&self) -> Option<String> {
        let p = self.project.as_ref()?;
        let key = |c: Command| {
            self.config
                .keymap
                .combo_for(c)
                .map(|k| k.label())
                .unwrap_or_default()
        };
        Some(format!(
            "Folder open in this window:\n{}\n\n{}  open another folder (in a new window), or a terminal in one",
            tilde(&p.root.to_string_lossy()),
            key(Command::OpenFolder),
        ))
    }
}

/// `/Users/me/x` → `~/x`.
/// `text`, or as much of its end as `fits`, after a "…": a long path keeps
/// the folders nearest the file.
/// A tab's per-surface pair (`[desktop, browser]`): the one for this pass.
fn side<T>(pair: &mut [T; 2], remote: bool) -> &mut T {
    let [desktop, browser] = pair;
    if remote { browser } else { desktop }
}

/// The most characters a tab's name shows (the title bar has it whole).
const TAB_NAME_MAX: usize = 20;

/// `name` in at most `max` characters: cut in the middle with "…", keeping
/// the extension, so `search--three-js-examples.md` reads `search--three-js….md`.
fn short_name(name: &str, max: usize) -> String {
    let n = name.chars().count();
    if n <= max {
        return name.to_string();
    }
    // An extension worth keeping: after the last dot, not the whole name.
    let ext = name
        .rfind('.')
        .filter(|&i| i > 0)
        .map(|i| &name[i..])
        .filter(|e| e.chars().count() + 2 <= max)
        .unwrap_or("");
    let keep = max - 1 - ext.chars().count();
    format!("{}…{ext}", name.chars().take(keep).collect::<String>())
}

fn elide_start(text: &str, fits: impl Fn(&str) -> bool) -> String {
    if fits(text) {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    (1..chars.len())
        .map(|n| format!("…{}", chars.iter().skip(n).collect::<String>()))
        .find(|t| fits(t))
        .unwrap_or_else(|| "…".into())
}

pub(crate) fn tilde(path: &str) -> String {
    let home = crate::config::home().map(|h| h.to_string_lossy().into_owned());
    match home {
        Some(home) if path.starts_with(&home) => format!("~{}", &path[home.len()..]),
        _ => path.to_string(),
    }
}

/// In a huge file (`crate::huge`), find on disk: from the caret's line
/// (`step` None) or the next / previous match. Other tabs: nothing.
fn huge_find(tab: &mut crate::editor::Tab, f: &crate::find::Find, step: Option<bool>) {
    if let Some(h) = &mut tab.huge {
        let _ = h.find(&f.query, f.case, step);
    }
}

/// Bytes `b0..b1` of line `full` as text to draw, coloured by its
/// highlight `spans` (byte ranges of `full`), tabs as spaces.
fn line_job(
    full: &str,
    (b0, b1): (usize, usize),
    spans: &[(std::ops::Range<u32>, crate::syntax::Token)],
    font: &FontId,
    c: &Colors,
) -> LayoutJob {
    let tab_str = " ".repeat(crate::buffer::tab_size());
    let mut job = LayoutJob::default();
    let mut push = |s: &str, color: Color32| {
        if !s.is_empty() {
            job.append(
                &s.replace('\t', &tab_str),
                0.0,
                egui::TextFormat::simple(font.clone(), color),
            );
        }
    };
    let mut at = b0;
    for (range, token) in spans {
        let (s1, e1) = ((range.start as usize).clamp(b0, b1), (range.end as usize).clamp(b0, b1));
        if s1 < at || s1 >= e1 || !full.is_char_boundary(s1) || !full.is_char_boundary(e1) {
            continue;
        }
        push(&full[at..s1], c.text);
        push(&full[s1..e1], c.token(*token));
        at = e1;
    }
    push(&full[at..b1], c.text);
    job
}

/// How many columns of indent guides line `l` gets. A blank line carries on
/// the surrounding block (the shallower of its neighbours), so guides run
/// unbroken through gaps in nested code.
fn guide_cols(b: &crate::buffer::Buffer, l: usize) -> usize {
    let (w, content) = b.indent_width(l);
    if content {
        return w;
    }
    let near = |dir: isize| {
        (1..50)
            .map(|d| l as isize + d * dir)
            .take_while(|&i| i >= 0 && (i as usize) < b.line_count())
            .find_map(|i| {
                let (w, content) = b.indent_width(i as usize);
                content.then_some(w)
            })
    };
    match (near(-1), near(1)) {
        (Some(a), Some(b)) => a.min(b),
        _ => 0,
    }
}

/// Colours 16-255 of the xterm palette: a 6×6×6 cube, then a grey ramp.
fn xterm_256(i: u8) -> Color32 {
    if i >= 232 {
        let v = 8 + (i - 232) * 10;
        return Color32::from_rgb(v, v, v);
    }
    let i = i - 16;
    let level = |n: u8| if n == 0 { 0 } else { 55 + n * 40 };
    Color32::from_rgb(level(i / 36), level((i / 6) % 6), level(i % 6))
}

/// One part of the title's path (`App::crumbs`).
#[derive(Clone)]
pub(crate) struct Crumb {
    pub text: String,
    /// What a click shows in the tree (none: "…", a file outside it).
    pub path: Option<PathBuf>,
    weight: Weight,
    bright: bool,
    /// The open file itself (⇧⌘E shows it too).
    file: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_group_icon_needs_a_key_after_it() {
        let key = |w: &'static str| Some(("⌥T".to_string(), w, None));
        let shown = tidy(vec![mark(icon::FILE), None, mark(icon::TERMINAL), key("hide"), None, mark(icon::KEYBOARD)]);
        let what: Vec<&str> = shown.iter().map(|h| h.1).collect();
        assert_eq!(what, [icon::TERMINAL, "hide"]);
    }
}

