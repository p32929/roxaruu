//! Commands and the keys bound to them. Every action is a named command with
//! default keys; `keybindings.json` remaps them, VS Code style:
//!
//! ```json
//! [ { "key": "ctrl+shift+q", "command": "app.quit" } ]
//! ```
//!
//! Listing a command replaces *all* its default keys; `"key": ""` unbinds it.
//! `ctrl` also matches ⌘ on macOS (Oxru's rule: ⌘ works anywhere Ctrl does).

use eframe::egui::{Key, Modifiers};
use serde::Deserialize;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Command {
    Palette,
    NewWindow,
    InstallRox,
    About,
    CheckForUpdates,
    OpenNotificationSettings,
    GoToFile,
    OpenFolder,
    CloseFolder,
    SelectTheme,
    NewTheme,
    SelectUiFont,
    SelectCodeFont,
    Settings,
    Keybindings,
    OpenSettings,
    OpenKeybindings,
    OpenProjectSettings,
    Help,
    Todos,
    ClipboardHistory,
    OpenConfigFolder,
    Save,
    SaveAll,
    CloseTab,
    CloseAllTabs,
    TogglePinTab,
    CloseOtherTabs,
    CloseTabsToRight,
    CloseTabsToLeft,
    CloseSavedTabs,
    ReopenTab,
    NewFile,
    NewFolder,
    RenameFile,
    DeleteFile,
    RevealInFinder,
    OpenInDefaultApp,
    OpenInTerminal,
    CopyPath,
    CopyRelativePath,
    NextTab,
    PrevTab,
    MoveTabLeft,
    MoveTabRight,
    Undo,
    Redo,
    Copy,
    Cut,
    Paste,
    SelectAll,
    Find,
    Replace,
    AddNextOccurrence,
    AddCursorAbove,
    AddCursorBelow,
    SearchInFiles,
    ToggleSplit,
    ToggleWordWrap,
    ToggleSidebar,
    CollapseFolders,
    ZoomIn,
    ZoomOut,
    ResetZoom,
    FullScreen,
    MaximizeWindow,
    FocusSidebar,
    GoToLine,
    ToggleComment,
    MoveLineUp,
    MoveLineDown,
    DuplicateLineUp,
    DuplicateLineDown,
    DeleteLine,
    InsertLineBelow,
    InsertLineAbove,
    IndentLines,
    OutdentLines,
    GoToTab(u8),
    SwitchFocus,
    ClearTerminal,
    TerminalBottom,
    CopyTerminalOutput,
    ToggleTerminal,
    NewTerminal,
    CloseTerminal,
    ToggleTerminalGrid,
    MaximizeTerminal,
    ZenTerminal,
    SwitchTerminal,
    OpenTerminalLink,
    ToggleRemoteAccess,
    ShowRemoteAddress,
    SwitchWindow,
    JumpTerminal(u8),
    SourceControl,
    GitStage,
    GitStageAll,
    GitDiscard,
    GitCommit,
    GitCommitAll,
    GitPush,
    GitPushAll,
    GitPull,
    GitPullAll,
    GitOpenFile,
    GitMenu,
    Quit,
}

pub struct CommandInfo {
    pub command: Command,
    pub id: &'static str,
    pub title: &'static str,
    pub keys: &'static [&'static str],
}

impl CommandInfo {
    /// Its default keys on this system: one written `pc:…` is Windows' and
    /// Linux's only (on a Mac, F11 is the system's: macOS's own ⌃⌘F, in
    /// its Window menu, is full screen there).
    pub fn default_keys(&self) -> impl Iterator<Item = &'static str> {
        self.keys.iter().filter_map(|k| match k.strip_prefix("pc:") {
            Some(_) if cfg!(target_os = "macos") => None,
            Some(k) => Some(k),
            None => Some(*k),
        })
    }
}

/// The file manager's name here, in what Roxaruu says.
pub const REVEAL_TITLE: &str = if cfg!(target_os = "macos") {
    "Reveal in Finder"
} else if cfg!(windows) {
    "Reveal in File Explorer"
} else {
    "Show in Files"
};
pub const OPEN_FOLDER_TITLE: &str = if cfg!(target_os = "macos") {
    "Open in Finder"
} else if cfg!(windows) {
    "Open in File Explorer"
} else {
    "Open in Files"
};

/// Rare commands with no default key (you can give them one): reached by
/// name from the palette (⇧⌘P), most also from Settings or a right-click
/// menu. Keys are for what you do often. (Checked against `COMMANDS` by
/// `every_command_has_a_default_key`.)
#[cfg(test)]
const KEYLESS: &[Command] = &[
    Command::SelectTheme,
    Command::NewTheme,
    Command::SelectUiFont,
    Command::SelectCodeFont,
    Command::OpenSettings,
    Command::OpenKeybindings,
    Command::OpenProjectSettings,
    Command::OpenConfigFolder,
    Command::Keybindings,
    Command::About,
    Command::CheckForUpdates,
    Command::OpenNotificationSettings,
    Command::ShowRemoteAddress,
    Command::CloseFolder,
    Command::CloseTabsToRight,
    Command::CloseTabsToLeft,
    Command::CloseSavedTabs,
    Command::TogglePinTab,
    Command::GitStage, // space, in the Changes view
    Command::MaximizeWindow,
    Command::InstallRox,
];

/// Where the keyboard is: what a key may act on (`works_in`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    /// An open file's text (or the folder's page, with none open).
    Editor,
    /// The editor's find / replace box.
    Find,
    /// The file tree, walking its rows.
    Tree,
    /// The tree's search box (Go to File).
    TreeSearch,
    /// Source Control's list.
    Changes,
    /// Source Control's commit message.
    Message,
    Terminal,
    /// A list over everything: the palette, Open…, Search in Files…
    List,
    /// No folder open.
    Start,
}

