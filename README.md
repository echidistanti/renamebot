<p align="center"><img src="assets/icon-128.png" width="104" alt="RenameBot logo"></p>

<h1 align="center">RenameBot</h1>

<p align="center"><b>Rename films and TV episodes the way Plex, Jellyfin and Kodi like them.</b><br>
Preview first, undo any time, subtitles included. Written in Rust.</p>

<p align="center">
  <a href="https://github.com/echidistanti/renamebot/releases/latest"><img src="https://img.shields.io/github/v/release/echidistanti/renamebot?label=version&color=1e6f86" alt="Latest release"></a>
  <a href="https://github.com/echidistanti/renamebot/releases"><img src="https://img.shields.io/github/downloads/echidistanti/renamebot/total?label=downloads&color=1e6f86" alt="Total downloads"></a>
  <a href="https://github.com/echidistanti/renamebot/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/echidistanti/renamebot/ci.yml?branch=main&label=CI&color=1e6f86" alt="CI status"></a>
  <img src="https://img.shields.io/badge/Windows%20%7C%20Linux%20%7C%20macOS-1e6f86" alt="Windows, Linux and macOS">
  <img src="https://img.shields.io/badge/Rust-GPUI-1e6f86" alt="Built with Rust and GPUI">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-1e6f86" alt="MIT license"></a>
</p>

<p align="center">
  <img src="docs/online.png" alt="RenameBot with three series: the current file names on the left, the new names with the official episode titles from TVmaze on the right, all ready to be renamed">
</p>

<div align="center">

### Download

