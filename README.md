# <img src="packaging/io.github.evandro777.FastMoji.svg" width="36" height="36" alt=""> FastMoji

[![CI](https://github.com/evandro777/FastMoji/actions/workflows/ci.yml/badge.svg)](https://github.com/evandro777/FastMoji/actions/workflows/ci.yml)
[![Flatpak](https://github.com/evandro777/FastMoji/actions/workflows/flatpak.yml/badge.svg)](https://github.com/evandro777/FastMoji/actions/workflows/flatpak.yml)
[![AppImage](https://github.com/evandro777/FastMoji/actions/workflows/appimage.yml/badge.svg)](https://github.com/evandro777/FastMoji/actions/workflows/appimage.yml)
[![VirusTotal](https://github.com/evandro777/FastMoji/actions/workflows/virustotal.yml/badge.svg)](https://github.com/evandro777/FastMoji/actions/workflows/virustotal.yml)
[![made-for-linux](https://img.shields.io/badge/Linux-1f425f?logo=linux)](https://www.linux.org/)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-orange)](https://opensource.org/licenses/GPL-3.0)

A popup emoji picker for Linux that is **light and fast**. Written in Rust with [Slint](https://slint.dev). On X11 it opens centered on the mouse pointer, inside the monitor the pointer is on.

FastMoji is inspired by [Emote](https://github.com/tom-james-watson/Emote) by Tom Watson, a great GTK4 picker. FastMoji keeps the same idea (press a shortcut, search, pick, and the emoji is pasted into the app you were using) and focuses on startup time and memory:

|                                               | Emote 4.0.2 (Python + GTK) | FastMoji       |
|-----------------------------------------------|----------------------------|----------------|
| Idle memory (resident)                        | ~99 MB                     | **~23 MB**     |
| Memory with the picker shown                  | ~99 MB                     | **~27 MB**     |
| Shortcut to window mapped                     | median 130 ms              | **6–12 ms**    |
| Per-keystroke search                          | not measured               | **0.2–0.3 ms** |
| Launch to window, not resident, native binary | not measured               | **~57 ms**     |
| Launch to window, not resident, Flatpak       | not measured               | **~0.5 s**     |

The Flatpak build matches the native one when resident (23 MB idle, 27 MB shown, about 6 ms to open). The "not resident" rows are the *Keep FastMoji in memory* option turned off: FastMoji itself needs about 55 ms to start, and about 450 ms of the Flatpak figure is Flatpak setting up its sandbox, so Flatpak users who care about speed should leave the option on. Measured on one machine (Cinnamon, X11).

Page: <https://evandro777.github.io/FastMoji/>

![FastMoji searching for hearts](docs/screenshots/search.png)

## Features

- Instant search, 9 categories that follow scrolling, and your recent emojis first
- Keyboard first: arrows (also while typing), `Enter` copy and paste, `Ctrl+F` search, `Ctrl+Tab` categories (or `Up` from the top row to reach the category bar, then `Left`/`Right`, `Down` to go back), `Esc` clear the search, then close
- Click copies and pastes
- Appearance (system, light or dark), skin tone, emoji size and automatic paste preferences
- Global shortcut (default `Ctrl+Alt+.`) on X11
- Optional: **do not stay in memory** (see below)
- Follows the desktop's light/dark theme
- Translated into Português (Brasil), Français, Deutsch, Español, Italiano, 日本語 and 中文: the interface and the emoji names and search keywords (CLDR data, accent-insensitive, English keywords keep working). It follows the system locale; change it in Preferences

## Status

Early pilot. Works on **X11** (tested on Cinnamon): global shortcut, clipboard and automatic paste. On **Wayland** the picker uses the native clipboard of its focused window. Bind a key to `fastmoji --toggle` to open it. Automatic paste is available when the desktop's RemoteDesktop portal supports keyboard access (GNOME, KDE Plasma and newer COSMIC versions). The first selection requests keyboard permission and is copied for manual paste; subsequent selections use the granted session until FastMoji exits or permission is revoked. Enable Automatic paste in Preferences to request permission again. Wayland automatic paste sends Ctrl+V after the picker hides, so use manual paste in applications that require a different shortcut. Cinnamon Wayland currently lacks the portal and supports manual paste.

## Keyboard shortcut

- **X11: the in-app shortcut** (Preferences). It is instant because FastMoji stays in memory. On Cinnamon avoid combos with `Super`: while the menu opens on a bare `Super` tap, a quick `Super+key` never reaches FastMoji (only holding the keys works). Use `Ctrl+.` or the default `Ctrl+Alt+.`.
- **Wayland:** In Preferences, click **Copy command** and paste it into a custom shortcut in your desktop's keyboard settings. The command targets the FastMoji build you are running.
- **Desktop shortcut** running `flatpak run io.github.evandro777.FastMoji` (or `fastmoji --toggle` on Wayland): works everywhere, but `flatpak run` takes about 0.5 s, so the first keys you type land in the previous window.
- **Fast desktop shortcut** (needs `socat`): it writes to the running instance's socket and starts the Flatpak only if nobody answers. Use `toggle` instead of `show` if the key should also close the picker.

```bash
sh -c 'echo show | socat - UNIX-CONNECT:$XDG_RUNTIME_DIR/app/io.github.evandro777.FastMoji/fastmoji.sock || flatpak run io.github.evandro777.FastMoji'
```

For the AppImage the 0.5 s `flatpak run` delay does not apply (no sandbox), but the socket path differs (`$XDG_RUNTIME_DIR/fastmoji.sock`), so the same trick is:

```bash
sh -c 'echo show | socat - UNIX-CONNECT:$XDG_RUNTIME_DIR/fastmoji.sock || /path/to/FastMoji-<version>-x86_64.AppImage'
```

## Install

### Flatpak

#### Install from file (no updates)

A `.flatpak` file downloaded from Releases is a one-off install (will not auto update). To get automatic updates, go to [Install with automatic updates](<#Install with automatic updates>).

Download `FastMoji-<version>-x86_64.flatpak` from [Releases](https://github.com/evandro777/FastMoji/releases), then execute:

```bash
flatpak install --user ~/Downloads/FastMoji-<version>-x86_64.flatpak
```

#### Install with automatic updates

This app is not in Flathub yet. You need to add this repository as a remote. Every release is also published as a Flatpak remote, so `flatpak update` (or your software centre) keeps the app updated.

```bash
flatpak remote-add --system --if-not-exists fastmoji https://evandro777.github.io/FastMoji/fastmoji.flatpakrepo
flatpak install --system fastmoji io.github.evandro777.FastMoji
```

**`--system` vs `--user` matters for updates.** Linux Mint's Update Manager (and probably other software centres) only looks at *system-wide* Flatpaks; a `--user` install never appears there. With `--user`, update by hand: `flatpak update --user` (a plain `flatpak update` only checks the system installation).

The remote is GPG-signed (system-wide installs refuse unsigned remotes), but the key lives in this same repository, so it is only as trustworthy as the repository it is built from. It needs the Flathub remote for the runtime (`flatpak remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo`, with `--system` or `--user` to match).

### AppImage (with delta updates)

Download `FastMoji-<version>-x86_64.AppImage` from [Releases](https://github.com/evandro777/FastMoji/releases), then execute:

```bash
sudo chmod +x ~/Downloads/FastMoji-<version>-x86_64.AppImage
~/Downloads/FastMoji-<version>-x86_64.AppImage
```

It uses the fontconfig, xkbcommon and X11 libraries already on your system.

For a keyboard shortcut use the command `/path/to/FastMoji-<version>-x86_64.AppImage --toggle` (it must point at the file, so keep it in a fixed place).

The AppImage does not update itself, but it has update information built in, so a tool such as [AppImageUpdate](https://github.com/AppImageCommunity/AppImageUpdate) (`appimageupdatetool FastMoji-*.AppImage`), [Gear Lever](https://github.com/mijorus/gearlever) or [AppManager](https://github.com/kem-a/AppManager) downloads only the changed parts of the next release.

## Build & Configurations

[Build and configurations information](BUILD.md)

## Other FastApps

- [FastClipboard](https://github.com/evandro777/FastClipboard): Tiny clipboard history for Linux. Written in Rust with Slint.
- [FastProcMan](https://github.com/evandro777/FastProcMan): Lightweight Linux process manager built with Rust + Slint.

## Contributing and releases

See [`CONTRIBUTING.md`](CONTRIBUTING.md) to build, test and send a change, and [`RELEASING.md`](RELEASING.md) for how a release is cut. CI (format, clippy, tests, a `cargo audit` check of dependencies against RustSec, packaging checks, and a Flatpak build) runs on every pull request.

## License

GPL-3.0-or-later (see `LICENSE`). Emoji data, the Noto font and libraries are covered in [`THIRD_PARTY.md`](THIRD_PARTY.md). Thanks to Tom Watson and the Emote contributors for the idea.