impl Place {
    pub const ALL: [Place; 9] = [
        Place::Editor,
        Place::Find,
        Place::Tree,
        Place::TreeSearch,
        Place::Changes,
        Place::Message,
        Place::Terminal,
        Place::List,
        Place::Start,
    ];

    /// Its name in `keybindings.json`'s `"where"` (kept: users' files name it).
    pub fn id(self) -> &'static str {
        match self {
            Place::Editor => "editor",
            Place::Find => "find",
            Place::Tree => "tree",
            Place::TreeSearch => "treeSearch",
            Place::Changes => "sourceControl",
            Place::Message => "commitMessage",
            Place::Terminal => "terminal",
            Place::List => "lists",
            Place::Start => "start",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Place::Editor => "Editor",
            Place::Find => "Find / Replace box",
            Place::Tree => "File tree",
            Place::TreeSearch => "The tree's search box",
            Place::Changes => "Source Control's list",
            Place::Message => "The commit message",
            Place::Terminal => "Terminal",
            Place::List => "Palette and lists",
            Place::Start => "Start page",
        }
    }

    /// What it is, for the Where list.
    pub fn about(self) -> &'static str {
        match self {
            Place::Editor => "an open file's text",
            Place::Find => "the box ⌘F opens over the editor",
            Place::Tree => "walking the files on the left",
            Place::TreeSearch => "\"Search files and folders\" above the tree",
            Place::Changes => "the changed files, in Source Control",
            Place::Message => "the box at the top of Source Control",
            Place::Terminal => "a terminal, and what runs in it",
            Place::List => "the command palette, Open…, Search in Files…",
            Place::Start => "no folder open",
        }
    }

    pub fn from_id(id: &str) -> Option<Place> {
        Place::ALL.into_iter().find(|p| p.id() == id)
    }
}

/// The places a command's key works from (the owner's table, part by
/// part); `None`: not decided yet, it works wherever it can run. A list's
/// own key closes it from inside whatever this says (`App::run`).
pub fn works_in(c: Command) -> Option<&'static [Place]> {
    use Place::*;
    const FILES: &[Place] = &[Editor, Tree, TreeSearch];
    Some(match c {
        Command::GoToFile => &[Editor, Tree, TreeSearch, Changes, Terminal],
        Command::OpenFolder => &[Editor, Tree, TreeSearch, Changes, Terminal, Start],
        Command::Save | Command::SaveAll => &[Editor, Terminal],
        Command::NewFile | Command::NewFolder => &[Editor, Tree, TreeSearch, Terminal],
        Command::RenameFile | Command::OpenInTerminal => FILES,
        Command::DeleteFile => &[Tree, TreeSearch],
        Command::OpenInDefaultApp | Command::CopyPath | Command::CopyRelativePath => &[Editor, Tree, TreeSearch, Changes],
        Command::SearchInFiles
        | Command::ZoomIn
        | Command::ZoomOut
        | Command::ResetZoom
        | Command::FullScreen
        | Command::ToggleRemoteAccess
        | Command::ShowRemoteAddress
        | Command::SwitchWindow => &[Editor, Find, Tree, TreeSearch, Changes, Message, Terminal, List, Start],
        Command::ToggleSplit | Command::ToggleWordWrap => &[Editor],
        Command::ToggleSidebar => &[Editor, Find, Tree, TreeSearch, Changes, Message, Terminal, List],
        Command::FocusSidebar | Command::CollapseFolders => &[Editor, Tree, TreeSearch, Changes, Message, Terminal],
        Command::SwitchFocus
        | Command::ToggleTerminalGrid
        | Command::MaximizeTerminal
        | Command::ZenTerminal
        | Command::SwitchTerminal
        | Command::JumpTerminal(_) => &[Editor, Find, Tree, TreeSearch, Changes, Message, Terminal],
        Command::ToggleTerminal | Command::NewTerminal => &[Editor, Find, Tree, TreeSearch, Changes, Message, Terminal, Start],
        Command::ClearTerminal | Command::CopyTerminalOutput | Command::CloseTerminal | Command::OpenTerminalLink | Command::TerminalBottom => &[Terminal],
        // Source Control's: while it shows (`App::available`).
        Command::SourceControl => &[Editor, Find, Tree, TreeSearch, Changes, Message, Terminal],
        Command::GitStage | Command::GitStageAll | Command::GitMenu => &[Changes, Message],
        Command::GitDiscard => &[Editor, Changes, Message],
        Command::GitCommit
        | Command::GitCommitAll
        | Command::GitPush
        | Command::GitPushAll
        | Command::GitPull
        | Command::GitPullAll
        | Command::GitOpenFile => &[Editor, Changes, Message, Terminal],
        // Tabs: the editor's, or in a terminal the terminals'.
        Command::CloseTab
        | Command::CloseAllTabs
        | Command::TogglePinTab
        | Command::CloseOtherTabs
        | Command::CloseTabsToRight
        | Command::CloseTabsToLeft
        | Command::CloseSavedTabs
        | Command::ReopenTab
        | Command::NextTab
        | Command::PrevTab
        | Command::MoveTabLeft
        | Command::MoveTabRight
        | Command::GoToTab(_) => &[Editor, Terminal],
        _ => return None,
    })
}

/// Ids of commands that are gone (merged into Open…): a keybindings file
/// naming one is quietly ignored, not an error.
const RETIRED: &[&str] = &["folder.recent", "terminal.recent", "terminal.openInFolder", "file.editWhole", "search.toggleBuildFolders", "view.minimize"];

macro_rules! commands {
    ($($command:ident $(($arg:literal))?, $id:literal, $title:expr, [$($key:literal),*];)*) => {
        pub const COMMANDS: &[CommandInfo] = &[
            $(CommandInfo { command: Command::$command $(($arg))?, id: $id, title: $title, keys: &[$($key),*] },)*
        ];
    };
}

