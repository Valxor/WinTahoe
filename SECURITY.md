# Security and privacy

## Reporting a vulnerability

Only the [latest release](https://github.com/Valxor/WinTahoe_Update/releases/latest) of WinTahoe gets fixes.

Please do not describe a vulnerability in a public issue. Use ["Report a vulnerability"](https://github.com/Valxor/WinTahoe/security/advisories/new), which stays private, and include:

- the version of WinTahoe and of Windows;
- what the vulnerability allows;
- the steps to reproduce it;
- useful logs or screenshots, without personal data.

If WinRust has the same vulnerability, it will be passed on to [its authors](https://github.com/HuhDept/WinRust/security).

## Updates

Each release is described by a signed `update.json` file (ed25519). WinTahoe checks that signature with the public key `wintahoe-key.pub`, then the hash of the downloaded installer, before it replaces anything. Nothing is installed without the user's consent.

The installer has no publisher signature: Windows SmartScreen may show a warning.

## What WinTahoe sends over the Internet

WinTahoe has no account, no telemetry and no statistics. It connects only in these cases:

| When | Where | Why |
|---|---|---|
| Once a day, or when you check for an update | GitHub (`Valxor/WinTahoe_Update`) | to see whether there is a new version. Can be turned off in Settings → WinTahoe Updates |
| Windows says there is no Internet | a connection to `1.1.1.1` or `8.8.8.8`, without data | to check the network icon |
| You open the mod or app store | GitHub, WinRust's repository, then the address given by the app | the list and the files |
| An installed mod asks for data | the addresses that mod may use | what the mod does |
| The 3D backdrop of the Spotify player is on | Apple | the video clip of the track |
| You entered an upload address for screenshots | that address only | to send the screenshot |

These servers see the IP address, as any website does. A `.txt` mod can run any command: read it before you install it.
