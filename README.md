<p align="center">
  <img src="assets/readme/banner.png" alt="WinTahoe: a new look for your Windows" width="100%">
</p>

<p align="center">
  Windows 11 with the look of <b>macOS Tahoe</b>: a menu bar, a glass Dock,<br>
  and Windows' own apps redone to match. All of it is written in Rust.
</p>

<p align="center">
  <a href="https://github.com/Valxor/WinTahoe/releases/latest"><img src="assets/readme/download.png" alt="Download for Windows 11" height="46"></a>
</p>

<p align="center">
  <a href="https://github.com/Valxor/WinTahoe/releases/latest"><img src="https://img.shields.io/github/v/release/Valxor/WinTahoe?label=version&color=0a84ff&labelColor=1c1c1e" alt="Latest version"></a>
  <img src="https://img.shields.io/badge/Windows%2011-x64-0a84ff?labelColor=1c1c1e" alt="Windows 11, x64">
  <img src="https://img.shields.io/badge/languages-15-0a84ff?labelColor=1c1c1e" alt="15 languages">
  <a href="#credits-and-license"><img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache%202.0-0a84ff?labelColor=1c1c1e" alt="MIT or Apache 2.0 license"></a>
</p>

<p align="center">
  <a href="#the-apps">The apps</a> &nbsp;·&nbsp;
  <a href="#install">Install</a> &nbsp;·&nbsp;
  <a href="#going-back-to-plain-windows">Going back</a> &nbsp;·&nbsp;
  <a href="#questions">Questions</a> &nbsp;·&nbsp;
  <a href="#build">Build</a> &nbsp;·&nbsp;
  <a href="README.fr.md">Français</a>
</p>

<br>

<p align="center">
  <img src="screenshots/desktop.png" alt="The WinTahoe desktop: menu bar, windows and Dock" width="100%">
</p>

## What it changes

| In Windows | With WinTahoe |
|:---|:---|
| Taskbar | A **menu bar** at the top and a **Dock** at the bottom |
| File Explorer | **Winder** |
| Start menu and search | A **search** in the middle of the screen, on the Windows key |
| Settings | **Settings** |
| Task Manager | **Monitor** |
| Mouse pointer | The **pointer of macOS**, or the one of Windows |
| App icons | **macOS icons** for 430 well-known apps, the same shape for the others, or your own pictures |
| Message boxes, "Open" and "Save as" of our apps | **Alerts and panels** in the style of WinTahoe |
| Shut down and Restart | The same, plus a **planned shut down** (day and time) and an **automatic restart** every so many hours |
| Notepad, Calculator, Registry Editor, Photos | The same tools in the style of WinTahoe |
| *New* | **Disk**, to see what takes up space |
| *New* | **Shortcuts**, to change keyboard shortcuts |

## The apps

<h3 align="center">Winder</h3>
<p align="center">Your files, with tabs, "Open with" (just once or always) and "Add to the Dock". A folder can have a color and an emoji of its own.</p>
<p align="center"><img src="screenshots/winder.png" alt="Winder, the file manager" width="820"></p>

<h3 align="center">App icons</h3>
<p align="center">430 well-known apps have a real macOS icon, in the Dock, on the desktop and in the search. The others take the same shape.</p>
<p align="center"><img src="screenshots/icons.png" alt="78 of the app icons" width="820"></p>

<h3 align="center">Monitor</h3>
<p align="center">Processor, memory, disks, network, graphics card and temperatures at a glance.</p>
<p align="center"><img src="screenshots/monitor.png" alt="Monitor, the task manager" width="820"></p>