commands! {
    Palette, "app.commandPalette", "Command Palette", ["ctrl+shift+p"];
    Help, "app.help", "Help: Keyboard Shortcuts", ["f1"];
    NewWindow, "app.newWindow", "New Window", ["alt+shift+n"];
    InstallRox, "app.installRox", "Install the rox Terminal Command", [];
    About, "app.about", "About Roxaruu", [];
    CheckForUpdates, "app.update", "Check for Updates", [];
    OpenNotificationSettings, "app.notificationSettings", "Open Notification Settings", [];
    GoToFile, "file.goTo", "Go to File", ["alt+f"];
    OpenFolder, "folder.open", "Open Folder or Terminal…", ["ctrl+o", "alt+o"];
    CloseFolder, "folder.close", "Close Folder", [];
    SelectTheme, "theme.select", "Select Theme", [];
    NewTheme, "theme.new", "New Theme from This One…", [];
    SelectUiFont, "font.selectUi", "Select UI Font", [];
    SelectCodeFont, "font.selectCode", "Select Code Font", [];
    Settings, "app.settings", "Settings", ["ctrl+,"];
    Keybindings, "app.keybindings", "Edit Keyboard Shortcuts", [];
    OpenSettings, "app.openSettings", "Open Settings (JSON)", [];
    OpenKeybindings, "app.openKeybindings", "Open Keyboard Shortcuts (JSON)", [];
    OpenProjectSettings, "app.openProjectSettings", "Open Project Settings (JSON)", [];
    Todos, "todo.open", "To-do List", ["alt+d"];
    ClipboardHistory, "clipboard.history", "Clipboard History", ["alt+v"];
    OpenConfigFolder, "app.openConfigFolder", "Open Config Folder", [];
    Save, "file.save", "Save", ["ctrl+s"];
    SaveAll, "file.saveAll", "Save All", ["ctrl+shift+s"];
    CloseTab, "tab.close", "Close Tab", ["ctrl+w"];
    CloseAllTabs, "tab.closeAll", "Close All Tabs", ["ctrl+shift+w"];
    TogglePinTab, "tab.pin", "Pin / Unpin Tab", [];
    CloseOtherTabs, "tab.closeOthers", "Close Other Tabs", ["ctrl+alt+t"];
    CloseTabsToRight, "tab.closeRight", "Close Tabs to the Right", [];
    CloseTabsToLeft, "tab.closeLeft", "Close Tabs to the Left", [];
    CloseSavedTabs, "tab.closeSaved", "Close Saved Tabs", [];
    ReopenTab, "tab.reopen", "Reopen Closed Tab", ["ctrl+shift+t"];
    NewFile, "file.new", "New File…", ["ctrl+n"];
    NewFolder, "file.newFolder", "New Folder…", ["ctrl+shift+n"];
    RenameFile, "file.rename", "Rename File…", ["f2"];
    DeleteFile, "file.delete", "Move to Trash", ["ctrl+backspace"];
    RevealInFinder, "file.reveal", REVEAL_TITLE, ["ctrl+alt+r"];
    OpenInDefaultApp, "file.openInDefaultApp", "Open in Default App", ["ctrl+alt+o"];
    OpenInTerminal, "file.openInTerminal", "Open in Terminal (a New One, in That Folder)", ["alt+shift+t"];
    CopyPath, "file.copyPath", "Copy Path", ["ctrl+alt+c"];
    CopyRelativePath, "file.copyRelativePath", "Copy Relative Path", ["ctrl+alt+shift+c"];
    NextTab, "tab.next", "Next Tab", ["ctrl+tab"];
    PrevTab, "tab.previous", "Previous Tab", ["ctrl+shift+tab"];
    MoveTabLeft, "tab.moveLeft", "Move Tab Left", ["ctrl+shift+,"];
    MoveTabRight, "tab.moveRight", "Move Tab Right", ["ctrl+shift+."];
    GoToTab(1), "tab.goTo1", "Go to Tab 1", ["ctrl+1"];
    GoToTab(2), "tab.goTo2", "Go to Tab 2", ["ctrl+2"];
    GoToTab(3), "tab.goTo3", "Go to Tab 3", ["ctrl+3"];
    GoToTab(4), "tab.goTo4", "Go to Tab 4", ["ctrl+4"];
    GoToTab(5), "tab.goTo5", "Go to Tab 5", ["ctrl+5"];
    GoToTab(6), "tab.goTo6", "Go to Tab 6", ["ctrl+6"];
    GoToTab(7), "tab.goTo7", "Go to Tab 7", ["ctrl+7"];
    GoToTab(8), "tab.goTo8", "Go to Tab 8", ["ctrl+8"];
    GoToTab(9), "tab.goTo9", "Go to Last Tab", ["ctrl+9"];
    Undo, "edit.undo", "Undo", ["ctrl+z"];
    Redo, "edit.redo", "Redo", ["ctrl+shift+z", "ctrl+y"];
    Copy, "edit.copy", "Copy", ["ctrl+c"];
    Cut, "edit.cut", "Cut", ["ctrl+x"];
    Paste, "edit.paste", "Paste", ["ctrl+v"];
    SelectAll, "edit.selectAll", "Select All", ["ctrl+a"];
    Find, "edit.find", "Find", ["ctrl+f"];
    Replace, "edit.replace", "Replace", ["ctrl+r"];
    AddNextOccurrence, "edit.addNextOccurrence", "Add Cursor at Next Match", ["ctrl+d"];
    AddCursorAbove, "edit.addCursorAbove", "Add Cursor Above", ["ctrl+alt+up"];
    AddCursorBelow, "edit.addCursorBelow", "Add Cursor Below", ["ctrl+alt+down"];
    GoToLine, "edit.goToLine", "Go to Line…", ["ctrl+l"];
    ToggleComment, "edit.toggleComment", "Comment / Uncomment Line", ["ctrl+/"];
    MoveLineUp, "edit.moveLineUp", "Move Line Up", ["alt+up"];
    MoveLineDown, "edit.moveLineDown", "Move Line Down", ["alt+down"];
    DuplicateLineUp, "edit.copyLineUp", "Duplicate Line Up", ["alt+shift+up"];
    DuplicateLineDown, "edit.copyLineDown", "Duplicate Line Down", ["alt+shift+down"];
    DeleteLine, "edit.deleteLine", "Delete Line", ["ctrl+shift+k"];
    InsertLineBelow, "edit.insertLineBelow", "New Line Below", ["ctrl+enter"];
    InsertLineAbove, "edit.insertLineAbove", "New Line Above", ["ctrl+shift+enter"];
    IndentLines, "edit.indent", "Indent Line", ["ctrl+]"];
    OutdentLines, "edit.outdent", "Outdent Line", ["ctrl+["];
    SearchInFiles, "search.inFiles", "Search in Files", ["ctrl+shift+f"];
    ToggleSplit, "view.split", "Split View On / Off (All Open Files)", ["ctrl+\\"];
    ToggleWordWrap, "view.wordWrap", "Word Wrap On / Off", ["alt+z"];
    ToggleSidebar, "view.sidebar", "File Tree: Show and Go In, or Hide", ["ctrl+b"];
    FocusSidebar, "view.focusSidebar", "File Tree: Go In, or Back to the Editor", ["ctrl+shift+e"];
    CollapseFolders, "view.collapseFolders", "File Tree: Collapse All Folders", ["alt+shift+c"];
    ZoomIn, "view.zoomIn", "Bigger Text", ["ctrl+="];
    ZoomOut, "view.zoomOut", "Smaller Text", ["ctrl+-"];
    ResetZoom, "view.resetZoom", "Reset Text Size", ["ctrl+0"];
    FullScreen, "view.fullScreen", "Full Screen On / Off", ["pc:f11"];
    MaximizeWindow, "view.maximize", "Maximize / Restore Window", [];
    SwitchFocus, "view.switchFocus", "Switch Between Editor and Terminal", ["ctrl+j"];
    ToggleTerminal, "terminal.toggle", "Show / Hide Terminal", ["alt+t"];
    NewTerminal, "terminal.new", "New Terminal", ["alt+n"];
    ClearTerminal, "terminal.clear", "Clear Terminal", ["ctrl+k"];
    TerminalBottom, "terminal.bottom", "Terminal: Back to the Bottom", ["ctrl+down"];
    CopyTerminalOutput, "terminal.copyOutput", "Copy the Last Command's Output", ["alt+c"];
    CloseTerminal, "terminal.close", "Close Terminal", ["alt+w"];
    ToggleTerminalGrid, "terminal.grid", "Terminals Side by Side / as Tabs", ["alt+g"];
    MaximizeTerminal, "terminal.maximize", "Maximize / Restore Terminal", ["alt+m"];
    ZenTerminal, "terminal.zen", "Zen Terminal On / Off", ["alt+shift+m"];
    SwitchTerminal, "terminal.switch", "Switch to Terminal…", ["alt+k"];
    OpenTerminalLink, "terminal.openLink", "Open a Link from the Terminal…", ["ctrl+shift+o"];
    ToggleRemoteAccess, "remote.toggle", "Remote Access: On / Off", ["ctrl+alt+shift+r"];
    ShowRemoteAddress, "remote.address", "Remote Access: Show Address", [];
    SwitchWindow, "remote.switchWindow", "Remote Access: Switch Window… (in the Browser)", ["ctrl+alt+shift+s"];
    JumpTerminal(1), "terminal.jump1", "Go to Terminal 1", ["alt+1"];
    JumpTerminal(2), "terminal.jump2", "Go to Terminal 2", ["alt+2"];
    JumpTerminal(3), "terminal.jump3", "Go to Terminal 3", ["alt+3"];
    JumpTerminal(4), "terminal.jump4", "Go to Terminal 4", ["alt+4"];
    JumpTerminal(5), "terminal.jump5", "Go to Terminal 5", ["alt+5"];
    JumpTerminal(6), "terminal.jump6", "Go to Terminal 6", ["alt+6"];
    JumpTerminal(7), "terminal.jump7", "Go to Terminal 7", ["alt+7"];
    JumpTerminal(8), "terminal.jump8", "Go to Terminal 8", ["alt+8"];
    JumpTerminal(9), "terminal.jump9", "Go to Terminal 9", ["alt+9"];
    SourceControl, "view.sourceControl", "Source Control: Go In, or Back to the Editor", ["ctrl+shift+g"];
    GitStage, "git.stage", "Stage / Unstage", [];
    GitStageAll, "git.stageAll", "Stage All Changes (Every Repository)", ["alt+a"];
    GitDiscard, "git.discard", "Discard Changes…", ["ctrl+alt+backspace"];
    GitCommit, "git.commit", "Commit (What's Staged, or Everything)", ["ctrl+shift+m"];
    GitCommitAll, "git.commitAll", "Commit All Repositories", ["alt+shift+k"];
    GitPush, "git.push", "Push", ["alt+p"];
    GitPushAll, "git.pushAll", "Push All Repositories", ["alt+shift+p"];
    GitPull, "git.pull", "Pull", ["alt+l"];
    GitPullAll, "git.pullAll", "Pull All Repositories", ["alt+shift+l"];
    GitOpenFile, "git.openFile", "Open the Changed File", ["alt+shift+o"];
    GitMenu, "git.more", "More Git Actions…", ["alt+shift+g"];
    Quit, "app.quit", "Quit", ["ctrl+q"];
}