| | RenameBot 0.4.1 |
| --- | --- |
| **Windows, installer (recommended)** | [RenameBot-0.4.1-setup.exe](https://github.com/echidistanti/renamebot/releases/download/v0.4.1/RenameBot-0.4.1-setup.exe) |
| **Windows, portable** | [RenameBot-0.4.1-windows-x64.7z](https://github.com/echidistanti/renamebot/releases/download/v0.4.1/RenameBot-0.4.1-windows-x64.7z) |
| **Linux, AppImage** | [RenameBot-0.4.1-x86_64.AppImage](https://github.com/echidistanti/renamebot/releases/download/v0.4.1/RenameBot-0.4.1-x86_64.AppImage) |
| **macOS, Apple Silicon** | [RenameBot-0.4.1-macos-arm64.zip](https://github.com/echidistanti/renamebot/releases/download/v0.4.1/RenameBot-0.4.1-macos-arm64.zip) |

[All releases](https://github.com/echidistanti/renamebot/releases) · [What each file does](#install) · [Requirements](#requirements) · [Name formats](#name-formats)

</div>

> [!IMPORTANT]
> RenameBot is not code signed, so the first start asks for a confirmation. On Windows press *More info → Run anyway*; on macOS [install it with three lines](#macos-from-the-terminal) and nothing is asked. It is published only here, on [GitHub Releases](https://github.com/echidistanti/renamebot/releases).

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>3</h3>ready-made formats<br><sub>Plex, Jellyfin and Kodi</sub></td>
    <td align="center" width="25%"><h3>3</h3>online sources<br><sub>TMDB, TVmaze, OpenSubtitles</sub></td>
    <td align="center" width="25%"><h3>50</h3>operations remembered<br><sub>undo works even after a restart</sub></td>
    <td align="center" width="25%"><h3>0</h3>files overwritten<br><sub>a conflict stops, and says why</sub></td>
  </tr>
</table>

## Read the preview, then rename

`Twin.Peaks.S02E07.1080p.WEB-DL.mkv` becomes `TV Shows/Twin Peaks (1990)/Season 02/Twin Peaks - S02E07 - Lonely Souls.mkv`.

Drop a season or a folder of films on the window. The current names are on the left, the new ones on the right, and the rows that need a look say why and how to fix it. Then press **Rename**; **Undo** puts everything back.

<p align="center">
  <img src="docs/preview.png" width="48%" alt="The preview filtered to the five files to review: one already exists, four duplicate names, each with its fix">
  &nbsp;
  <img src="docs/edit.png" width="48%" alt="The pencil dialog: title and year typed by hand, and the name the file will get">
</p>

<p align="center">
  <img src="docs/query.png" width="48%" alt="Twin Peaks searched again with a title typed by hand, next to the other series">
  &nbsp;
  <img src="docs/options.png" width="48%" alt="The Options panel: appearance and colour, languages, series database, TMDB and OpenSubtitles keys">
</p>

<sub>Screenshots are taken on Linux, with made-up file names. The window looks the same on Windows; on macOS it keeps the system's frame and buttons.</sub>

## Why RenameBot

Media servers want films and episodes named and filed in a precise way; downloads rarely are. RenameBot closes that gap in one small native window.

- **Recognition.** Title, year, season and episode come from names like `Twin.Peaks.S02E07.1080p.WEB-DL.mkv`. For unusual names, a [mask](#masks) such as `{n} - S{s}E{e} - *` says where each piece is.
- **Online data.** [TMDB](https://www.themoviedb.org) for films and series, or [TVmaze](https://www.tvmaze.com) for series. Files with the same title are looked up once. If the best match is wrong, pick another from the list; if the title read from the file finds the wrong series, the pencil next to it searches with a title you type.
- **Formats.** Placeholders and filters, `{n} - {s00e00}{t|prefix: - }`, with folders. Plex, Jellyfin and Kodi presets built in, your own saved with a name.
- **Preview.** Two columns: the name each file has now, an arrow, and the name it will get, with the destination folder below it. Rows that need a look carry their status (already exists, duplicate name, missing data, not recognised) and the fix; ready rows stay clean. Click the *to review* counter to see only those.
- **Fix by hand.** The pencil on a row opens the data of that one file (title, year, season, episode, episode title) and shows the name it will get.
- **Move or copy.** Folders are created as needed. Subtitles and `.nfo` files with the same name travel with the video, language tag included (`Film.it.srt`). Nothing is ever overwritten. On Windows and macOS a name can change only in its capitals.
- **Undo.** The button says what it takes back, *Undo: 7 files renamed · 5 min ago*, puts the files back and removes the folders it created, even after a restart. `Ctrl+Z` does the same.
- **Subtitles.** From [OpenSubtitles.com](https://www.opensubtitles.com), by file hash and by name, in the language you pick. You see the candidates (release, downloads, hash match) before downloading, and they are saved next to the video as `Name.<language>.srt`.
- **Interface** in Italian and English. It remembers its language, formats, mask, destination and recent folders, online data, *Move* or *Copy*, and the last subtitle language. Every button has a name for screen readers and keyboard focus is visible. Files and folders can be passed on the command line.

## Install

| System | File | How |
| --- | --- | --- |
| **Windows** | `RenameBot-<version>-setup.exe` | Installer: for all users or just for you, Start menu entry, optional desktop shortcut. Uninstalling keeps your settings and undo history. |
| | `RenameBot-<version>-windows-x64.7z` | Portable: a single `renamebot.exe`. Windows 11 opens the archive by itself, Windows 10 needs [7-Zip](https://www.7-zip.org). |
| **Linux** | `RenameBot-<version>-x86_64.AppImage` | One file: `chmod +x` it and run it; nothing is installed. It carries its update information (`gh-releases-zsync`), so Gear Lever, AppImageUpdate and similar tools tell you when a newer release is out and download only what changed, reading the `.zsync` file beside it on the release. |
| **macOS** | `RenameBot-<version>-macos-arm64.zip` | `RenameBot.app` for Apple Silicon (M1 and later). Unzip it and move `RenameBot.app` to *Applications*. It has no Apple developer signature, so the first start is refused: open *System Settings → Privacy & Security*, scroll to the line about RenameBot and press *Open Anyway*, once for each version. There is no update notice on macOS. |

### macOS, from the Terminal

A file downloaded with `curl` is not marked as coming from the internet, so macOS opens the app without the *Open Anyway* step. Paste this in the Terminal:

```sh
v=0.4.1
curl -fLO "https://github.com/echidistanti/renamebot/releases/download/v$v/RenameBot-$v-macos-arm64.zip"
ditto -x -k "RenameBot-$v-macos-arm64.zip" /Applications
```

The same three lines with a newer version update it.

### Requirements

A 64-bit system and a screen that fits a window of 960 × 620.

- *Windows 11.* The window is drawn with Direct3D 11. Windows 10 may work; I have not checked.
- *macOS 12 or newer, Apple Silicon.* The window is drawn with Metal. Intel Macs are not supported.
- *Linux, x86-64.* glibc 2.35 or newer (Ubuntu 22.04, Debian 12, Fedora 36 or later), X11 or Wayland, Vulkan or OpenGL (Mesa is fine), the `fontconfig`, `libxkbcommon` and `libxkbcommon-x11` libraries, and `xdg-desktop-portal` for the file dialogs, which every mainstream desktop has. AppImages need FUSE 2 (`libfuse2`; on Ubuntu 24.04 `libfuse2t64`), or start it with `--appimage-extract-and-run`.

### Keys

Renaming from the file name needs nothing. For films from the internet you need a free [TMDB API key](https://www.themoviedb.org/settings/api); series work without it, through TVmaze. Subtitles need an [OpenSubtitles API key](https://www.opensubtitles.com/consumers) to search and an OpenSubtitles account to download. Keys go in *Options*.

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

*Appearance* follows the system, light or dark, and changes along with it; *Light* and *Dark* keep the window as you want it. *Colour* picks the accent from seven: teal, which is RenameBot's own, blue, violet, magenta, red, green and graphite.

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

## Workspace layout

| Path | Contents |
| --- | --- |
| `src/main.rs`, `app.rs`, `app/` | the window: its state and the work behind it; its screens, one file per region, the shortcuts and the tests that drive it |
| `src/ui.rs`, `icons.rs`, `skin.rs`, `brand.rs` | the controls; the icons in the buttons; colours and title bar shared with my other apps; the accent colour and the mark (GPUI) |
| `src/template.rs`, `mask.rs`, `guess.rs` | name formats, masks, recognising names |
| `src/plan.rs`, `ops.rs` | the preview and its conflicts; moving, copying, linked files, undo history |
| `src/metadata.rs`, `subs.rs`, `http.rs` | TMDB and TVmaze; OpenSubtitles; HTTP with the disk cache |
| `src/config.rs`, `look.rs`, `i18n.rs`, `error.rs`, `fsx.rs` | settings and presets; light or dark, and the accents; every text in Italian and English; errors; safe file writes |
| `assets/`, `docs/` | the icon (SVG source, PNG, ICO) and the fonts; screenshots |
| `packaging/`, `build.rs` | Inno Setup script; the AppImage script and desktop entry; the Mac app script and `Info.plist`; the exe icon |
| `.github/` | CI, release and screenshot workflows; the script that drives the screenshots |

## Building from source

Rust 1.95 or newer.

```sh
cargo run -- ~/Downloads          # debug build, optionally with files or folders to open
cargo test                        # the tests; no network needed
cargo clippy --all-targets -- -D warnings
cargo build --release             # target/release/renamebot(.exe)
packaging/linux/build-appimage.sh 0.5.0  # on Linux, after cargo build --release: dist/RenameBot-0.5.0-x86_64.AppImage
packaging/macos/build-app.sh 0.5.0       # on macOS, the same: dist/RenameBot-0.5.0-macos-arm64.zip
```

On Ubuntu, CI installs `libxkbcommon-dev`, `libxkbcommon-x11-dev` and `libfontconfig-dev` before building, and `zsync` to pack the AppImage. On a Mac the Xcode command line tools are enough. On Windows, the icon goes into the exe through `rc.exe` from the Windows SDK; without it the program builds anyway, without an icon.

**GitHub does the heavy lifting.**

- `ci.yml` runs Clippy and the tests on Linux, Windows and macOS on every pull request and every push to `main`. It also builds the AppImage, the Windows exe and the Mac app as a release does, starts the AppImage and the Mac app, and keeps all three for a week as artifacts.
- `release.yml` (*Actions → Release → Run workflow*, with the version) builds the Windows exe, the [Inno Setup](https://jrsoftware.org/isinfo.php) installer and the zip on Windows, the AppImage with its `.zsync` file on Ubuntu 22.04, and the Mac app on an Apple Silicon runner, and attaches everything to a draft release. Publishing the draft creates the tag.
- `screenshots.yml` (*Actions → Screenshots → Run workflow*) starts RenameBot on a virtual display with made-up files, drives it with `xdotool` through `.github/screenshots.sh`, and keeps the images for a week, ready to copy into `docs/`.

## Contributing

Bug reports are welcome. Please include the RenameBot version, your system (Windows or macOS version, or Linux distribution and desktop, X11 or Wayland), what you did and expected, and a few of the file names involved, with anything private removed. For a pull request, keep it small and make sure `cargo fmt`, Clippy and the tests pass, and add any user-visible text to `src/i18n.rs` in both languages.

## Privacy

No accounts of its own, no telemetry, no update check. RenameBot connects to `api.themoviedb.org`, `api.tvmaze.com` and `api.opensubtitles.com` (and the download link OpenSubtitles hands back) only when you turn on online data or search and download subtitles.

| | Windows | Linux | macOS |
| --- | --- | --- | --- |
| Settings (`config.json`) and undo history (`history.json`) | `%APPDATA%\RenameBot` | `~/.local/share/RenameBot` | `~/Library/Application Support/RenameBot` |
| Online answers (seven days) | `%LOCALAPPDATA%\RenameBot\http` | `~/.cache/RenameBot/http` | `~/Library/Caches/RenameBot/http` |

API keys and the OpenSubtitles password are stored as plain text in `config.json`; on Linux and macOS the file is readable only by you. Settings from Bobina are moved over on the first start.

## Acknowledgements

This product uses the TMDB API but is not endorsed or certified by TMDB. Film and series data from [The Movie Database](https://www.themoviedb.org).

Series data from [TVmaze](https://www.tvmaze.com), licensed [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Subtitles from [OpenSubtitles.com](https://www.opensubtitles.com).

The window is built with [GPUI](https://github.com/zed-industries/gpui), from the makers of Zed, and [GPUI Kit](https://github.com/longbridge/gpui-kit) by Longbridge, both under the Apache License 2.0; the icons in the buttons are from [Lucide](https://lucide.dev) (ISC). It carries two fonts, each with its licence in `assets/fonts/`: [Ubuntu](https://design.ubuntu.com/font) Light, used on Linux (Ubuntu Font Licence 1.0), and [Hack](https://sourcefoundry.org/hack/) (MIT and Bitstream Vera licences).

Built also with [rfd](https://github.com/PolyMeilex/rfd), [ureq](https://github.com/algesten/ureq), [serde](https://serde.rs), [regex](https://github.com/rust-lang/regex), [dirs](https://github.com/dirs-dev/dirs-rs), [winresource](https://github.com/BenjaminRi/winresource), [Inno Setup](https://jrsoftware.org/isinfo.php) and [appimagetool](https://github.com/AppImage/appimagetool).

## Author & License

- **Author:** [echidistanti](https://github.com/echidistanti)
- **License:** [MIT](LICENSE). The fonts in `assets/fonts/` keep their own licences.
