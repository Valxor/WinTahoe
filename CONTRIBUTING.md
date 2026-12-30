# Contributing to WinTahoe

Bug reports, fixes and ideas are welcome.

## Reporting a bug

Open an [issue](https://github.com/Valxor/WinTahoe/issues/new/choose) with:

- the version of WinTahoe (Settings → About) and of Windows;
- the steps that lead to the problem, and what you expected;
- a screenshot or the error message;
- if the installer is involved, the end of `%ProgramData%\plugin-launcher\install.log`.

Please do not report a problem seen in WinTahoe to WinRust. If you also see it in WinRust without WinTahoe, reporting it [there](https://github.com/HuhDept/WinRust/issues) helps.

## Proposing a change

1. For a large change, open an issue first so that we can talk about it.
2. One pull request holds one fix or one feature.
3. Check the code before sending it:

   ```powershell
   powershell -ExecutionPolicy Bypass -File scripts\check.ps1
   ```

4. If the change can be seen, add a screenshot.

You need Rust 1.95 or later with the MSVC tools. `scripts\build-all.ps1` builds everything.

## Good to know

- **Test in a virtual machine** whatever touches the installation, the bar or the desktop: these programs change Windows.
- A Windows setting is saved before it is changed, and put back on removal.
- The administrator prompts (UAC) of Windows are neither changed nor bypassed.
- Texts go through `t!` and `tf!`, in all 15 languages if you can. A missing one shows in English. Russian is the first argument because the code of WinRust is built that way.
- The code is formatted by hand: do not use `cargo fmt`.

Contributions are published under the same dual license as the project, [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE).