/// ⇧ ⌃ ⌥ ⌘ themselves: egui reports pressing one as a key of its own
/// (`ShiftLeft`…), which isn't typing and can't be a shortcut's key.
pub fn is_modifier(key: Key) -> bool {
    matches!(
        key,
        Key::ShiftLeft
            | Key::ShiftRight
            | Key::ControlLeft
            | Key::ControlRight
            | Key::AltLeft
            | Key::AltRight
            | Key::SuperLeft
            | Key::SuperRight
    )
}

thread_local! {
    static MAC_KEYS: std::cell::Cell<bool> = const { std::cell::Cell::new(cfg!(target_os = "macos")) };
}

/// Whether keys are a Mac's (⌘ ⌥ ⇧, ⌘ chords the app's, Ctrl the shell's)
/// or a PC's (Ctrl chords, Ctrl+Shift+P): this computer's own, but a
/// browser's while its copy of the window runs (`remote`), so a Mac's
/// browser gets ⌘ keys from a window on Linux.
pub fn mac_keys() -> bool {
    MAC_KEYS.with(|m| m.get())
}

/// Keys as a Mac's (or not) until the guard goes.
pub fn keys_like(mac: bool) -> impl Drop {
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            MAC_KEYS.with(|m| m.set(self.0));
        }
    }
    Restore(MAC_KEYS.with(|m| m.replace(mac)))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Combo {
    ctrl: bool,
    alt: bool,
    shift: bool,
    key: Key,
}