<table>
  <tr>
    <td width="50%" align="center" valign="top"><img src="screenshots/search.png" alt="The search"><br><b>Search</b><br>Apps, files and folders, on the Windows key</td>
    <td width="50%" align="center" valign="top"><img src="screenshots/planned.png" alt="The planned shut down and the automatic restart"><br><b>Planned shut down</b><br>Or a restart every so many hours, with a minute to call it off</td>
  </tr>
  <tr>
    <td width="50%" align="center" valign="top"><img src="screenshots/alerts.png" alt="Alerts"><br><b>Alerts</b><br>Each message with an icon for its kind</td>
    <td width="50%" align="center" valign="top"><img src="screenshots/files.png" alt="The open panel"><br><b>Open and save</b><br>Panels of our own for files, folders, colors and fonts</td>
  </tr>
  <tr>
    <td width="50%" align="center" valign="top"><img src="screenshots/settings.png" alt="Settings"><br><b>Settings</b><br>Colors, Dock, wallpapers and Windows itself</td>
    <td width="50%" align="center" valign="top"><img src="screenshots/photos.png" alt="Photos"><br><b>Photos</b><br>A plain viewer that leaves room for the picture</td>
  </tr>
  <tr>
    <td width="50%" align="center" valign="top"><img src="screenshots/shortcuts.png" alt="Shortcuts"><br><b>Shortcuts</b><br>Every keyboard shortcut in one place</td>
    <td width="50%" align="center" valign="top"><img src="screenshots/installer.png" alt="The installer"><br><b>Installer</b><br>Pick what you want, remove it from the same window</td>
  </tr>
</table>

## Install

1. Download `WinTahoe.exe` from the [latest release](https://github.com/Valxor/WinTahoe/releases/latest). It needs Windows 11 (x64).
2. Open it and accept the administrator prompt.
3. Choose **Full** or **Minimal**, then the parts you want.

| Choice | What it does |
|:---|:---|
| **Minimal** | Installs WinTahoe and leaves Windows' apps as they are |
| **Full** | No longer offers Windows' Calculator, Photos, Notepad and Media Player. They stay on the PC and come back when WinTahoe is removed |

> [!NOTE]
> The program is not signed: Windows SmartScreen may warn the first time.

## Going back to plain Windows

Open Settings → Personalization → **Restore the default Windows theme**, or choose "Remove WinTahoe" in the installer.

WinTahoe writes down Windows' settings before changing them and puts them back when it leaves.

## Questions

<details>
<summary><b>How do I hide the top bar as on a Mac?</b></summary>
<br>

Right-click an empty part of the bar and choose "Automatically Hide the Menu Bar". It comes back when the pointer touches the edge of the screen. The Dock has the same option.

</details>

<details>
<summary><b>How do I resize the Dock?</b></summary>
<br>

Drag the line before the Trash up or down. For the icons alone, use the sliders in Settings → Taskbar.

</details>

<details>
<summary><b>How do I get the Windows mouse pointer back?</b></summary>
<br>

Turn off the macOS pointer in Settings → Personalization.

</details>

<details>
<summary><b>How do updates work?</b></summary>
<br>

WinTahoe looks for a new version every 4 hours and tells you. Nothing is installed until you click. The update window shows what is new, and the signature is checked first. WinTahoe does not take the updates of WinRust.

</details>

<details>
<summary><b>Where do I report a problem?</b></summary>
<br>

In the [issues of this repository](https://github.com/Valxor/WinTahoe/issues), not at WinRust.

</details>

## Build

Rust 1.95 or later with the MSVC tools:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-all.ps1
```

The installer is `target\release\plugin-launcher.exe`. See [CONTRIBUTING.md](CONTRIBUTING.md) to take part.

## Credits and license

WinTahoe is a fork of [WinRust](https://github.com/HuhDept/WinRust), made by HuhDept and its contributors. 288 of the app icons come from the [MacTahoe icon theme](https://github.com/vinceliuice/MacTahoe-icon-theme) by Vince Liuice (GPL 3.0). See [CREDITS.md](CREDITS.md).

The code is licensed under either [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), at your option, like WinRust.

<p align="center">
  <sub>WinTahoe is not affiliated with WinRust, Apple or Microsoft.<br>macOS is a trademark of Apple Inc.; Windows is a trademark of Microsoft.<br>The names and icons of apps belong to their owners. To have one removed, <a href="https://github.com/Valxor/WinTahoe/issues">open an issue</a>.</sub>
</p>
