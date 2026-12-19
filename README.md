<div align="center">

<img src="assets/icon-128.png" alt="RenameBot" width="96" height="96">

# RenameBot

**Rename films and TV episodes the way your media server likes them, with a preview, an undo and subtitles. For Windows, Linux and macOS.**

[![Release](https://img.shields.io/github/v/release/echidistanti/renamebot?color=7c4dff)](https://github.com/echidistanti/renamebot/releases/latest)
[![CI](https://github.com/echidistanti/renamebot/actions/workflows/ci.yml/badge.svg)](https://github.com/echidistanti/renamebot/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Platform: Windows, Linux and macOS](https://img.shields.io/badge/platform-Windows%20%C2%B7%20Linux%20%C2%B7%20macOS-2b2d31.svg)](#install)
[![Rust](https://img.shields.io/badge/written%20in-Rust-b7410e.svg)](https://www.rust-lang.org)

<img src="docs/online.png" alt="RenameBot with three series: the official episode titles from TVmaze in the preview, ready to be renamed" width="760">

</div>

I wanted a FileBot-style renamer as a small native program: drop a season or a folder of films, check the preview, press *Rename*. RenameBot does that, and fetches subtitles too. It is a rewrite from scratch in Rust, inspired by how [FileBot Pro](https://github.com/davamudev/FileBot-Pro) behaves, with the look of my other apps [Camallo](https://github.com/echidistanti/camallo) and [Stiva](https://github.com/echidistanti/stiva). Until version 0.1.0 it was called Bobina. It is a young project, and [What I have tested](#what-i-have-tested) says plainly what has been tried.

## Features

- **Names from the file.** Title, year, season and episode are recognised from names like `Twin.Peaks.S02E07.1080p.WEB-DL.mkv` or `Blade.Runner.1982.Final.Cut.mkv`. For unusual names, a [mask](#masks) such as `{n} - S{s}E{e} - *` says where each piece is.
- **Names from the internet.** Official titles, years and episode names from [TMDB](https://www.themoviedb.org) for films and series, or from [TVmaze](https://www.tvmaze.com) for series, which needs no key at all. It is on from the first start. Files with the same title are looked up once; if the best match is wrong, pick another from the list, and if the title read from the file finds the wrong series, the pencil next to it searches with a title you type.
- **Formats.** Placeholders and filters, `{n} - {s00e00}{t|prefix: - }`, with folders. Plex, Jellyfin and Kodi presets built in, your own saved with a name.
- **Preview.** Every file with its new name on the first line and, below, the folder it goes to and the name it had. Rows that need a look carry their status (already exists, duplicate name, missing data, not recognised) and the fix; ready rows stay clean. Click the *to review* counter to see only those.
- **Fix by hand.** The pencil on a row opens the data of that one file (title, year, season, episode, episode title) and shows the name it will get.
- **Move or copy.** Folders are created as needed. Subtitles and `.nfo` files with the same name travel with the video, language tag included (`Film.it.srt`). Nothing is ever overwritten. On Windows and macOS a name can change only in its capitals.
- **Undo.** The button says what it takes back, *Undo: 7 files renamed · 5 min ago*, puts the files back and removes the folders it created, even after a restart. `Ctrl+Z` does the same.
- **Subtitles.** From [OpenSubtitles.com](https://www.opensubtitles.com), by file hash and by name, in the language you pick. You see the candidates (release, downloads, hash match) before downloading, and they are saved next to the video as `Name.<language>.srt`.
- **Interface** in Italian and English. It remembers its language, formats, mask, destination and recent folders, online data, *Move* or *Copy*, and the last subtitle language. Every button has a name for screen readers and keyboard focus is visible. Files and folders can be passed on the command line.

<table>
<tr>
<td><img src="docs/preview.png" alt="The preview filtered to the five files to review: one already exists, four duplicate names, each with its fix" width="420"></td>
<td><img src="docs/query.png" alt="Twin Peaks searched again with a title typed by hand, next to the other series" width="420"></td>
</tr>
<tr>
<td><img src="docs/edit.png" alt="The pencil dialog: title and year typed by hand, and the name the file will get" width="420"></td>
<td><img src="docs/options.png" alt="The Options panel: languages, series database, TMDB and OpenSubtitles keys" width="420"></td>
</tr>
</table>

<sub>Screenshots are rendered on Linux under a virtual display, with made-up file names. The Windows window is the same.</sub>

## Install

Download from the [latest release](https://github.com/echidistanti/renamebot/releases/latest):

- **`RenameBot-<version>-setup.exe`**: installer for Windows. It asks whether to install for all users or just for you, adds a Start menu entry and, if you like, a desktop shortcut. Uninstalling leaves your settings and undo history in place.
- **`RenameBot-<version>-windows-x64.zip`**: portable, a single `renamebot.exe`.
- **`RenameBot-<version>-x86_64.AppImage`**: one file for Linux. `chmod +x` it and run it; nothing is installed. It carries its update information (GitHub releases, `gh-releases-zsync`), so Gear Lever, AppImageUpdate and similar tools tell you when a newer release is out and download only what changed; the `.zsync` file beside it on the release is what they read.
- **`RenameBot-<version>-macos-arm64.zip`**: `RenameBot.app` for Macs with Apple Silicon (M1 and later). Unzip it and move `RenameBot.app` to *Applications*. It has no Apple developer signature, so the first start is refused: open *System Settings → Privacy & Security*, scroll to the line about RenameBot and press *Open Anyway*. That is needed once for each version. There is no update notice on macOS; download the next release by hand.

**macOS without the *Open Anyway* step.** A file downloaded with `curl` in Terminal is not marked as coming from the internet, so macOS opens the app without asking. Put the version you want in `v` (it is in the release title) and run:

```sh
v=0.2.1
curl -LO "https://github.com/echidistanti/renamebot/releases/download/v$v/RenameBot-$v-macos-arm64.zip"
ditto -x -k "RenameBot-$v-macos-arm64.zip" /Applications
```

The same three lines with a newer version update it.

**Requirements:** a 64-bit system and a screen that fits a window of 960 × 620.

- *Windows 11.* Windows 10 may work; I have not checked.
- *macOS 11 or newer, Apple Silicon.* Intel Macs are not supported.
- *Linux, x86-64.* glibc 2.35 or newer (Ubuntu 22.04, Debian 12, Fedora 36 or later), X11 or Wayland, OpenGL (Mesa is fine), and `xdg-desktop-portal` for the file dialogs, which every mainstream desktop has. AppImages need FUSE 2 (`libfuse2`; on Ubuntu 24.04 `libfuse2t64`), or start it with `--appimage-extract-and-run`.

**Keys, only for what you use them for.** Renaming from the file name needs nothing. For films from the internet you need a free [TMDB API key](https://www.themoviedb.org/settings/api); series work without it, through TVmaze. Subtitles need an [OpenSubtitles API key](https://www.opensubtitles.com/consumers) to search and an OpenSubtitles account to download. Keys go in *Options*.

RenameBot is not code signed. See [Troubleshooting](#troubleshooting) if Windows or macOS complains.

## Using it

The left column follows the work: what the files are, how to name them, where to put them.

1. **Add files:** *Add files* (`Ctrl+O`), *Add folder* (videos in subfolders are found too), paths copied in your file manager and pasted with `Ctrl+V`, drag and drop (not in a native Wayland window), or `renamebot file-or-folder…` from the command line. On macOS every `Ctrl` is `⌘`; there the Finder copies a file's name rather than its path, so drag the files in, or copy them with `⌥⌘C` (*Copy as Pathname*) before `⌘V`.
2. **Recognition.** Names are recognised automatically and, with *Fill in from online data*, completed with official titles and episode names. Each series or film has a list with the other matches; its pencil searches again with a title you type (`Enter` to search, `Esc` to give up). *Unusual names? Use a mask* opens the [mask](#masks), for names automatic recognition gets wrong. For a single stubborn file, use the pencil on its row.
3. **Name format:** a preset. *Customise the formats* opens the two formats to write your own; keep it with *Save as…*.
4. **Read the preview.** The counters at the top say how many files are ready and how many need a look; click *N to review* to list only those, and each of them says how to fix it.
5. **Destination:** *Next to the files*, a recent folder or *Choose folder…*; *Move* or *Copy*; *With subtitles and .nfo*. The bar at the bottom repeats where the files are going, next to *Rename N files* (`Ctrl+Enter`).
6. **Next:** the *Done* bar after a rename offers *Search subtitles*, which opens the tab with the new names, and *Clear list* for the next batch.

| Key | Does |
| --- | --- |
| `Ctrl+O` | add files |
| `Ctrl+V` | add the files and folders on the clipboard (outside text fields) |
| `Ctrl+Enter` | rename the ready files; in the *Subtitles* tab, download the ticked subtitles |
| `Ctrl+Z` | undo the last operation (outside text fields, where it undoes the typing) |
| `Ctrl+,` | open or close *Options* |
| `Esc` | close *Options*, the pencil dialog or the title search |
| `Enter` | in the pencil dialog, apply |
| `Tab` | move between controls; a button with the focus has a violet ring |

*Options* saves every change as you make it and closes with ✕, `Esc`, `Ctrl+,` or a click outside. Changing the TMDB key, the series database or the title language searches again by itself.

| Status | Meaning | What to do |
| --- | --- | --- |
| Ready | it will be renamed as shown | nothing |
| Unchanged | the name is already right | nothing |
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

The presets:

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

## What I have tested

I use RenameBot on my own collection. With TMDB data it matched and renamed a real folder correctly, and series get their episode titles from TVmaze, including without a TMDB key.

**Not tried yet against the real service: downloading subtitles from OpenSubtitles.** Search, login and download are covered by tests against recorded answers, but I have not looked at a subtitle it fetched. A report is the most useful thing you can send me.

**macOS is the newest.** CI builds the app on Apple Silicon, runs Clippy and the tests there and starts the app. I have not yet used it on a real Mac.

Accessibility is checked by tests on what the window hands to screen readers (a name and a role for every button drawn by RenameBot, the selected tab, the active filter) and on the focus ring; I have not yet tried it with Narrator or Orca.

About seventy-five automated tests run on Linux and Windows on every push: name recognition, masks, formats, the preview and its conflicts, moving and undoing on real files in temporary folders (two seasons at once, linked subtitles, a failed move, a name that changes only in its capitals on Windows), the history shared by two windows, and the TMDB, TVmaze and OpenSubtitles clients against recorded answers. The window is checked under a virtual display on Linux.

## Troubleshooting

- **SmartScreen or Defender warns.** RenameBot is new and unsigned. SmartScreen: *More info → Run anyway*. The source is here and `cargo build --release` produces the same program.
- **macOS says RenameBot cannot be opened, or that Apple could not verify it.** RenameBot has no Apple developer signature. Open *System Settings → Privacy & Security*, find the line about RenameBot near the bottom and press *Open Anyway*, then confirm. If macOS says the app is damaged instead, the zip was unpacked by something that dropped its signature: unpack it with the Finder, or run `xattr -dr com.apple.quarantine /Applications/RenameBot.app`.
- **Dropping files on the window does nothing (Linux).** On Wayland the window library does not pass dropped files on. Use *Add files* or *Add folder*, which always work, or copy the files in your file manager and press `Ctrl+V` in RenameBot.
- **The AppImage does not start (Linux).** Most often FUSE 2 is missing: install `libfuse2` (`libfuse2t64` on Ubuntu 24.04), or run it with `--appimage-extract-and-run`. If a file dialog never opens, your desktop lacks `xdg-desktop-portal`; install the one for it.
- **"TMDB key missing" next to a film.** Films need a TMDB key; add it in *Options*. Series do not.
- **"Not recognised".** The mask does not match that name: empty the mask to go back to automatic recognition, or use the pencil.
- **"Duplicate name".** Usually two copies of the same film or episode. Remove one with its ✕.
- **A file is not moved and the error says it is in use (Windows).** Close the player that has it open and rename again; nothing has been copied or lost.
- **Online data looks out of date.** Answers are kept for seven days; delete the `http` folder from the table above to fetch them again.
- **"Daily download limit reached".** OpenSubtitles counts downloads per account per day; wait for the reset or use another account.

## Building from source

Rust 1.88 or newer.

```sh
cargo run -- ~/Downloads          # debug build, optionally with files or folders to open
cargo test                        # the tests; no network needed
cargo clippy --all-targets -- -D warnings
cargo build --release             # target/release/renamebot(.exe)
packaging/macos/build-app.sh 0.2.1  # on macOS, after cargo build --release: dist/RenameBot-0.2.1-macos-arm64.zip
```

On Ubuntu, CI installs `libxkbcommon-dev`, `libwayland-dev` and `libgl1-mesa-dev` before building. On Windows, the icon goes into the exe through `rc.exe` from the Windows SDK; without it the program builds anyway, without an icon.

**Releases are built by GitHub.** *Actions → Release → Run workflow*, with the version: `release.yml` builds the Windows exe, the [Inno Setup](https://jrsoftware.org/isinfo.php) installer and the zip on a Windows runner, the AppImage on Ubuntu 22.04 (with its `.zsync` file), the Mac app on an Apple Silicon runner, and attaches everything to a draft release. Publishing the draft creates the tag. `ci.yml` runs Clippy and the tests on Linux, Windows and macOS on every push to `main`, and on macOS also packs and starts the app; that zip is kept for a week as an artifact.

## Project layout

| Path | Contents |
| --- | --- |
| `src/main.rs`, `app.rs`, `ui.rs` | the window, its screens and state; widgets and colours (egui) |
| `src/template.rs`, `mask.rs`, `guess.rs` | name formats, masks, recognising names |
| `src/plan.rs`, `ops.rs` | the preview and its conflicts; moving, copying, linked files, undo history |
| `src/metadata.rs`, `subs.rs`, `http.rs` | TMDB and TVmaze; OpenSubtitles; HTTP with the disk cache |
| `src/config.rs`, `i18n.rs`, `error.rs`, `fsx.rs` | settings and presets; every text in Italian and English; errors; safe file writes |
| `assets/`, `docs/` | the icon (SVG source, PNG, ICO); screenshots |
| `packaging/`, `build.rs`, `.github/workflows/` | Inno Setup script, Linux desktop entry, the Mac app script and `Info.plist`; the exe icon; CI and release |

## Contributing

Bug reports are welcome. Please include the RenameBot version, your system (Windows or macOS version, or Linux distribution and desktop, X11 or Wayland), what you did and expected, and a few of the file names involved, with anything private removed. For a pull request, keep it small and make sure `cargo fmt`, Clippy and the tests pass, and add any user-visible text to `src/i18n.rs` in both languages.

## Known limits

- Not code signed. macOS: Apple Silicon only, no update notice.
- Sources are TMDB, TVmaze and OpenSubtitles only: no TheTVDB, no AniDB.
- Anime with absolute episode numbers are not understood; season and episode are. A file holding two episodes (`S01E01E02`) is named after the first.
- TVmaze titles are in English only.
- The command line opens files in the window; there is no renaming without the window.
- Linux: dropping files on the window does not work under native Wayland.
- On Windows and Linux the window is drawn by RenameBot, title bar included, not by the system (on macOS the system's frame and buttons stay). Double-click and right-click on the title bar work as usual; the snap layouts Windows 11 shows over the maximise button do not (`Win+arrow` keys do).

## Credits

This product uses the TMDB API but is not endorsed or certified by TMDB. Film and series data from [The Movie Database](https://www.themoviedb.org).

Series data from [TVmaze](https://www.tvmaze.com), licensed [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Subtitles from [OpenSubtitles.com](https://www.opensubtitles.com).

Built with [egui](https://github.com/emilk/egui), [rfd](https://github.com/PolyMeilex/rfd), [ureq](https://github.com/algesten/ureq), [serde](https://serde.rs), [regex](https://github.com/rust-lang/regex), [dirs](https://github.com/dirs-dev/dirs-rs), [winresource](https://github.com/BenjaminRi/winresource), [Inno Setup](https://jrsoftware.org/isinfo.php) and [appimagetool](https://github.com/AppImage/appimagetool). The behaviour is inspired by FileBot and [FileBot Pro](https://github.com/davamudev/FileBot-Pro); no code from them is used.

## Licence

MIT. See [LICENSE](LICENSE).