impl Combo {
    /// The key and modifiers this combo is pressed with here: `ctrl` is ⌘ on
    /// a Mac, Ctrl elsewhere.
    pub fn chord(&self) -> (Key, Modifiers) {
        let mac = mac_keys();
        let m = Modifiers {
            alt: self.alt,
            shift: self.shift,
            ctrl: self.ctrl && !mac,
            mac_cmd: self.ctrl && mac,
            command: self.ctrl,
        };
        (self.key, m)
    }

    /// Test-only: the key and modifiers that press this combo (`ctrl` as ⌘).
    #[cfg(test)]
    pub fn press(&self) -> (Key, Modifiers) {
        let m = Modifiers {
            alt: self.alt,
            shift: self.shift,
            mac_cmd: self.ctrl,
            command: self.ctrl,
            ..Default::default()
        };
        (self.key, m)
    }

    pub fn parse(s: &str) -> Result<Combo, String> {
        let mut combo = Combo {
            ctrl: false,
            alt: false,
            shift: false,
            key: Key::Escape,
        };
        let s = s.trim();
        // The key is whatever follows the last `+` — or `+` itself in "ctrl++".
        let (mods, last) = match s.strip_suffix("++") {
            Some(m) => (m, "+"),
            None => s.rsplit_once('+').unwrap_or(("", s)),
        };
        for m in mods.split('+').filter(|m| !m.is_empty()) {
            match m.trim().to_ascii_lowercase().as_str() {
                "ctrl" | "cmd" | "mod" => combo.ctrl = true,
                "alt" | "option" | "opt" => combo.alt = true,
                "shift" => combo.shift = true,
                other => return Err(format!("unknown modifier \"{other}\" in \"{s}\"")),
            }
        }
        let last = last.trim();
        // Symbols and aliases via `from_name`; names like "pageup" case-insensitively.
        let key = Key::from_name(last).or_else(|| {
            Key::ALL
                .iter()
                .copied()
                .find(|k| k.name().eq_ignore_ascii_case(last))
        });
        combo.key = key.ok_or_else(|| format!("unknown key \"{last}\" in \"{s}\""))?;
        Ok(combo)
    }

    /// The combo a key press makes, for recording a new shortcut. Uses the
    /// physical key when ⌥/⇧ change the character.
    pub fn from_press(key: Key, physical: Option<Key>, m: Modifiers) -> Combo {
        let key = if m.alt || m.shift {
            physical.unwrap_or(key)
        } else {
            key
        };
        Combo {
            ctrl: m.ctrl || m.mac_cmd,
            alt: m.alt,
            shift: m.shift,
            key,
        }
    }

    /// As written in `keybindings.json`: `"ctrl+shift+p"`.
    pub fn to_config(self) -> String {
        let mut parts: Vec<String> = [
            (self.ctrl, "ctrl"),
            (self.alt, "alt"),
            (self.shift, "shift"),
        ]
        .iter()
        .filter(|m| m.0)
        .map(|m| m.1.to_string())
        .collect();
        parts.push(self.key.name().to_ascii_lowercase());
        parts.join("+")
    }

    /// Does a key press match? `physical` rescues chords whose logical key is
    /// a different character: ⌥O types "ø" on macOS, ⇧, types "<".
    /// ⌥↵ (⇧ or not): a terminal program's (Claude Code's new line), never
    /// a shortcut (the owner's rule).
    pub fn is_reserved(&self) -> bool {
        self.alt && !self.ctrl && self.key == Key::Enter
    }

    fn matches(&self, key: Key, physical: Option<Key>, m: Modifiers) -> bool {
        (key == self.key || ((m.alt || m.shift) && physical == Some(self.key)))
            && self.ctrl == (m.ctrl || m.mac_cmd)
            && self.alt == m.alt
            && self.shift == m.shift
    }

    /// The combo as keycaps: `["⇧", "⌘", "P"]` on macOS (Apple's order:
    /// ⌥ ⇧ ⌘), `["Ctrl", "Shift", "P"]` elsewhere.
    pub fn caps(&self) -> Vec<String> {
        let mac = mac_keys();
        let mods: [(bool, &str, &str); 3] = if mac {
            [
                (self.alt, "⌥", ""),
                (self.shift, "⇧", ""),
                (self.ctrl, "⌘", ""),
            ]
        } else {
            [
                (self.ctrl, "", "Ctrl"),
                (self.alt, "", "Alt"),
                (self.shift, "", "Shift"),
            ]
        };
        let mut caps: Vec<String> = mods
            .iter()
            .filter(|m| m.0)
            .map(|m| if mac { m.1 } else { m.2 }.to_string())
            .collect();
        caps.push(match self.key {
            Key::Backspace if mac => "⌫".to_string(),
            Key::Delete if mac => "⌦".to_string(),
            Key::Enter => "↵".to_string(),
            Key::ArrowUp => "↑".to_string(),
            Key::ArrowDown => "↓".to_string(),
            Key::ArrowLeft => "←".to_string(),
            Key::ArrowRight => "→".to_string(),
            k => k.symbol_or_name().to_string(),
        });
        caps
    }

