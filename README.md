<div align="center">

<img src="docs/assets/banner.svg" width="900" alt="SearchAnything. Find anything. Instantly." />

<br />

<a href="#features"><img src="docs/assets/nav-features.svg" alt="Features" height="42" /></a>
<a href="#how-it-works"><img src="docs/assets/nav-how.svg" alt="How it works" height="42" /></a>
<a href="#themes"><img src="docs/assets/nav-preview.svg" alt="Preview" height="42" /></a>
<a href="#plugins"><img src="docs/assets/nav-plugins.svg" alt="Plugins" height="42" /></a>
<a href="#installation"><img src="docs/assets/nav-download.svg" alt="Download" height="42" /></a>

<br /><br />

A blazing-fast, modern file searcher written in Rust.<br />
Real-time results across your drives, powerful filters, smart ranking, customizable themes and a flexible plugin system.

[Download](https://github.com/CyberSecPwnerrr/SearchAnything/releases) · [Build from source](#build-from-source) · [Plugin guide](docs/PLUGINS.md) · [Website](https://cybersecpwnerrr.github.io/SearchAnything/)

![License: PolyForm Noncommercial](https://img.shields.io/badge/license-PolyForm%20Noncommercial-2979ff) ![Rust](https://img.shields.io/badge/written%20in-Rust-2979ff) ![Version](https://img.shields.io/badge/version-1.1.0-2979ff) ![Platform](https://img.shields.io/badge/platform-Windows-2979ff)

</div>

<p align="center">
  <img src="docs/assets/demo.svg" alt="Animated illustration of the SearchAnything interface searching for the word report" width="900" />
</p>
<p align="center"><sub>Animated illustration drawn from the application's own layout and Obsidian theme colours.</sub></p>

## Current Stats

![Clones](https://img.shields.io/badge/Clones-171-blue?style=for-the-badge)
![Unique Cloners](https://img.shields.io/badge/Unique_Cloners-84-green?style=for-the-badge)
![Views](https://img.shields.io/badge/Views-150-orange?style=for-the-badge)
![Unique Visitors](https://img.shields.io/badge/Unique_Visitors-6-purple?style=for-the-badge)

![GitHub Stars](https://img.shields.io/github/stars/CyberSecPwnerrr/SearchAnything?style=for-the-badge&logo=github&color=2979ff) ![GitHub Forks](https://img.shields.io/github/forks/CyberSecPwnerrr/SearchAnything?style=for-the-badge&logo=github&color=2979ff) ![Release Downloads](https://img.shields.io/github/downloads/CyberSecPwnerrr/SearchAnything/total?style=for-the-badge&logo=github&color=2979ff)


## Contents

- [Features](#features)
- [How it works](#how-it-works)
- [Installation](#installation)
- [Build from source](#build-from-source)
- [Keyboard shortcuts](#keyboard-shortcuts)
- [Query syntax](#query-syntax)
- [Filters](#filters)
- [Themes](#themes)
- [Plugins](#plugins)
- [Configuration and data](#configuration-and-data)
- [Project structure](#project-structure)
- [Supported platforms](#supported-platforms)
- [Current limitations](#current-limitations)
- [Roadmap](#roadmap)
- [Contributing](#contributing)
- [Support the project](#support-the-project)
- [License](#license)

## Features

| | |
|---|---|
| **Instant search** | A parallel in-memory index, SIMD substring search across all CPU cores, and incremental narrowing while you type. The time of every search is shown live in the search bar. |
| **Instant startup** | The index is cached on disk and loaded quickly on launch. A background rescan swaps in fresh data without interrupting you. |
| **Smart ranking** | Exact name, then name without extension, then prefix, then word start, then substring. |
| **Filters** | An animated dropdown with file types, date modified (presets or a custom range), size, sort order, and case, path and regex options. Active filters appear as removable chips. |
| **Themes** | Seven built-in themes plus plugin themes. Changing theme splashes the new colours out from where you clicked. |
| **Plugins** | Add right-click actions, keyword search providers, filter presets and themes with a `plugin.toml`. No compiling and no Rust required. |
| **Desktop polish** | Custom borderless window, typed-logo startup splash, CRT-style close animation, shrink-to-tray animation, drawn file and folder icons, full keyboard control. |

## How it works

SearchAnything separates building the index from searching it.

1. **Scan.** Directories are read with the operating system's normal filesystem API. No administrator rights are needed. On Windows every existing drive letter is scanned.
2. **Index.** Name, size, modified time and file type are stored in a compact in-memory index: names live in two flat byte arenas (original and lowercase) so a search is a tight scan with no allocation per entry.
3. **Cache.** The index is written to `index.bin` in the config folder after a scan.
4. **Search.** Each query runs against the in-memory index in parallel on all cores, using SIMD-accelerated substring matching.
5. **Narrow.** When a new query extends the previous one, only the previous hits are re-checked instead of the whole index.
6. **Rank and filter.** Results are ordered by match quality and filtered by the criteria you chose.
7. **Act.** Open a result, reveal it in the file manager, copy its path or name, or run a plugin action.

There are three ways an index gets built, and they behave differently:

| Situation | What happens |
|---|---|
| **First launch, no cache** | Drives are scanned and results stream in while the scan runs. The index is cached when it finishes. |
| **Later launches** | The cached index loads from disk and is searchable immediately. A background rescan starts. |
| **Background rescan or `F5`** | The current index stays searchable while a fresh scan runs, then the new data is swapped in and the cache is updated. |

The duration of a first full scan depends on your drives and how many files they hold. The Settings page shows how long your last full scan took.

## Installation

SearchAnything currently supports Windows only. There is no Linux or macOS support yet.

### Windows

Prebuilt Windows builds, when published, are listed on the [Releases page](https://github.com/CyberSecPwnerrr/SearchAnything/releases). Keep `SearchAnything.exe` and its `plugins` folder next to each other. There is no installer.

Every push is also built by GitHub Actions as a `SearchAnything-windows-x64` artifact, available from the repository's [Actions tab](https://github.com/CyberSecPwnerrr/SearchAnything/actions) when you are signed in to GitHub.

If no release is available yet, build from source below.

## Build from source

Install Rust from <https://rustup.rs>. rustup may ask you to install the Visual Studio C++ Build Tools. Building is supported on Windows only for now.

```bash
git clone https://github.com/CyberSecPwnerrr/SearchAnything
cd SearchAnything
cargo run --release
```

**Windows shortcut.** Double-click `build.bat`. It builds a release binary and places `SearchAnything.exe` and `plugins/` in `dist/`.

## Keyboard shortcuts

| Key | Action |
|---|---|
| `↑` `↓` `PgUp` `PgDn` | Move selection |
| `Enter` or double-click | Open |
| `Ctrl+Enter` | Reveal in file manager |
| `Ctrl+Shift+C` | Copy full path |
| `Ctrl+F` | Filter dropdown |
| `Ctrl+T` | Next theme |
| `F5` | Rescan drives |
| `Esc` | Close menu, then clear query, then minimize to tray |

Right-click a result for Open, Open containing folder, Copy full path, Copy name, and any plugin actions.

## Query syntax

| Syntax | Meaning |
|---|---|
| `foo bar` | Names containing both words |
| `"exact phrase"` | A phrase containing spaces |
| `ext:png;jpg` | Only these extensions (`;` or `,` separated) |
| `file:` / `folder:` | Only files / only folders |
| `projects\src` | Match against the full path (any term containing `\` or `/`) |
| `g rust egui` | A plugin keyword (here `g`) followed by a query, which opens a web search |

The `.*` option switches the whole query to a regular expression.

## Filters

Open the dropdown with `Ctrl+F` or the filter button.

| Group | Options |
|---|---|
| File type | Folders, Documents, Images, Video, Audio, Archives, Code, Apps, Other |
| Options | Match case, Match folder path, Regular expression |
| Date modified | Any time, Today, Past 7 days, Past 30 days, Past year, or a custom `YYYY-MM-DD` range |
| Sort by | Best match, Name, Largest first, Newest first |
| Size | Any, Under 1 MB, 1 to 100 MB, 100 MB to 1 GB, Over 1 GB |
| Plugin presets | Saved queries added by plugins |

## Themes

<p align="center">
  <img src="docs/assets/themes.svg" alt="Animated cycle through the seven built-in themes and the three Neon Themes plugin themes" width="900" />
</p>

Open **Settings** and pick a theme, or press `Ctrl+T` to cycle. Plugins can add more themes with a `[[theme]]` section. Only `name`, `bg` and `accent` are required, and the remaining colours are derived. The splash animation can be turned off under **Animations** in Settings.

## Plugins

A plugin is a folder containing a `plugin.toml`. Drop it into a `plugins` folder and press **Reload plugins** on the Plugins page. A plugin can mix any of four sections:

| Section | Adds |
|---|---|
| `[[action]]` | A right-click command that runs a program or opens a URL |
| `[[provider]]` | A search keyword that opens a web search |
| `[[filter]]` | A saved query shown in the filter dropdown |
| `[[theme]]` | A colour theme |

```toml
name = "Web Search"

[[provider]]
name    = "YouTube"
keyword = "yt"
url     = "https://www.youtube.com/results?search_query={query}"

[[action]]
name    = "Open in VS Code"
program = "code"
args    = ["{path}"]

[[filter]]
name  = "Screenshots"
query = "screenshot ext:png;jpg"

[[theme]]
name   = "Hacker Terminal"
bg     = "#000000"
accent = "#39ff14"
text   = "#b6ffb0"
```

Four examples ship in [`plugins/`](plugins): Web Search, Dev Tools, Quick Filters and Neon Themes. The full guide, including placeholders such as `{path}`, `{dir}`, `{name}`, `{stem}` and `{ext}`, is in [docs/PLUGINS.md](docs/PLUGINS.md).

Plugins can start programs on your PC, so only install plugins you trust.

## Configuration and data

| What | Where |
|---|---|
| Settings and index cache | `%APPDATA%\SearchAnything` |
| Files | `settings.toml` and `index.bin` |
| Plugins | Next to the executable, in the current working directory, or in the config folder under `plugins` |

Settings is also where you can rescan, clear the index cache, turn animations off and choose whether the close button minimizes to the tray.

## Project structure

```
src/
  main.rs        entry point and window options
  app.rs         app state, search worker, filters, splash/close/tray phases
  index.rs       parallel indexer, metadata, on-disk cache
  search.rs      parallel search, ranking, filters, incremental narrowing
  plugins.rs     plugin loader and runners
  theme.rs       built-in and plugin themes
  settings.rs    persistent settings
  icons.rs       vector file, folder and UI icons
  widgets.rs     custom widgets and helpers
  ui_chrome.rs   sidebar, top bar, splash, theme splash
  ui_search.rs   search bar, dashboard, results, filter dropdown
  ui_pages.rs    plugins and settings pages
  tray.rs        system tray (Windows)
plugins/         example plugins
docs/            plugin guide and README assets
website/         project website (Vite and React)
.github/         build and website deployment workflows
```

The desktop app uses [egui](https://github.com/emilk/egui) through `eframe`, with `rayon` for parallelism, `memchr` for SIMD substring search and `regex` for regular expressions.

## Supported platforms

| Platform | Status |
|---|---|
| Windows | Supported. Built and packaged by CI on every push |
| Linux | Not supported yet |
| macOS | Not supported yet |

## Current limitations

- There is no Linux or macOS support yet. SearchAnything is Windows only for now.
- Indexing uses the normal OS directory API, so a first scan of a large drive is not instant. Reading the NTFS MFT or USN journal is not implemented.
- The index is refreshed by rescanning. The app does not watch the filesystem for live changes.
- There is no global hotkey.
- Plugins are declarative `plugin.toml` files. There is no native plugin API yet.
- File icons are drawn by the app, not the operating system's shell icons.

## Roadmap

These are ideas for future work, not implemented features:

- Linux and macOS support
- Live filesystem watching
- A global hotkey to summon the window
- A native plugin API for plugins that hook into the search itself
- Operating system shell icons
- Faster cold scans on NTFS by reading the MFT and USN journal, which requires administrator rights

## Contributing

Issues and pull requests are welcome.

1. Open an issue describing the bug or idea.
2. Fork the repository and create a branch.
3. Run `cargo build --release` and check the change in the app.
4. Open a pull request that explains what changed and why.

Plugins are the easiest way to contribute: share a folder with a `plugin.toml` and a short description.

### Website

The project site lives in [`website`](website) and is separate from the app:

```bash
cd website
npm install
npm run dev
npm run build
```

The built site is in `website/dist`. The workflow in `.github/workflows/pages.yml` deploys it to GitHub Pages when Pages is set to use GitHub Actions in the repository settings.

## Support the project

SearchAnything is an independent open-source project built with Rust. If you find it useful and want to support its continued development, consider buying me a coffee on Ko-fi. Support is entirely optional, and every feature is free for everyone.

If SearchAnything is useful to you, consider giving the repository a ⭐ on GitHub. Stars help other people discover the project and encourage continued development.

## License

PolyForm Noncommercial License 1.0.0. See [LICENSE](LICENSE). Copyright (c) 2026 cybersecpwner.

Repository: <https://github.com/CyberSecPwnerrr/SearchAnything> · Releases: <https://github.com/CyberSecPwnerrr/SearchAnything/releases>
