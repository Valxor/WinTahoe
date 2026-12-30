# Spotify player of the bar

The current track in the menu bar of WinTahoe, to the left of the language. It appears when the music starts and leaves after 30 seconds of silence. It is installed with the bar.

Made by [jefimdev](https://github.com/jefimdev/view-bar-spotify) for WinRust, adapted here to WinTahoe.

| Action | Result |
|---|---|
| Point at it | opens the card with the cover and the controls |
| Mouse wheel | volume of the player only |
| Click on the progress line | moves within the track |
| Click on the cover or the title | opens the player |
| Right click | settings |
| `Ctrl+Alt+S` | shows or hides the player |
| `Ctrl+Alt+Up` / `Ctrl+Alt+Down` | volume |

Spotify comes first; a browser or another player is shown when Spotify is not playing.

The shortcuts are set in `%LOCALAPPDATA%\WinRust\spotify-widget\settings.ini` (`hotkey_toggle`, `hotkey_volume_up`, `hotkey_volume_down`). Errors go to `errors.log` in the same folder, without the names of tracks.

## Privacy

The title comes from the media controls of Windows: no Spotify account is asked for. The player goes online only when the 3D backdrop is on (right click, off by default): it then sends the title, the artist and the region to Apple's search to find a video clip.

This project is not affiliated with Spotify.
