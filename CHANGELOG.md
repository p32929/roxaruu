# Changelog

All notable changes to Roxaruu, newest first. The version goes up by one on every commit, so changes are grouped by GitHub release; each section covers every version since the release before it.

## [0.2.132] - 2026-12-12

Versions 0.2.130 to 0.2.132.

### Added
- Zen terminal (⇧⌥M): the terminal takes the whole window with the file tree hidden, and the same key puts back exactly what was there.

### Changed
- Commit All moved from ⇧⌥M to ⇧⌥K.

### Fixed
- ⌘A, ⌘Z, ⌘C and the other editing keys now act on the text box that has the keyboard (Find, Replace, Search in Files, Go to Line, the palette, the tree's search, the commit message), not on the code behind it.

## [0.2.129] - 2026-12-07

### Fixed
- Terminal output no longer waits for a key press after the window was covered or uncovered.

## [0.2.128] - 2026-11-28

Versions 0.2.115 to 0.2.128.

### Added
- Choose where each key works: Keyboard Shortcuts lists the places a command's key can work from, and each tick is saved to `keybindings.json`.
- Your own theme: "New Theme from This One…" writes every colour of the theme you are previewing to a file of yours; delete your own themes from Select Theme.
- ⌘-click a file path in terminal output to open it: code and text in the editor, a web page, PDF, picture or recording in its own app.
- Terminal: Back to the Bottom (⌘↓) and More Git Actions… (⌥⇧G) in Source Control.

### Changed
- Every key now works only where it makes sense (editor, terminal, tree, Source Control, lists), area by area: Files, Tabs, Search, View, Terminal, Remote access and Source Control.
- Go to File is only ⌥F (⌘P is gone), and works from a terminal too.
- Search in Files works from everywhere; including ignored files is now a setting.
- In light themes, terminal colours made for a dark background are adjusted just enough to read.

### Removed
- Edit a Huge File: a huge file stays read-only.
- The Minimize command; the Window menu's ⌘M from macOS does it.

### Fixed
- After ⌘M and back from the Dock, the window froze on macOS.
- Code highlighting coloured a broken piece of code on its own.

## [0.2.114] - 2026-11-26

Versions 0.2.88 to 0.2.114.

### Added
- Source Control (⇧⌘G): every git repository in the folder, with branch, ahead/behind, staged and unstaged files; stage, unstage, discard, diff, commit, push, pull and history, for one repository or all.
- A compose card in Source Control with the commit message, Commit ▾ and its keys, and how many commits are waiting to push.
- Git colours in the file tree, pinned tabs, and a clickable path in the title bar.
- ⌥C copies a terminal's last output; long commands say when they finish.
- ⌥F finds folders too.
- Recent folders on the empty window; tick several recent folders and open them all at once.
- The palette remembers the commands you pick; Settings can be reset (⌘⌫) and show their defaults.
- Text size in the status bar, and a changed-files badge on Source Control.

### Changed
- A folder always opens with the tree shown and a terminal below it.
- The title bar shows just the project and the file, with the whole path on hover.
- A terminal's ⌥ keys belong to the program running in it (⌥↵ is Claude Code's new line); Commit is ⇧⌘M / ⌥⇧M.
- `install-local.sh` says which version it installs and shows every step.

## [0.2.87] - 2026-11-21

Versions 0.2.65 to 0.2.87.

### Added
- One Open list (⌘O) with recent folders and terminal folders together; ↵ opens the folder, ⌘↵ a terminal in it.
- Recent Terminals, New Window (⌥⇧N) and Open Terminal in Folder (⌥⇧O).
- ⌥M opens the terminal maximized.
- Open in Default App.
- When opening several folders or terminals, Roxaruu asks: this window (↵) or new windows (N).
- ⌘-click (Ctrl-click) a `file:line` in terminal output to open it there.
- A terminal scrolled up shows a scrollbar and "↓ N lines below".
- Tab size and tabs-or-spaces settings; tab-indented files keep their tabs.
- The start screen offers to install the `rox` terminal command.
- Font pickers draw each name in its own font.

### Changed
- Roxaruu asks before closing a running terminal.
- Claude alerts only for conversations.
- Search skips gitignored files by default.
- Rare commands no longer have a default key.
- A mistake saved into `settings.json` shows a warning at once.
- Releases are signed with the same key every time, so macOS keeps what you allowed across updates.
- About a third less memory per window, and much less work per keystroke when colouring code.

### Fixed
- The Dock icon showed in a grey tile.

## [0.2.64] - 2026-11-17

First release on GitHub. Versions 0.2.0 to 0.2.64.

### Added
- Alerts when an agent in a terminal (Claude, Codex…) finishes, asks something or goes quiet: a toast, a tab bell, or a system notification.
- `roxaruu` / `rox` from a terminal opens the folder you're in.
- A key for every command, shown where it applies; tab menus to close others / left / right / saved / all.
- Format Document (⇧⌥F) with rustfmt, ruff, biome, gofmt and others, and format on save.
- Highlighting for 11 more languages (Markdown, YAML, C++, C#, Java, Swift, PHP, Ruby, Lua, SQL).
- Remote access: open any window from a browser on the same Wi-Fi, with a password (`rox --remote on --password …` / `rox --remote off`).
- Huge files open read-only, reading only the lines on screen.
- Tabs scroll sideways and can be dragged to a new place.
- Builds and installers for macOS, Windows and Linux, a one-line `install.sh`, and `uninstall.sh`.
- About Roxaruu, from a click on the version.
- Right-click Copy and Paste in terminals; Ctrl+V pastes in Windows terminals.
- Updates by themselves: checks GitHub, downloads, verifies and installs when you close the app.

### Changed
- Notifications show as Roxaruu's own, and it asks about them once.
- A terminal's history is kept compact: about 1 MB each instead of 12–22 MB.
- Smaller app: 62 MB binary down to 42 MB, with one download per Mac chip.
- Windows terminals run Git Bash or WSL.

### Fixed
- Many fixes for Windows and Linux found on first real launches.
- The app never fails to start silently.

## [0.1.0] - 2026-11-08

### Added
- First version: a keyboard-first code editor with built-in terminals.
- Editor with tabs, find and replace, multi-cursor and line commands.
- File tree, fuzzy Go to File and Search in Files.
- Command palette, JSON themes, fonts and remappable keys, with shortcut hints everywhere.
