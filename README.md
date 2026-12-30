# WinTahoe

English · [Français](README.fr.md)

Windows 11 with the look of **macOS Tahoe**: a menu bar, a glass Dock, and Windows' own apps redone to match. All of it is written in Rust.

> WinTahoe is a fork of [WinRust](https://github.com/HuhDept/WinRust), made by HuhDept and its contributors.

![The WinTahoe desktop](screenshots/desktop.png)

## What it changes

| In Windows | With WinTahoe |
|---|---|
| Taskbar | A **menu bar** at the top and a **Dock** at the bottom. Both can hide and come back when the pointer touches the edge |
| File Explorer | **Winder**, with "Open with" (just once or always) and "Add to the Dock" |
| Start menu and search | A **search** in the middle of the screen, on the Windows key |
| Settings | **Settings** |
| Task Manager | **Monitor**: processor, memory, disks, network, graphics card and temperatures |
| Notepad, Calculator, Registry Editor, Photos | The same tools in the style of WinTahoe |
| | **Disk**, to see what takes up space, and **Shortcuts**, to change keyboard shortcuts |

## Screenshots

| | |
|---|---|
| **Winder** ![Winder](screenshots/winder.png) | **Monitor** ![Monitor](screenshots/monitor.png) |
| **Settings** ![Settings](screenshots/settings.png) | **Photos** ![Photos](screenshots/photos.png) |
| **Shortcuts** ![Shortcuts](screenshots/shortcuts.png) | **Installer** ![Installer](screenshots/installer.png) |

## Install

1. Download `WinTahoe.exe` from the [latest release](https://github.com/Valxor/WinTahoe_Update/releases/latest). It needs Windows 11 (x64).
2. Open it and accept the administrator prompt.
3. Choose **Full** or **Minimal**, then the parts you want.

| | |
|---|---|
| **Minimal** | installs WinTahoe and leaves Windows' apps as they are |
| **Full** | no longer offers Windows' Calculator, Photos, Notepad and Media Player. They stay on the PC and come back when WinTahoe is removed |

The program is not signed: Windows SmartScreen may warn the first time.

## Going back to plain Windows

Settings → Personalization → **Restore the default Windows theme**, or "Remove WinTahoe" in the installer. WinTahoe writes down Windows' settings before changing them and puts them back when it leaves.

## Questions

**How do I hide the top bar as on a Mac?**
Right-click an empty part of the bar and choose "Automatically Hide the Menu Bar". The Dock has the same option.

**How do updates work?**
WinTahoe looks for a new version once a day and tells you. Nothing is installed until you click. The update window shows what is new, and the signature is checked first. WinTahoe does not take the updates of WinRust.

**Where do I report a problem?**
In the [issues of this repository](https://github.com/Valxor/WinTahoe/issues), not at WinRust.

## Build

Rust 1.95 or later with the MSVC tools:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-all.ps1
```

The installer is `target\release\plugin-launcher.exe`. See [CONTRIBUTING.md](CONTRIBUTING.md) to take part.

## Credits and license

See [CREDITS.md](CREDITS.md). WinTahoe is licensed under either [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), at your option, like WinRust.

WinTahoe is not affiliated with WinRust, Apple or Microsoft. macOS is a trademark of Apple Inc.; Windows is a trademark of Microsoft.
