<div align="center">

<img src="assets/icon-128.png" alt="RenameBot" width="96" height="96">

# RenameBot

**Tidy film and TV libraries in seconds.**

`Twin.Peaks.S02E07.1080p.WEB-DL.mkv`<br>
↓<br>
`TV Shows/Twin Peaks (1990)/Season 02/Twin Peaks - S02E07 - Lonely Souls.mkv`

In the folders Plex, Jellyfin and Kodi expect. Preview first, undo any time, subtitles included.

[![Release](https://img.shields.io/github/v/release/echidistanti/renamebot?color=1e6f86)](https://github.com/echidistanti/renamebot/releases/latest)
[![CI](https://github.com/echidistanti/renamebot/actions/workflows/ci.yml/badge.svg)](https://github.com/echidistanti/renamebot/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Platform: Windows, Linux and macOS](https://img.shields.io/badge/platform-Windows%20%C2%B7%20Linux%20%C2%B7%20macOS-2b2d31.svg)](#install)
[![Rust](https://img.shields.io/badge/written%20in-Rust-b7410e.svg)](https://www.rust-lang.org)

**[Download](https://github.com/echidistanti/renamebot/releases/latest)** · [Features](#features) · [Install](#install) · [Using it](#using-it) · [Name formats](#name-formats) · [Troubleshooting](#troubleshooting)

<img src="docs/online.png" alt="RenameBot with three series: the current file names on the left, the new names with the official episode titles from TVmaze on the right, all ready to be renamed" width="820">

</div>

## Why RenameBot

Media servers want films and episodes named and filed in a precise way; downloads rarely are. RenameBot closes that gap in one small native window: drop a season or a folder of films, read the preview, press *Rename*. It reads title, year, season and episode from the file name, fills in official titles from TMDB or TVmaze, and shows every change before it makes it. Nothing is ever overwritten, and the last operation can always be taken back.

It is free and open source (MIT), written in Rust, with no account, no telemetry and no update check. The workflow is inspired by [FileBot Pro](https://github.com/davamudev/FileBot-Pro), the look is shared with my other apps [Camallo](https://github.com/echidistanti/camallo) and [Stiva](https://github.com/echidistanti/stiva). Until version 0.1.0 it was called Bobina. It is a young project: [Project status](#project-status) says plainly what has been tried.

## Features

<table>
<tr>
<td width="33%" valign="top">

**Reads the file name**<br>
`Blade.Runner.1982.Final.Cut.mkv` or `The.Wire.S03E05.720p.HDTV.mkv` become title, year, season and episode. Odd names get a [mask](#masks).

</td>
<td width="33%" valign="top">

**Fetches the real titles**<br>
Official titles, years and episode names from TMDB, or from TVmaze for series with no key at all. On from the first start.

</td>
<td width="33%" valign="top">

**Shows before it touches**<br>
Current name on the left, new name on the right. Rows that need a look say why, and how to fix it.

</td>
</tr>
<tr>
<td valign="top">

**Names your server likes**<br>
Plex, Jellyfin and Kodi presets with folders, or your own format with placeholders and filters.

</td>
<td valign="top">

**Undo, even after a restart**<br>
One click puts every file back and removes the folders it created. Subtitles and `.nfo` files travel with the video.

</td>
<td valign="top">

**Subtitles in the same window**<br>
From OpenSubtitles.com, matched by file hash and by name. You pick from the candidates before downloading.

</td>
</tr>
</table>

### In detail

- **Recognition.** Title, year, season and episode come from names like `Twin.Peaks.S02E07.1080p.WEB-DL.mkv`. For unusual names, a [mask](#masks) such as `{n} - S{s}E{e} - *` says where each piece is.
- **Online data.** [TMDB](https://www.themoviedb.org) for films and series, or [TVmaze](https://www.tvmaze.com) for series. Files with the same title are looked up once. If the best match is wrong, pick another from the list; if the title read from the file finds the wrong series, the pencil next to it searches with a title you type.
- **Formats.** Placeholders and filters, `{n} - {s00e00}{t|prefix: - }`, with folders. Plex, Jellyfin and Kodi presets built in, your own saved with a name.
- **Preview.** Two columns: the name each file has now, an arrow, and the name it will get, with the destination folder below it. Rows that need a look carry their status (already exists, duplicate name, missing data, not recognised) and the fix; ready rows stay clean. Click the *to review* counter to see only those.
- **Fix by hand.** The pencil on a row opens the data of that one file (title, year, season, episode, episode title) and shows the name it will get.
- **Move or copy.** Folders are created as needed. Subtitles and `.nfo` files with the same name travel with the video, language tag included (`Film.it.srt`). Nothing is ever overwritten. On Windows and macOS a name can change only in its capitals.
- **Undo.** The button says what it takes back, *Undo: 7 files renamed · 5 min ago*, puts the files back and removes the folders it created, even after a restart. `Ctrl+Z` does the same.
- **Subtitles.** From [OpenSubtitles.com](https://www.opensubtitles.com), by file hash and by name, in the language you pick. You see the candidates (release, downloads, hash match) before downloading, and they are saved next to the video as `Name.<language>.srt`.
- **Interface** in Italian and English. It remembers its language, formats, mask, destination and recent folders, online data, *Move* or *Copy*, and the last subtitle language. Every button has a name for screen readers and keyboard focus is visible. Files and folders can be passed on the command line.

<table>
<tr>
<td width="50%" valign="top"><img src="docs/preview.png" alt="The preview filtered to the five files to review: one already exists, four duplicate names, each with its fix"><br><sub><b>Review at a glance.</b> The filter keeps only the files that need a look, each with its reason and fix.</sub></td>
<td width="50%" valign="top"><img src="docs/query.png" alt="Twin Peaks searched again with a title typed by hand, next to the other series"><br><sub><b>Wrong series?</b> Search it again with a title you type; the choice sticks when you add more files.</sub></td>
</tr>
<tr>
<td valign="top"><img src="docs/edit.png" alt="The pencil dialog: title and year typed by hand, and the name the file will get"><br><sub><b>Fix one file by hand.</b> Type what is missing and see the name it will get before applying.</sub></td>
<td valign="top"><img src="docs/options.png" alt="The Options panel: languages, series database, TMDB and OpenSubtitles keys"><br><sub><b>Options.</b> Interface and title language, series database, TMDB and OpenSubtitles keys.</sub></td>
</tr>
</table>

<sub>Screenshots are taken by the `screenshots.yml` workflow on Linux, under a virtual display, with made-up file names. The window looks the same on Windows; on macOS it keeps the system's frame and buttons.</sub>

## Install

Download from the **[latest release](https://github.com/echidistanti/renamebot/releases/latest)**:

| System | File | How |
| --- | --- | --- |
| **Windows** | `RenameBot-<version>-setup.exe` | Installer: for all users or just for you, Start menu entry, optional desktop shortcut. Uninstalling keeps your settings and undo history. |
| | `RenameBot-<version>-windows-x64.zip` | Portable: a single `renamebot.exe`. |
| **Linux** | `RenameBot-<version>-x86_64.AppImage` | One file: `chmod +x` it and run it; nothing is installed. It carries its update information (`gh-releases-zsync`), so Gear Lever, AppImageUpdate and similar tools tell you when a newer release is out and download only what changed, reading the `.zsync` file beside it on the release. |
| **macOS** | `RenameBot-<version>-macos-arm64.zip` | `RenameBot.app` for Apple Silicon (M1 and later). Unzip it and move `RenameBot.app` to *Applications*. It has no Apple developer signature, so the first start is refused: open *System Settings → Privacy & Security*, scroll to the line about RenameBot and press *Open Anyway*, once for each version. There is no update notice on macOS. |

**macOS without the *Open Anyway* step.** A file downloaded with `curl` in Terminal is not marked as coming from the internet, so macOS opens the app without asking. Put the version you want in `v` (it is in the release title) and run:

```sh
v=0.4.1
curl -LO "https://github.com/echidistanti/renamebot/releases/download/v$v/RenameBot-$v-macos-arm64.zip"
ditto -x -k "RenameBot-$v-macos-arm64.zip" /Applications
```

The same three lines with a newer version update it.

**Requirements:** a 64-bit system and a screen that fits a window of 960 × 620.

- *Windows 11.* The window is drawn with Direct3D 11. Windows 10 may work; I have not checked.
- *macOS 12 or newer, Apple Silicon.* The window is drawn with Metal. Intel Macs are not supported.
- *Linux, x86-64.* glibc 2.35 or newer (Ubuntu 22.04, Debian 12, Fedora 36 or later), X11 or Wayland, Vulkan or OpenGL (Mesa is fine), the `fontconfig`, `libxkbcommon` and `libxkbcommon-x11` libraries, and `xdg-desktop-portal` for the file dialogs, which every mainstream desktop has. AppImages need FUSE 2 (`libfuse2`; on Ubuntu 24.04 `libfuse2t64`), or start it with `--appimage-extract-and-run`.

**Keys, only for what you use them for.** Renaming from the file name needs nothing. For films from the internet you need a free [TMDB API key](https://www.themoviedb.org/settings/api); series work without it, through TVmaze. Subtitles need an [OpenSubtitles API key](https://www.opensubtitles.com/consumers) to search and an OpenSubtitles account to download. Keys go in *Options*.

RenameBot is not code signed. See [Troubleshooting](#troubleshooting) if Windows or macOS complains.

## Using it

The left column follows the work: what the files are, how to name them, where to put them.

1. **Add files:** *Add files* (`Ctrl+O`), *Add folder* (videos in subfolders are found too), paths copied in your file manager and pasted with `Ctrl+V`, drag and drop, or `renamebot file-or-folder…` from the command line. On macOS every `Ctrl` is `⌘`; there the Finder copies a file's name rather than its path, so drag the files in, or copy them with `⌥⌘C` (*Copy as Pathname*) before `⌘V`.
2. **Recognition.** Names are recognised automatically and, with *Fill in from online data*, completed with official titles and episode names. Each series or film has a list with the other matches; its pencil searches again with a title you type (`Enter` to search, `Esc` to give up). *Unusual names? Use a mask* opens the [mask](#masks), for names automatic recognition gets wrong. For a single stubborn file, use the pencil on its row.
3. **Name format:** a preset. *Customise the formats* opens the two formats to write your own; keep it with *Save as…*.
4. **Read the preview.** The counters at the top say how many files are ready and how many need a look; click *N to review* to list only those (the counter fills in while the filter is on), and each of them says how to fix it. Files still waiting for online data are counted apart and are not renamed until it arrives.
5. **Destination:** *Next to the files*, a recent folder or *Choose folder…*; *Move* or *Copy*; *With subtitles and .nfo*. The bar at the bottom repeats where the files are going, next to *Rename N files* (`Ctrl+Enter`).
6. **Next:** the *Done* bar after a rename offers *Search subtitles*, which opens the tab with the new names, and *Clear list* for the next batch; if some files carry data fixed by hand, *Clear list* asks first.

| Key | Does |
| --- | --- |
| `Ctrl+O` | add files |
| `Ctrl+V` | add the files and folders on the clipboard (outside text fields) |
| `Ctrl+Enter` | rename the ready files; in the *Subtitles* tab, download the ticked subtitles |
| `Ctrl+Z` | undo the last operation (outside text fields, where it undoes the typing) |
| `Ctrl+,` | open or close *Options* |
| `Esc` | close *Options*, the pencil dialog or the title search |
| `Enter` | in the pencil dialog, apply |
| `Tab` | move between controls; a button with the focus has a teal ring |

*Options* saves every change as you make it and closes with ✕, `Esc`, `Ctrl+,` or a click outside. Changing the TMDB key, the series database or the title language searches again by itself.

| Status | Meaning | What to do |
| --- | --- | --- |
| Ready | it will be renamed as shown | nothing |
| Unchanged | the name is already right | nothing |
| Fetching data | the title and episodes are still being looked up online; the name shown may change, and the file is not counted as ready yet | wait a moment |
| No online data | the online search gave nothing for this file, so the name would come from the file name alone | *Search again*, search with another title (the pencil in *Recognition*), fix the data with the row's pencil, or turn off online data; with films and no TMDB key, add the key in *Options* |
| Already exists | a file with that name is in the destination | change the format or the destination |
| Duplicate name | another file in the list would get the same name, e.g. two copies of a film | remove one, or make the format more specific |
| Missing `{t}` | the format needs data this file lacks | add it with the pencil, turn on online data, or make the field optional |
| Not recognised | the mask does not match this name | fix the mask, or enter the data with the pencil |

## Name formats

A format is the path of the new name, without the extension; `/` makes folders. Series and films have a format each.

| Placeholder | Becomes |
| --- | --- |
| `{n}` | title of the film or series |
| `{y}` | year |
| `{s}` `{e}` | season and episode: `2`, `7` |
| `{s00}` `{e00}` | the same with two digits: `02`, `07` |
| `{s00e00}` | `S02E07` |
| `{sxe}` | `2x07` |
| `{t}` | episode title |

Filters follow a `|`: `upper`, `lower` and `title` change capitals; `default:text` is used when the value is missing; `prefix:text` and `suffix:text` add text only when the value exists, and make the field optional. `{y|prefix: (|suffix:)}` gives `Twin Peaks (1990)`, or just `Twin Peaks` without a year. Characters that file systems refuse (`: * ? " < > |` and slashes inside a value) are removed or replaced.

| Preset | Series | Films |
| --- | --- | --- |
| Plex | `TV Shows/{n}{y\|prefix: (\|suffix:)}/Season {s00}/{n} - {s00e00}{t\|prefix: - }` | `Movies/{n}{y\|prefix: (\|suffix:)}/{n}{y\|prefix: (\|suffix:)}` |
| Jellyfin | `Shows/{n}{y\|prefix: (\|suffix:)}/Season {s}/{n} S{s00}E{e00}{t\|prefix: - }` | as Plex |
| Kodi | `TV Shows/{n}/Season {s}/{n} - {s00e00}{t\|prefix: - }` | as Plex |

With Plex, `Twin.Peaks.S02E07.1080p.WEB-DL.mkv` becomes `TV Shows/Twin Peaks (1990)/Season 02/Twin Peaks - S02E07 - Lonely Souls.mkv` once the online data is in.

## Masks

A mask describes the current name, without the extension, when automatic recognition gets it wrong. `{n}` and `{t}` take any text, `{y}` four digits, `{s}` and `{e}` a number; `*` skips anything; everything else must match as written, ignoring capitals. Dots become spaces in the title unless it already has spaces, so `Mr. Robot` stays as it is.

| Mask | Name | Result |
| --- | --- | --- |
| `{n} - S{s}E{e} - {t}` | `Twin Peaks - S02E07 - Lonely Souls` | title, season 2, episode 7, episode title |
| `{n}.{y}.*` | `Blade.Runner.1982.1080p.BluRay.x264` | `Blade Runner`, 1982 |
| `{n} {s}x{e}*` | `The Wire 3x05 720p` | `The Wire`, season 3, episode 5 |

## Online data

- **Films** come from TMDB. **Series** come from the database chosen in *Options*: TMDB, or TVmaze. Without a TMDB key, series go to TVmaze on their own.
- Files with the same title form one group and are searched once. The best match prefers the year in the file name; the list holds the others. If none is right, the pencil next to the list searches that group again with a title you type, and the title stays when you add more files.
- Episode titles come per season. A season the database does not know (often season 0, the specials) is skipped, and the others still get their titles.
- TMDB titles follow the *Title language* option (Italian or English) and fall back to the original; TVmaze titles are in English.
- Answers are kept on disk for seven days, so going back to the same series costs no new requests.

## Subtitles

1. In the *Subtitles* tab, pick a language (Italian, English, French, German, Spanish, Brazilian and European Portuguese, Russian, Japanese, Simplified Chinese). The last one you picked is offered again next time.
2. *Search subtitles* looks for every file by its hash (the most precise match) and by title, season and episode or year. Results with a matching hash come first.
3. Each file shows its candidates: release name, language, downloads, `✓ hash` for an exact match, `HI` for the hearing impaired. Untick what you do not want.
4. *Download N subtitles* saves them next to the videos as `Name.<language>.<extension>`, as they come, without converting the text. An existing file is never overwritten.

Free OpenSubtitles accounts have a daily download limit; RenameBot says so when it is reached. Data fixed with the pencil is used for the search too.

## Undo and safety

- Nothing is overwritten: not by a rename, not by a subtitle, not by an undo. A conflict stops that one file and is reported.
- Moving between drives copies and then deletes the original; if the delete fails, the copy is removed again, so you never end up with two files.
- *Undo* takes back the whole last operation, linked files included, and removes the folders it had created once they are empty. If a file has meanwhile come back to its old place, undo leaves both alone and says so.
- The history keeps the last 50 operations and is saved while the work is running, so it survives a crash or a restart. Two RenameBot windows open at once share it.
- Long moves run in the background with a progress bar; the window stays usable.

## Data and privacy

| | Windows | Linux | macOS |
| --- | --- | --- | --- |
| Settings (`config.json`) and undo history (`history.json`) | `%APPDATA%\RenameBot` | `~/.local/share/RenameBot` | `~/Library/Application Support/RenameBot` |
| Online answers (seven days) | `%LOCALAPPDATA%\RenameBot\http` | `~/.cache/RenameBot/http` | `~/Library/Caches/RenameBot/http` |

API keys and the OpenSubtitles password are stored as plain text in `config.json`; on Linux and macOS the file is readable only by you. Settings from Bobina are moved over on the first start.

No accounts of its own, no telemetry, no update check. RenameBot connects to `api.themoviedb.org`, `api.tvmaze.com` and `api.opensubtitles.com` (and the download link OpenSubtitles hands back) only when you turn on online data or search and download subtitles.

## Project status

**In daily use.** I use RenameBot on my own collection. With TMDB data it matched and renamed a real folder correctly, and series get their episode titles from TVmaze, including without a TMDB key.

**Not tried yet against the real service: downloading subtitles from OpenSubtitles.** Search, login and download are covered by tests against recorded answers, but I have not looked at a subtitle it fetched. A report is the most useful thing you can send me.

**The window was rewritten in 0.4.0**, from egui to GPUI, to look and work as before and to take dropped files on Wayland too. It has been driven by scripts on GitHub's machines: every screen compared with the old one on Linux, a film and a folder dragged onto it in a Wayland session (sway), its main screens looked at on Windows and its first one on macOS. Those scripts do not try a drop on Windows, macOS or X11.

**macOS is the newest platform** and the least used so far. CI builds the app on Apple Silicon, runs Clippy and the tests there and starts the app.

**Accessibility** is checked by tests on what the window hands to screen readers (a name and a role for every control, in both languages, and which tab and choice is selected) and on where `Tab` goes; I have not yet tried it with Narrator, VoiceOver or Orca.

**Tests.** More than eighty automated tests run on Linux, Windows and macOS on every push: name recognition, masks, formats, the preview and its conflicts, the layout of its columns, the window driven without a screen (keys, menus, pasting, the pencil dialog), moving and undoing on real files in temporary folders (two seasons at once, linked subtitles, a failed move, a name that changes only in its capitals on Windows), the history shared by two windows, and the TMDB, TVmaze and OpenSubtitles clients against recorded answers.

### Known limits

- Not code signed. macOS: Apple Silicon only, no update notice.
- Sources are TMDB, TVmaze and OpenSubtitles only: no TheTVDB, no AniDB.
- Anime with absolute episode numbers are not understood; season and episode are. A file holding two episodes (`S01E01E02`) is named after the first.
- TVmaze titles are in English only.
- The command line opens files in the window; there is no renaming without the window.
- On Windows and Linux the window is drawn by RenameBot, title bar included, not by the system (on macOS the system's frame and buttons stay). Double-click the title bar to maximise, right-click it for the window menu. An X11 desktop without a compositor puts its own frame around the window.

## Troubleshooting

<details>
<summary><b>SmartScreen or Defender warns</b></summary>

RenameBot is new and unsigned. SmartScreen: *More info → Run anyway*. The source is here and `cargo build --release` produces the same program.
</details>

<details>
<summary><b>macOS says RenameBot cannot be opened, or that Apple could not verify it</b></summary>

RenameBot has no Apple developer signature. Open *System Settings → Privacy & Security*, find the line about RenameBot near the bottom and press *Open Anyway*, then confirm. If macOS says the app is damaged instead, the zip was unpacked by something that dropped its signature: unpack it with the Finder, or run `xattr -dr com.apple.quarantine /Applications/RenameBot.app`. Downloading with `curl`, as in [Install](#install), avoids the question altogether.
</details>

<details>
<summary><b>The AppImage does not start (Linux)</b></summary>

Most often FUSE 2 is missing: install `libfuse2` (`libfuse2t64` on Ubuntu 24.04), or run it with `--appimage-extract-and-run`. If the terminal says that `libxkbcommon-x11.so.0` or `libfontconfig.so.1` cannot be opened, install that library. If a file dialog never opens, your desktop lacks `xdg-desktop-portal`; install the one for it.
</details>

<details>
<summary><b>The window stays black (Linux)</b></summary>

Seen on a machine without a graphics card, with the software Vulkan driver of Ubuntu 22.04 (Mesa 23.2). Start RenameBot with OpenGL instead: `VK_DRIVER_FILES=/none RenameBot-….AppImage`.

</details>

<details>
<summary><b>"TMDB key missing" next to a film</b></summary>

Films need a TMDB key; add it in *Options*. Series do not.
</details>

<details>
<summary><b>"Not recognised" or "Duplicate name"</b></summary>

*Not recognised*: the mask does not match that name. Empty the mask to go back to automatic recognition, or use the pencil.<br>
*Duplicate name*: usually two copies of the same film or episode. Remove one with its ✕.
</details>

<details>
<summary><b>A file is not moved and the error says it is in use (Windows)</b></summary>

Close the player that has it open and rename again; nothing has been copied or lost.
</details>

<details>
<summary><b>Online data looks out of date</b></summary>

Answers are kept for seven days; delete the `http` folder from the table in [Data and privacy](#data-and-privacy) to fetch them again.
</details>

<details>
<summary><b>"Daily download limit reached"</b></summary>

OpenSubtitles counts downloads per account per day; wait for the reset or use another account.
</details>

## Building from source

Rust 1.95 or newer.

```sh
cargo run -- ~/Downloads          # debug build, optionally with files or folders to open
cargo test                        # the tests; no network needed
cargo clippy --all-targets -- -D warnings
cargo build --release             # target/release/renamebot(.exe)
packaging/linux/build-appimage.sh 0.4.1  # on Linux, after cargo build --release: dist/RenameBot-0.4.1-x86_64.AppImage
packaging/macos/build-app.sh 0.4.1       # on macOS, the same: dist/RenameBot-0.4.1-macos-arm64.zip
```

On Ubuntu, CI installs `libxkbcommon-dev`, `libxkbcommon-x11-dev` and `libfontconfig-dev` before building, and `zsync` to pack the AppImage. On a Mac the Xcode command line tools are enough. On Windows, the icon goes into the exe through `rc.exe` from the Windows SDK; without it the program builds anyway, without an icon.

**GitHub does the heavy lifting.**

- `ci.yml` runs Clippy and the tests on Linux, Windows and macOS on every pull request and every push to `main`. It also builds the AppImage, the Windows exe and the Mac app as a release does, starts the AppImage and the Mac app, and keeps all three for a week as artifacts.
- `release.yml` (*Actions → Release → Run workflow*, with the version) builds the Windows exe, the [Inno Setup](https://jrsoftware.org/isinfo.php) installer and the zip on Windows, the AppImage with its `.zsync` file on Ubuntu 22.04, and the Mac app on Apple Silicon, and attaches everything to a draft release. Publishing the draft creates the tag.
- `screenshots.yml` (*Actions → Screenshots → Run workflow*) starts RenameBot on a virtual display with made-up files, drives it with `xdotool` through `.github/screenshots.sh`, and keeps the images for a week, ready to copy into `docs/`.

## Project layout

| Path | Contents |
| --- | --- |
| `src/main.rs`, `app.rs`, `app/` | the window: its state and the work behind it; its screens, one file per region, the shortcuts and the tests that drive it |
| `src/ui.rs`, `icons.rs`, `skin.rs`, `brand.rs` | the controls; the icons in the buttons; colours and title bar shared with my other apps; the accent colour and the mark (GPUI) |
| `src/template.rs`, `mask.rs`, `guess.rs` | name formats, masks, recognising names |
| `src/plan.rs`, `ops.rs` | the preview and its conflicts; moving, copying, linked files, undo history |
| `src/metadata.rs`, `subs.rs`, `http.rs` | TMDB and TVmaze; OpenSubtitles; HTTP with the disk cache |
| `src/config.rs`, `i18n.rs`, `error.rs`, `fsx.rs` | settings and presets; every text in Italian and English; errors; safe file writes |
| `assets/`, `docs/` | the icon (SVG source, PNG, ICO) and the fonts; screenshots |
| `packaging/`, `build.rs` | Inno Setup script; the AppImage script and desktop entry; the Mac app script and `Info.plist`; the exe icon |
| `.github/` | CI, release and screenshot workflows; the script that drives the screenshots |

## Contributing

Bug reports are welcome. Please include the RenameBot version, your system (Windows or macOS version, or Linux distribution and desktop, X11 or Wayland), what you did and expected, and a few of the file names involved, with anything private removed. For a pull request, keep it small and make sure `cargo fmt`, Clippy and the tests pass, and add any user-visible text to `src/i18n.rs` in both languages.

## Credits

This product uses the TMDB API but is not endorsed or certified by TMDB. Film and series data from [The Movie Database](https://www.themoviedb.org).

Series data from [TVmaze](https://www.tvmaze.com), licensed [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Subtitles from [OpenSubtitles.com](https://www.opensubtitles.com).

The window is built with [GPUI](https://github.com/zed-industries/gpui), from the makers of Zed, and [GPUI Kit](https://github.com/longbridge/gpui-kit) by Longbridge, both under the Apache License 2.0; the icons in the buttons are from [Lucide](https://lucide.dev) (ISC). It carries two fonts, each with its licence in `assets/fonts/`: [Ubuntu](https://design.ubuntu.com/font) Light, used on Linux (Ubuntu Font Licence 1.0), and [Hack](https://sourcefoundry.org/hack/) (MIT and Bitstream Vera licences).

Built also with [rfd](https://github.com/PolyMeilex/rfd), [ureq](https://github.com/algesten/ureq), [serde](https://serde.rs), [regex](https://github.com/rust-lang/regex), [dirs](https://github.com/dirs-dev/dirs-rs), [winresource](https://github.com/BenjaminRi/winresource), [Inno Setup](https://jrsoftware.org/isinfo.php) and [appimagetool](https://github.com/AppImage/appimagetool). The behaviour is inspired by FileBot and [FileBot Pro](https://github.com/davamudev/FileBot-Pro); no code from them is used.

## Licence

MIT. See [LICENSE](LICENSE). The fonts in `assets/fonts/` keep their own licences.
