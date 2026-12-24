# Roxaruu

**A keyboard-first code editor with terminals built in.**

Every action in Roxaruu has a keyboard shortcut, and the shortcuts that work *right where you are* are always on screen: in the editor you see the editor's keys, in a terminal the terminal's, in a list or a dialog its own. You never have to remember a shortcut or dig through a menu to find one. It runs on macOS, Windows and Linux, and you can use it from any browser too, even on a Linux server with no screen.

![Roxaruu's start screen](media/demo.png)

▶ **[Watch the video](https://cdn.jsdelivr.net/gh/p32929/roxaruu@master/media/demo.mp4)** (1 min): a script that opens three Terminal windows opens them as tabs in Roxaruu instead, with every shortcut on screen.

## Why I made it

I usually work on several projects at the same time, and I start them with a bash script that runs each part in its own terminal. That's where it gets messy: every script opens another terminal *window*. On a big project (say a Flutter app with a few variants, each talking to different backends) I end up with a pile of terminal windows and no idea which is which. Managing them took more effort than the work itself.

I looked for something that already solved this, didn't like what I found, so I made Roxaruu: one window per project, its code and all its terminals together, organised, and everything reachable from the keyboard.

## What it does

**Keyboard first**
1. Every action is a named command with a shortcut, and every shortcut can be changed, along with where it works: in **Edit Keyboard Shortcuts** (from the palette, or F1), **Enter** on a command records a new key, and **→** lists the places its key can work from (the editor, the file tree, a terminal, Source Control…) to tick or untick. Both are saved to `keybindings.json`.
2. The keys that work where you are are shown at the bottom of the screen (the editor's under the tabs, the terminal's and the file tree's in the status bar), and they change as you move around.
3. **F1** shows every shortcut. **Ctrl+Shift+P** (**⇧⌘P** on a Mac) finds any command by name; the ones you picked last come first.

**Terminals**
1. Built in, as tabs, or all of a project's terminals at once in a grid.
2. On macOS, a script that opens new Terminal windows opens tabs in Roxaruu instead (exactly my problem above).
3. Each tab says what its program is doing: printing, running, or gone quiet (maybe stuck, maybe waiting for you).
4. Works with Claude Code and other coding agents: you're told when one has finished or needs you, even when you're looking at something else (a conversation, not a script's `claude -p`). Any command that ran 10 seconds or more says so too when it finishes, unless you were watching it.
5. Closing a terminal that's still running something asks first. **Ctrl+click** (**⌘-click**) a link to open it, a `file:line` in an error to open that file at that line, or a file's path: code and text open in Roxaruu, a web page, PDF or picture in its own app (never anything that could run). **Alt+C** (**⌥C**) copies what the last command printed.
6. **Ctrl+O** (**⌘O** on a Mac) opens one list of every folder you've opened, as a project or with a terminal in it, newest first (**Ctrl+S** / **⌘S** sorts them by name). **Enter** opens the folder (in a window that already has one, or terminals, it asks: here in its place, or a new window); **Ctrl+Enter** (**⌘↵**) opens a terminal in it instead. Select several (numbered in the order they'll open) and **Ctrl+Enter** opens a terminal in each, side by side, filling the window. In a window that already has things open, a terminal asks too, one or several: here, or a new window. Type a path, or pick **Browse…**, to go to any other folder (**Tab** goes into a folder, **Shift+Tab** up); its last row is **New Window** (**Alt+Shift+N** / **⌥⇧N**), an empty one with no folder.

**Editor**
1. Syntax highlighting for 23 languages (and the basics — comments, strings, keywords, calls, types — for any other code), tabs, split view, find and replace, go to line, go to a file or folder by name, search across the whole project.
2. Opens huge files instantly: it reads only what's on screen.
3. Files reopen where you left them, with the cursor and scroll position.
4. The file tree shows what git says changed (a changed file yellow with M, a new one green with U, and the folders they're in), for the folder's own repository and any projects inside it.
5. The title bar names the project and the file in front (its whole path on hover); a click shows it in the file tree.
6. Pin a tab (right-click it) to keep it at the left: Close Others and Close All leave it open, and it stays pinned next time. Terminals too.

**Source control (git)**
1. **Ctrl+Shift+G** (**⇧⌘G**, or the file tree's branch button, which shows how many files changed) shows every git repository in the folder (its own, and projects or worktrees inside it), each with its branch, how far ahead or behind it is, and its staged and changed files.
2. **Space** stages or unstages a file (or all of a repository's), **Enter** shows its changes (added lines green, removed red), **Alt+Shift+O** (**⌥⇧O**) opens the file itself, **Ctrl+Alt+Backspace** (**⌃⌥⌫**) discards them (asks first; new files go to the trash). With the mouse, the row you point at has the same as buttons: open the file, discard, stage (+) or unstage (−); a repository's or a group's stage or discard all of it. **Alt+Shift+C** (**⌥⇧C**, or the header's button) collapses every repository, and again opens them all. **↵** on History lists the recent commits, and on a commit shows what it changed.
3. At the top, a compose card: the commit message, what a commit takes in ("6 repositories · 6 files"), **Commit** (the repository you're on) with a **▾** for the rest (Commit All, Push, Push All, Pull, Pull All, Stage All, each with its key), and **↑ N** once there are commits to push. Their keys work while Source Control is showing, from it, the editor or a terminal (hidden, they do nothing, so a terminal's program keeps its ⌥ keys): **Ctrl+Shift+M** (**⇧⌘M**) commits the repository you're on: what's staged, or everything if nothing is. **Alt+Shift+K** (**⌥⇧K**) commits every repository with changes, with the same message.
4. **Alt+P** / **Alt+L** (**⌥P** / **⌥L**) push and pull; add **Shift** to push or pull every repository at once. A branch that was never pushed is pushed to its remote. It uses git and your git login as they are: nothing to set up, nothing extra installed.

**Remote access**
1. Turn it on, set a password, and open the address in any browser, on another computer or a phone. You get the same window, with all its files and terminals.
2. Install it on a **Linux server** (no screen needed) and code on that machine from your browser: `rox --remote on --password <password>`.
3. The browser draws the window itself, so it stays smooth even on a small server without a graphics card.
4. Keys follow your device: a Mac's browser gets ⌘ shortcuts even when the server runs Linux.

**Make it yours**
1. Settings, shortcuts and colour themes are plain JSON files in `~/.config/roxaruu/`. Edits apply as soon as you save. **Ctrl+,** (**⌘,**) lists the settings to search and change; one you've changed says what its default was, and **Ctrl+Backspace** (**⌘⌫**) puts it back.
1. **Ctrl+=** / **Ctrl+-** (**⌘=** / **⌘−**) make all text bigger or smaller, kept for next time; the status bar shows by how much, and a click on it (or **Ctrl+0** / **⌘0**) goes back.
2. Four themes built in (Oxide, Oxide Light, Midnight, Moss), or make your own: in **Select Theme**, pick the closest one, then **New Theme from This One…** (the last row) writes every colour of it to a file of yours, switches to it and opens it; each save shows. **Ctrl+Backspace** (**⌘⌫**) on one of yours in that list, or its trash button, deletes it (to the Trash). A terminal program's colours made for the other kind of background (Claude Code's on a light theme) are adjusted just enough to stay readable. Pick a UI font and a code font, or use any font file.
3. Also included: a clipboard history, a to-do list, and recent folders (an empty window lists the last ones, with their branch; tick several with the checkbox a row shows under the pointer, **Space** or **Tab**, or Ctrl-/Shift-click, and **Enter** opens them all, the first in this window; **Esc** deselects them all. Open… and the clipboard history work the same way).

**Updates by itself**
1. Now and then Roxaruu checks GitHub for a new release, downloads it in the background, checks it against the release's SHA-256 sums, and installs it when you close the last window. Or restart right away from the version in the status bar (or **Check for Updates** from the command palette).
2. Installed with the `.deb`, it opens a terminal with the `apt` command, since that needs your password. Built from source or unzipped, it tells you a new version is out.
3. Turn it off with `"updates": false` in settings. `rox --update` updates from a terminal (on a server, say).

## Install

One line, on macOS, Linux, or Windows in Git Bash. It picks the right file for your system from the latest release and installs it:

```sh
curl -fsSL https://raw.githubusercontent.com/p32929/roxaruu/master/install.sh | sh
```

Or download the file for your system from the [latest release](https://github.com/p32929/roxaruu/releases/latest):

### macOS (Apple Silicon and Intel)

1. Open `roxaruu_v<version>_macos_apple-silicon.dmg` (M1 and later) or `roxaruu_v<version>_macos_intel.dmg` (older Macs; Apple menu → About This Mac says which), and drag **Roxaruu** into **Applications**.
2. The first time, right-click Roxaruu in Applications and choose **Open**, then **Open** again. It isn't notarized by Apple yet, so a plain double-click is refused. Or, in a terminal: `xattr -cr /Applications/Roxaruu.app`.
3. Once it has run, right-click a folder in Finder: **Quick Actions → Open in Roxaruu**.

### Windows (10 and 11, 64-bit)

1. Run `roxaruu_v<version>_windows_x64_setup.exe`. It installs for you only (no admin password) and adds Roxaruu to the Start Menu, the `rox` command, and **Open with Roxaruu** to File Explorer's right-click menu for folders.
2. If Windows says "Windows protected your PC", choose **More info → Run anyway** (the installer isn't signed yet).

Or unzip `roxaruu_v<version>_windows_x64.zip` anywhere and run `roxaruu.exe`.

Terminals on Windows run **Git Bash** (or WSL), so install [Git for Windows](https://git-scm.com/downloads/win) if you haven't. Roxaruu gives you the link if you open a terminal without it.

### Linux (64-bit)

1. Debian, Ubuntu, Mint, Pop!_OS: `sudo apt install ./roxaruu_v<version>_linux_x64.deb`
2. Anything else: unpack `roxaruu_v<version>_linux_x64.tar.xz`; the program is `bin/roxaruu` (copy `share/` into `~/.local/share/` for the app-menu entry).
3. On a server with no screen, install Xvfb as well (`sudo apt install xvfb`) to use it through remote access.
4. Once it has run, Dolphin and Nemo have **Open in Roxaruu** when you right-click a folder. (Not Files/Nautilus: its only menu for this, Scripts, shows on files too.)

### Uninstall

One line removes Roxaruu and everything it wrote (settings, keys, themes, open tabs, recent folders, logs), however it was installed. It lists what it found and asks first:

```sh
curl -fsSL https://raw.githubusercontent.com/p32929/roxaruu/master/uninstall.sh | sh
```

To keep your settings, keys and themes for later: `curl -fsSL https://raw.githubusercontent.com/p32929/roxaruu/master/uninstall.sh | sh -s -- --keep-settings`. On Windows, removing it from Settings › Apps works too, but leaves your settings behind.

## Getting started

1. Open a folder with **Ctrl+O** (**⌘O** on a Mac: recent folders, or type a path), or from a terminal: `rox` for the one you're in, or `rox <folder>` (installed with the app; dragged from the disk image, the start screen offers **Install the rox Terminal Command**). Opened from the app list (Dock, Start Menu, Spotlight), it starts with no folder. A folder always opens the same way: the file tree shown and a terminal below, 40% of the window high.
2. **Alt+T** shows or hides the terminal, **Alt+M** shows it filling the window (opening one if there is none), **Alt+N** opens another one.
3. **F1** shows every shortcut; the keys for wherever you are are always at the bottom of the screen.

**Remote access**

1. In the app: **Ctrl+Alt+Shift+R** (**⌥⇧⌘R** on a Mac), or **Remote Access: On / Off** from the command palette. Set a password, then open the address it shows. You can also choose to use it *only* from the browser, which hides the windows on this computer.
2. From a terminal (works on a server too): `rox --remote on --password <password> [folder]` prints the address, and `rox --remote off` turns it off.
3. The password is only kept in memory, never saved, and the connection is HTTPS. The first visit warns that the certificate isn't trusted, because it's your own computer's: continue, then sign in.

## Where it stands

Roxaruu works on **macOS, Windows and Linux**, and every feature is meant to work on all three. I use a Mac every day, so that's where it's had the most real use; Windows and Linux are tested, but much less in daily work. If something doesn't work for you on any system, please [open an issue](https://github.com/p32929/roxaruu/issues). It helps a lot.

I tried to keep it versatile, solid and organised, but I won't pretend it replaces a full IDE. It still has a long way to go. What it does today, it does well, and it gets my work done every day.

## Q&A

**What does "Roxaruu" mean?**

It comes from the movie *Megamind*, where the name gets called out in a scene ([this one](https://youtu.be/Hjvu9JqPf5I?t=52)). It stuck with me, and the "ru" fits, because it's written in **Ru**st. It just felt like an interesting name for this project.

**What is it built with?**

Rust, with [egui](https://github.com/emilk/egui) for the interface, wgpu for drawing, and tree-sitter for syntax highlighting.

**Do I need anything else installed?**

No, except Git Bash (or WSL) on Windows for the terminals, and Xvfb on a Linux server without a screen.

## Build from source

Needs [Rust](https://rustup.rs). `./install-local.sh` builds and installs it on macOS and Linux (and on Windows from Git Bash); add `--force-close` to close every running Roxaruu first (unsaved changes in them are lost); `cargo run --release` runs it from the checkout. Linux also needs: `libxkbcommon-dev libwayland-dev libdbus-1-dev`.

Working on it: run `git config core.hooksPath .githooks` once. Then every commit bumps the patch version by itself (`ROXARUU_NO_BUMP=1` to skip it), and every `git push` first runs your system's whole test suite on your machine, and stops if it fails. `.githooks/test-all` runs the tests by hand; each one shows as it finishes (`✓ passed  1.2s  name` or `✗ FAILED`). `.githooks/ci-tests` runs Linux's and Windows' tests on GitHub (side by side, nothing released; macOS's run on your Mac before each push) and follows them in your terminal.

**Releases.** `.githooks/release` (or "Run workflow" on GitHub's Actions page, which asks nothing) builds, tests and packages Windows, macOS and Linux, then publishes release `v<version>` from `Cargo.toml` with all the downloads above. A failed test doesn't hold the release back; its notes say which system failed. CI never runs by itself.

## License

[MIT](LICENSE)

## Contributing

Contributions are very welcome, and thank you for even thinking about it. One small request: before you start on a change, please [open an issue](https://github.com/p32929/roxaruu/issues) first and tell me about the problem or the idea. That way we can talk it through, agree on the approach, and make sure it fits where Roxaruu is going, so your time and effort don't end up wasted on a pull request I can't merge. Bug reports and suggestions on their own help a lot too.

## You might also like

<p><a href="https://openstore.pfay.workers.dev/more/p32929/roxaruu/personal/0"><picture><source media="(prefers-color-scheme: dark)" srcset="https://openstore.pfay.workers.dev/more/p32929/roxaruu/personal/0-dark.svg"><img src="https://openstore.pfay.workers.dev/more/p32929/roxaruu/personal/0-light.svg" width="50%" align="top" alt="More apps by p32929 on OpenStore (1)"></picture></a><a href="https://openstore.pfay.workers.dev/more/p32929/roxaruu/personal/1"><picture><source media="(prefers-color-scheme: dark)" srcset="https://openstore.pfay.workers.dev/more/p32929/roxaruu/personal/1-dark.svg"><img src="https://openstore.pfay.workers.dev/more/p32929/roxaruu/personal/1-light.svg" width="50%" align="top" alt="More apps by p32929 on OpenStore (2)"></picture></a><br><a href="https://openstore.pfay.workers.dev/more/p32929/roxaruu/personal/2"><picture><source media="(prefers-color-scheme: dark)" srcset="https://openstore.pfay.workers.dev/more/p32929/roxaruu/personal/2-dark.svg"><img src="https://openstore.pfay.workers.dev/more/p32929/roxaruu/personal/2-light.svg" width="50%" align="top" alt="More apps by p32929 on OpenStore (3)"></picture></a><a href="https://openstore.pfay.workers.dev/more/p32929/roxaruu/personal/3"><picture><source media="(prefers-color-scheme: dark)" srcset="https://openstore.pfay.workers.dev/more/p32929/roxaruu/personal/3-dark.svg"><img src="https://openstore.pfay.workers.dev/more/p32929/roxaruu/personal/3-light.svg" width="50%" align="top" alt="More apps by p32929 on OpenStore (4)"></picture></a></p>

<p><a href="https://p32929.github.io/share/?repo=roxaruu"><picture><source media="(prefers-color-scheme: dark)" srcset="https://p32929.github.io/readme/footer-share-dark.svg"><img src="https://p32929.github.io/readme/footer-share-light.svg" width="50%" align="top" alt="Share this project with your friends in one click"></picture></a><a href="https://p32929.github.io/support/"><picture><source media="(prefers-color-scheme: dark)" srcset="https://p32929.github.io/readme/footer-support-dark.svg"><img src="https://p32929.github.io/readme/footer-support-light.svg" width="50%" align="top" alt="If you like my work and want to support me, feel free to support"></picture></a><br><a href="https://openstore.pfay.workers.dev/add"><picture><source media="(prefers-color-scheme: dark)" srcset="https://p32929.github.io/readme/footer-join-dark.svg"><img src="https://p32929.github.io/readme/footer-join-light.svg" width="100%" align="top" alt="Put your own apps on OpenStore: free, your listing lives in your own repo"></picture></a></p>