    /// The combo as one piece of text: `⇧⌘P` on macOS, `Ctrl+Shift+P`
    /// elsewhere.
    pub fn label(&self) -> String {
        joined(&self.caps())
    }
}

/// Keycaps run into one: macOS's glyphs read on their own, words need a `+`.
pub fn joined(caps: &[String]) -> String {
    caps.join(if mac_keys() { "" } else { "+" })
}

/// One entry of `keybindings.json`: a key for a command, or where its keys
/// work (`"where": ["editor", "terminal"]`, `Place::id`). Each kind
/// replaces only its own: a `where` keeps the default keys.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct UserBinding {
    #[serde(default)]
    key: Option<String>,
    command: String,
    #[serde(default, rename = "where")]
    places: Option<Vec<String>>,
}

pub struct Keymap {
    bindings: Vec<(Combo, Command)>,
    /// Commands whose keys come from `keybindings.json`.
    custom: Vec<Command>,
    /// Where a command's keys work, as `keybindings.json` says (in place
    /// of `works_in`'s).
    places: Vec<(Command, Vec<Place>)>,
}

impl Keymap {
    /// Defaults with the user's bindings applied, plus any errors in them.
    pub fn new(user: &[UserBinding]) -> (Keymap, Vec<String>) {
        let mut errors = Vec::new();
        let mut bindings = Vec::new();
        let mut custom = Vec::new();
        let mut places = Vec::new();
        for info in COMMANDS {
            let overrides: Vec<_> = user.iter().filter(|b| b.command == info.id && b.key.is_some()).collect();
            if !overrides.is_empty() {
                custom.push(info.command);
            }
            let keys: Vec<&str> = if overrides.is_empty() {
                info.default_keys().collect()
            } else {
                overrides
                    .iter()
                    .filter_map(|b| b.key.as_deref())
                    .filter(|k| !k.trim().is_empty())
                    .collect()
            };
            for k in keys {
                match Combo::parse(k) {
                    Ok(c) if c.is_reserved() => errors.push(format!("\"{k}\" is kept for the terminal's programs (Claude Code's new line)")),
                    Ok(c) => bindings.push((c, info.command)),
                    Err(e) => errors.push(e),
                }
            }
        }
        for b in user {
            let known = COMMANDS.iter().find(|c| c.id == b.command);
            if known.is_none() && !RETIRED.contains(&b.command.as_str()) {
                errors.push(format!("unknown command \"{}\"", b.command));
            }
            if b.key.is_none() && b.places.is_none() {
                errors.push(format!("\"{}\": needs a \"key\" or a \"where\"", b.command));
            }
            let (Some(info), Some(names)) = (known, &b.places) else { continue };
            let mut list = Vec::new();
            for name in names {
                match Place::from_id(name) {
                    Some(p) if !list.contains(&p) => list.push(p),
                    Some(_) => {}
                    None => errors.push(format!(
                        "unknown place \"{name}\" for \"{}\" (one of: {})",
                        b.command,
                        Place::ALL.map(Place::id).join(", ")
                    )),
                }
            }
            places.retain(|(c, _)| *c != info.command);
            places.push((info.command, list));
        }
        (Keymap { bindings, custom, places }, errors)
    }

    pub fn command_for(&self, key: Key, physical: Option<Key>, m: Modifiers) -> Option<Command> {
        self.bindings
            .iter()
            .find(|(c, _)| c.matches(key, physical, m))
            .map(|(_, cmd)| *cmd)
    }

    /// Every key bound to `command`.
    pub fn combos_for(&self, command: Command) -> Vec<Combo> {
        self.bindings
            .iter()
            .filter(|(_, c)| *c == command)
            .map(|(combo, _)| *combo)
            .collect()
    }

    /// The other commands sharing a key with `command`.
    pub fn conflicts(&self, command: Command) -> Vec<Command> {
        let mine = self.combos_for(command);
        let mut out: Vec<Command> = Vec::new();
        for (combo, c) in &self.bindings {
            if *c != command && mine.contains(combo) && !out.contains(c) {
                out.push(*c);
            }
        }
        out
    }

    pub fn is_custom(&self, command: Command) -> bool {
        self.custom.contains(&command)
    }

    /// Where `command`'s keys work: `keybindings.json`'s `where`, else the
    /// owner's table (`works_in`); `None`: wherever it can run.
    pub fn places(&self, command: Command) -> Option<&[Place]> {
        self.places
            .iter()
            .find(|(c, _)| *c == command)
            .map(|(_, p)| p.as_slice())
            .or_else(|| works_in(command))
    }

    /// Whether `keybindings.json` says where `command`'s keys work.
    pub fn custom_places(&self, command: Command) -> bool {
        self.places.iter().any(|(c, _)| *c == command)
    }

    /// The first key bound to `command`, for showing in the UI.
    pub fn combo_for(&self, command: Command) -> Option<Combo> {
        note_shown(command);
        self.combos(command).next()
    }

    /// Every key bound to `command`, first first (not counted as shown).
    pub fn combos(&self, command: Command) -> impl Iterator<Item = Combo> + '_ {
        self.bindings.iter().filter(move |(_, c)| *c == command).map(|(combo, _)| *combo)
    }
}

/// Counts `command`'s key as on screen, for `visible_keys_work`.
pub fn note_shown(_command: Command) {
    #[cfg(test)]
    SHOWN.with(|s| s.borrow_mut().as_mut().map(|v| v.push(_command)));
}

#[cfg(test)]
thread_local! {
    static SHOWN: std::cell::RefCell<Option<Vec<Command>>> = const { std::cell::RefCell::new(None) };
}

/// Test-only: while on, records every command whose key is looked up to
/// be shown. Returns what was recorded since the last call.
#[cfg(test)]
pub fn record_shown(on: bool) -> Vec<Command> {
    SHOWN.with(|s| std::mem::replace(&mut *s.borrow_mut(), on.then(Vec::new)).unwrap_or_default())
}

/// A fresh `keybindings.json`: instructions plus every default, commented out,
/// so remapping is "uncomment and edit".
pub fn template() -> String {
    let mut s = String::from(
        "// Oxru keyboard shortcuts. Saved changes apply instantly.\n\
         //\n\
         // A \"key\" entry replaces ALL default keys of its command; use \"key\": \"\" to unbind.\n\
         // A \"where\" entry says where its keys work, e.g.\n\
         //   { \"command\": \"file.save\", \"where\": [\"editor\", \"terminal\"] }\n\
         // (places: editor, find, tree, treeSearch, sourceControl, commitMessage,\n\
         // terminal, lists, start). Keyboard Shortcuts (→ on a row) sets both.\n\
         // Modifiers: ctrl (also matches ⌘ on macOS), alt, shift. Example: \"ctrl+shift+p\".\n\
         //\n\
         // Defaults — uncomment a line to change it:\n[\n",
    );
    for c in COMMANDS {
        let keys: Vec<&str> = c.default_keys().collect();
        let keys = if keys.is_empty() { vec![""] } else { keys };
        for key in keys {
            let key = serde_json::to_string(key).unwrap_or_default(); // escapes `\\`
            s += &format!(
                "  // {{ \"key\": {key}, \"command\": \"{}\" }}, // {}\n",
                c.id, c.title
            );
        }
    }
    s + "]\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_browser_on_a_mac_sees_mac_keys_and_a_pc_ctrl() {
        let c = Combo::parse("ctrl+shift+p").unwrap();
        {
            let _mac = keys_like(true);
            assert_eq!(c.label(), "⇧⌘P");
            let (_, m) = c.chord();
            assert!(m.mac_cmd && !m.ctrl, "⌘ pressed, not Ctrl");
            {
                let _pc = keys_like(false);
                assert_eq!(c.label(), "Ctrl+Shift+P");
            }
            assert!(mac_keys(), "the inner guard put the Mac's back");
        }
        assert_eq!(mac_keys(), cfg!(target_os = "macos"), "and then this computer's own");
    }

    fn user(key: &str, command: &str) -> UserBinding {
        UserBinding {
            key: Some(key.into()),
            command: command.into(),
            places: None,
        }
    }

    fn user_where(command: &str, places: &[&str]) -> UserBinding {
        UserBinding {
            key: None,
            command: command.into(),
            places: Some(places.iter().map(|p| p.to_string()).collect()),
        }
    }

    /// A `where` entry sets where the keys work and keeps the keys; an
    /// unknown place is an error, not a crash; a key entry leaves `where`.
    #[test]
    fn where_entries_keep_the_keys() {
        let (km, errors) = Keymap::new(&[user_where("file.save", &["editor"])]);
        assert!(errors.is_empty(), "{errors:?}");
        assert!(km.combo_for(Command::Save).is_some(), "Save keeps ⌘S");
        assert!(!km.is_custom(Command::Save));
        assert_eq!(km.places(Command::Save), Some(&[Place::Editor][..]));
        assert!(km.custom_places(Command::Save));
        // Not overridden: the owner's table.
        assert_eq!(km.places(Command::CloseTab), works_in(Command::CloseTab));
        let (km, errors) = Keymap::new(&[user_where("file.save", &["editor", "nowhere"]), user("ctrl+e", "file.save")]);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("unknown place \"nowhere\""));
        assert_eq!(km.places(Command::Save), Some(&[Place::Editor][..]));
        assert_eq!(km.combo_for(Command::Save).map(|c| c.to_config()), Some("ctrl+e".into()));
        // Every place's id reads back.
        for p in Place::ALL {
            assert_eq!(Place::from_id(p.id()), Some(p));
        }
    }

    const CTRL: Modifiers = Modifiers {
        ctrl: true,
        ..Modifiers::NONE
    };
    const CMD: Modifiers = Modifiers {
        mac_cmd: true,
        command: true,
        ..Modifiers::NONE
    };

    /// F11 is full screen off macOS only: a Mac's F11 is the system's
    /// (its own ⌃⌘F does it there, from the Window menu).
    #[test]
    fn full_screen_is_f11_off_macos() {
        let (km, _) = Keymap::new(&[]);
        let f11 = km.combo_for(Command::FullScreen).map(|c| c.label());
        if cfg!(target_os = "macos") {
            assert_eq!(f11, None);
        } else {
            assert!(f11.as_deref().is_some_and(|l| l.contains("F11")), "{f11:?}");
        }
    }

    /// No default is ⌥↵, and recording it is refused (`record_binding`).
    #[test]
    fn alt_enter_is_never_a_shortcut() {
        assert!(Combo::parse("alt+enter").unwrap().is_reserved());
        assert!(Combo::parse("alt+shift+enter").unwrap().is_reserved());
        assert!(!Combo::parse("ctrl+alt+enter").unwrap().is_reserved());
        let (km, _) = Keymap::new(&[]);
        assert!(km.bindings.iter().all(|(c, _)| !c.is_reserved()));
        let (km, errors) = Keymap::new(&[user("alt+enter", "file.save")]);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(km.combo_for(Command::Save).is_none(), "refused, not bound");
    }

    #[test]
    fn defaults_never_conflict() {
        let (km, errors) = Keymap::new(&[]);
        assert!(errors.is_empty(), "{errors:?}");
        for c in COMMANDS {
            assert!(
                km.conflicts(c.command).is_empty(),
                "{} shares a key with {:?}",
                c.id,
                km.conflicts(c.command)
            );
        }
    }

    /// Every command ships with a key (remappable), but the rare ones in
    /// `KEYLESS`, which the palette (and Settings, a menu) reach: a key left
    /// out by mistake still fails here.
    #[test]
    fn every_command_has_a_default_key() {
        for c in COMMANDS {
            assert_eq!(c.keys.is_empty(), KEYLESS.contains(&c.command), "{}: a key, unless it's in KEYLESS", c.id);
        }
    }

    #[test]
    fn command_ids_are_unique_and_titled() {
        let mut seen = std::collections::HashSet::new();
        for c in COMMANDS {
            assert!(seen.insert(c.id), "{} is used twice", c.id);
            assert!(!c.title.is_empty() && c.id.contains('.'), "{}", c.id);
        }
    }

    #[test]
    fn combos_round_trip_through_config_text() {
        for c in COMMANDS {
            for k in c.keys.iter().map(|k| k.strip_prefix("pc:").unwrap_or(k)) {
                let combo = Combo::parse(k).unwrap();
                assert_eq!(Combo::parse(&combo.to_config()), Ok(combo), "{k}");
            }
        }
        let m = Modifiers {
            mac_cmd: true,
            command: true,
            alt: true,
            ..Modifiers::NONE
        };
        assert_eq!(
            Combo::from_press(Key::Num1, Some(Key::Num1), m).to_config(),
            "ctrl+alt+1"
        );
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn keycaps_in_apple_order() {
        assert_eq!(
            Combo::parse("ctrl+alt+shift+c").unwrap().label(),
            "⌥⇧⌘C"
        );
        assert_eq!(
            Combo::parse("ctrl+backspace").unwrap().label(),
            "⌘⌫"
        );
    }

    #[test]
    #[cfg(not(target_os = "macos"))]
    fn keycaps_read_as_words_elsewhere() {
        assert_eq!(Combo::parse("ctrl+shift+e").unwrap().label(), "Ctrl+Shift+E");
    }

    #[test]
    fn parses_combos() {
        let c = Combo::parse("ctrl+shift+p").unwrap();
        assert!(c.ctrl && c.shift && !c.alt && c.key == Key::P);
        assert_eq!(Combo::parse("ctrl+,").unwrap().key, Key::Comma);
        assert_eq!(Combo::parse("F1").unwrap().key, Key::F1);
        assert_eq!(Combo::parse("alt+escape").unwrap().key, Key::Escape);
        assert_eq!(Combo::parse("ctrl++").unwrap().key, Key::Plus);
        assert!(Combo::parse("hyper+x").is_err());
        assert!(Combo::parse("ctrl+nope").is_err());
    }

    #[test]
    fn ctrl_also_matches_cmd() {
        let (km, _) = Keymap::new(&[]);
        assert_eq!(km.command_for(Key::Q, None, CTRL), Some(Command::Quit));
        assert_eq!(km.command_for(Key::Q, None, CMD), Some(Command::Quit));
        assert_eq!(km.command_for(Key::Q, None, Modifiers::NONE), None);
    }

    #[test]
    fn option_letter_matches_by_physical_key() {
        let (km, _) = Keymap::new(&[]);
        let alt = Modifiers {
            alt: true,
            ..Modifiers::NONE
        };
        // ⌥O on macOS: no logical letter, physical O.
        assert_eq!(
            km.command_for(Key::Escape, Some(Key::O), alt),
            Some(Command::OpenFolder)
        );
        assert_eq!(km.command_for(Key::F, None, alt), Some(Command::GoToFile));
    }

    /// A keybindings file naming a command merged away loads without an error.
    #[test]
    fn retired_commands_are_quietly_ignored() {
        let (_, errors) = Keymap::new(&[user("alt+r", "terminal.recent"), user("alt+o", "folder.recent")]);
        assert!(errors.is_empty(), "{errors:?}");
        let (_, errors) = Keymap::new(&[user("alt+r", "terminal.nope")]);
        assert_eq!(errors.len(), 1);
    }

    #[test]
    fn user_binding_replaces_defaults_and_can_unbind() {
        let (km, errors) = Keymap::new(&[
            user("ctrl+shift+x", "app.quit"),
            user("", "app.openSettings"),
        ]);
        assert!(errors.is_empty());
        assert_eq!(km.command_for(Key::Q, None, CTRL), None);
        let shift = Modifiers {
            shift: true,
            ..CTRL
        };
        assert_eq!(km.command_for(Key::X, None, shift), Some(Command::Quit));
        assert_eq!(km.combo_for(Command::OpenSettings), None);
    }

    #[test]
    fn errors_are_reported() {
        let (km, errors) =
            Keymap::new(&[user("ctrl+q", "app.qiut"), user("ctrl+bogus", "app.quit")]);
        assert_eq!(errors.len(), 2);
        assert!(errors.iter().any(|e| e.contains("app.qiut")));
        assert!(errors.iter().any(|e| e.contains("bogus")));
        // Other defaults still work.
        assert_eq!(
            km.combo_for(Command::OpenFolder),
            Combo::parse("ctrl+o").ok()
        );
    }

    #[test]
    fn template_parses_and_every_default_key_is_valid() {
        let parsed: Vec<UserBinding> = json5::from_str(&template()).unwrap();
        assert!(parsed.is_empty());
        // Uncommented, every line is a valid binding — including `ctrl+\\`.
        let live = template().replace("  // {", "  {");
        let parsed: Vec<UserBinding> = json5::from_str(&live).unwrap();
        assert!(parsed.iter().any(|b| b.key.as_deref() == Some("ctrl+\\")));
        for c in COMMANDS {
            for k in c.keys.iter().map(|k| k.strip_prefix("pc:").unwrap_or(k)) {
                assert!(Combo::parse(k).is_ok(), "{k}");
            }
        }
    }
}
