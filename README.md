<a id="top"></a>

<div align="center">

<img src="docs/assets/banner.svg" width="900" alt="SearchAnything. Find anything. Instantly." />

<br />

<a href="#features"><img src="docs/assets/nav-features.svg" alt="Features" height="42" /></a>
<a href="#how-it-works"><img src="docs/assets/nav-how.svg" alt="How it works" height="42" /></a>
<a href="#application-preview"><img src="docs/assets/nav-preview.svg" alt="Preview" height="42" /></a>
<a href="#plugins"><img src="docs/assets/nav-plugins.svg" alt="Plugins" height="42" /></a>
<a href="#download"><img src="docs/assets/nav-download.svg" alt="Download" height="42" /></a>

<br /><br />

[![Releases](https://img.shields.io/badge/Download-Releases-2979ff?style=for-the-badge&logo=github&logoColor=white)](https://github.com/CyberSecPwnerrr/SearchAnything/releases)
[![Plugin guide](https://img.shields.io/badge/Plugin-guide-00c8ff?style=for-the-badge)](docs/PLUGINS.md)
[![Website source](https://img.shields.io/badge/Website-source-262630?style=for-the-badge)](website)

![License: PolyForm Noncommercial](https://img.shields.io/badge/license-PolyForm%20Noncommercial-2979ff) ![Rust](https://img.shields.io/badge/written%20in-Rust-2979ff) ![Version](https://img.shields.io/badge/version-1.1.0-2979ff) ![Platform](https://img.shields.io/badge/Windows%20desktop%20app-2979ff)

**A blazing-fast, modern file searcher written in Rust.**<br />
Real-time results across your drives, powerful filters, smart ranking, customizable themes and a flexible plugin system.

</div>

<p align="center">
  <img src="docs/assets/demo.svg" alt="Animated illustration of SearchAnything searching for the word report" width="900" />
</p>
<p align="center"><sub>Animated illustration drawn from the app's own layout and Obsidian theme colours, running on a small sample index.</sub></p>

<details>
<summary><b>Table of contents</b> (click to expand)</summary>

- [Features](#features)
- [How it works](#how-it-works)
- [Application preview](#application-preview)
- [Query syntax and filters](#query-syntax-and-filters)
- [Plugins](#plugins)
- [Desktop experience](#desktop-experience)
- [Download](#download)
- [Configuration and data](#configuration-and-data)
- [Project structure](#project-structure)
- [Supported platforms](#supported-platforms)
- [Current limitations](#current-limitations)
- [Roadmap](#roadmap)
- [Contributing](#contributing)
- [Support the project](#support-the-project)
- [License](#license)

</details>

---

## Features

Built for the moment you start typing. Everything below is implemented in the repository today. Click a feature to expand it.

<details open>
<summary><b>⚡ Instant search</b></summary>
<br />

SearchAnything keeps a parallel in-memory index. Each query is a SIMD substring scan across every available CPU core, and results narrow incrementally while you type. The time of every search is shown live in the search bar.

- Flat arena of names with SIMD `memmem` matching
- All cores via a parallel iterator
- Incremental narrowing on extended queries

Candidates left in the demo index as each letter is typed (the real app re-checks only the previous hits when a query is extended):

| Typed | Candidates left | |
|---|---|---|
| `s` | **23** | `██████████████████████████████` |
| `sc` | **3** | `████░░░░░░░░░░░░░░░░░░░░░░░░░░` |
| `scr` | **3** | `████░░░░░░░░░░░░░░░░░░░░░░░░░░` |
| `scre` | **3** | `████░░░░░░░░░░░░░░░░░░░░░░░░░░` |
| `scree` | **3** | `████░░░░░░░░░░░░░░░░░░░░░░░░░░` |
| `screen` | **3** | `████░░░░░░░░░░░░░░░░░░░░░░░░░░` |

</details>

<details>
<summary><b>🚀 Instant startup</b></summary>
<br />

The index is cached on disk and loaded quickly on the next launch, so you can search right away. A background rescan then builds fresh data and swaps it in without interrupting what you are doing.

- Cache stored in your user config folder
- Press `F5` to rescan, or clear the cache from Settings
- First launch streams results in as the scan progresses

```mermaid
flowchart LR
    A([Launch]) --> B[Cache loaded]
    B --> C([Searchable])
    C --> D[Rescan runs in background]
    D --> E[Fresh index swapped in]
```

</details>

<details>
<summary><b>🎯 Smart ranking</b></summary>
<br />

Results are ordered by how well the name matches, so the file you meant comes first: exact name, then name without extension, then prefix, then word start, then any substring. Shorter names win ties.

Computed from the demo index for the query `report`:

| # | Result | Match class |
|---|---|---|
| 1 | 📁 **report** | Exact name |
| 2 | 📄 **report**.rs | Name without extension |
| 3 | 📄 **report**.pdf | Name without extension |
| 4 | 📊 **report**\_2025.xlsx | Prefix |
| 5 | 📝 Q3 **report**.docx | Word start |
| 6 | 📝 yearly-**report**-draft.txt | Word start |
| 7 | 📄 annual**report**.pdf | Substring |

</details>

<details>
<summary><b>🔎 Powerful filters</b></summary>
<br />

An animated filter dropdown (`Ctrl+F`) narrows results without leaving the keyboard, and a compact query syntax covers the rest. See [Query syntax and filters](#query-syntax-and-filters) for the full reference.

| Filter | Options |
|---|---|
| **File types** | Folders, documents, images, video, audio, archives, code, apps, other |
| **Date modified** | Today, past 7 or 30 days, past year, or a custom range |
| **Size** | Under 1 MB, 1 to 100 MB, 100 MB to 1 GB, over 1 GB |
| **Sorting** | Best match, name, largest first, newest first |
| **Match options** | Match case, match folder path, regular expression |
| **Active chips** | Every filter shows as a removable chip under the search bar |

</details>

<details>
<summary><b>🎨 Custom themes</b></summary>
<br />

Seven built-in themes, plus any theme a plugin adds. Switching theme splashes the new colours out from where you clicked, and the animation can be turned off in Settings. See the live cycle in the [Application preview](#application-preview).

</details>

## How it works

Indexing is separate from searching. Once an index exists in memory, every query runs against it, not against your disk.

```mermaid
flowchart LR
    subgraph first [First launch: no cache yet]
        direction TB
        a1[Scan every drive with the OS directory API] --> a2[Collect name, size, modified time and type]
        a2 --> a3[Results stream in while the scan runs]
        a3 --> a4[Index saved to disk as a cache]
    end
    subgraph cached [Cached startup: every launch after that]
        direction TB
        b1[Load the cached index from disk] --> b2[Search works immediately]
        b2 --> b3[A background rescan starts]
    end
    subgraph rescan [Background rescan: after a cached start, or F5]
        direction TB
        c1[Scan drives again in the background] --> c2[Current index stays searchable]
        c2 --> c3[Fresh data is swapped in]
        c3 --> c4[Cache is updated]
    end
    first --> cached --> rescan
```

> [!NOTE]
> How long the first scan takes depends on your drives and how many files they hold. SearchAnything reads directories through the normal OS API, so it does not claim instant cold scans. The Settings page shows the duration of your own last full scan.

On Windows every existing drive letter is scanned. On Linux and macOS the root `/` is scanned, skipping virtual filesystems such as `/proc` and `/sys`. No administrator rights are needed.

<details>
<summary><b>The seven steps behind every search</b> (click to expand)</summary>
<br />

| Step | What happens | When |
|---|---|---|
| **01 Scan** | Directories are read with the operating system's filesystem API. No administrator rights are needed. | Indexing |
| **02 Index** | Name, size, modified time and file type go into a compact in-memory index. Names live in two flat byte arenas (original and lowercase), so a search is a tight scan with no allocation per entry. | Indexing |
| **03 Cache** | The index is written to `index.bin` in the config folder so it loads quickly on later launches. | Startup |
| **04 Search** | Each query runs against the in-memory index in parallel on all cores, using SIMD-accelerated substring matching. | Every keystroke |
| **05 Narrow** | If the new query extends the previous one, only the previous hits are re-checked instead of the whole index. | Every keystroke |
| **06 Rank and filter** | Results are ordered by match quality and filtered by type, date, size, options and sort order. | Every keystroke |
| **07 Act** | Open a result, reveal it in the file manager, copy its path or name, or run a plugin action. | Results |

</details>

## Application preview

This is the real interface, recreated from the application's own layout, labels and theme colours, running on a sample index rather than your files. Pick a view below.

<details open>
<summary><b>Search</b>: live results with highlighted matches, size and modified columns, and the search time in the bar</summary>
<br />

<p align="center">
  <img src="docs/assets/demo.svg" alt="Search view of the SearchAnything preview" width="900" />
</p>

Use `↑` `↓` to move, or right-click a result for Open, Open containing folder, Copy full path, Copy name and any plugin actions.

</details>

<details>
<summary><b>Filters</b>: file types, options, date, sort order and size, with plugin presets at the bottom</summary>
<br />

Open the dropdown with `Ctrl+F` or the filter button.

| Group | Options |
|---|---|
| File type | Folders, Documents, Images, Video, Audio, Archives, Code, Apps, Other |
| Options | Match case, Match folder path, Regular expression |
| Date modified | Any time, Today, Past 7 days, Past 30 days, Past year, or a custom `YYYY-MM-DD` range |
| Sort by | Best match, Name, Largest first, Newest first |
| Size | Any, Under 1 MB, 1 to 100 MB, 100 MB to 1 GB, Over 1 GB |
| Plugin presets | Saved queries added by plugins |

</details>

<details>
<summary><b>Themes</b>: seven built-in themes plus the three from the bundled Neon Themes plugin</summary>
<br />

<p align="center">
  <img src="docs/assets/themes.svg" alt="Animated cycle through Obsidian, Midnight, Cyber Green, Dracula, Ocean, Sunset, Daylight and the plugin themes Neon Pink, Hacker Terminal and Solar Gold" width="900" />
</p>

Open **Settings** and pick a theme, or press `Ctrl+T` to cycle. Plugins can add more themes with a `[[theme]]` section. Only `name`, `bg` and `accent` are required, and the remaining colours are derived. The splash animation can be turned off under **Animations** in Settings.

| Built-in | Accent | Plugin (Neon Themes) | Accent |
|---|---|---|---|
| Obsidian | `#2979ff` | Neon Pink | `#ff2d95` |
| Midnight | `#7aa2ff` | Hacker Terminal | `#39ff14` |
| Cyber Green | `#00ff88` | Solar Gold | `#ffb000` |
| Dracula | `#bd93f9` | | |
| Ocean | `#38bdf8` | | |
| Sunset | `#fb7185` | | |
| Daylight | `#4f46e5` | | |

</details>

<details>
<summary><b>Plugins</b>: every plugin can be switched on or off</summary>
<br />

Turn Dev Tools off and its right-click actions disappear from the results menu. A broken manifest shows an error on the Plugins page instead of crashing the app. Details are in the [Plugins](#plugins) section below.

</details>

## Query syntax and filters

| Syntax | Meaning |
|---|---|
| `foo bar` | Names containing both words |
| `"exact phrase"` | A phrase containing spaces |
| `ext:png;jpg` | Only these extensions (`;` or `,` separated) |
| `file:` / `folder:` | Only files / only folders |
| `projects\src` | Match against the full path (any term containing `\` or `/`) |
| `g rust egui` | A plugin keyword (here `g`) followed by a query, which opens a web search |

The `.*` option switches the whole query to a regular expression.

## Plugins

**Extend it with a text file.** A plugin is a folder with a `plugin.toml`. There is nothing to compile and no Rust required. Drop it into the `plugins` folder and press **Reload plugins** on the Plugins page.

- **Four building blocks.** Right-click actions, keyword search providers, filter presets and colour themes, in any mix.
- **Safe by default.** A broken manifest shows an error on the Plugins page instead of crashing the app, and each plugin has an on/off switch.
- **Four examples ship in [`plugins/`](plugins).** Web Search, Dev Tools, Quick Filters and Neon Themes.
- **Trust matters.** Plugins can start programs on your PC, so only install plugins you trust.

| Section | Adds |
|---|---|
| `[[action]]` | A right-click command that runs a program or opens a URL |
| `[[provider]]` | A search keyword that opens a web search |
| `[[filter]]` | A saved query shown in the filter dropdown |
| `[[theme]]` | A colour theme |

Pick a plugin type to see an example manifest:

<details open>
<summary><b>Right-click actions</b></summary>

```toml
# plugins/dev-tools/plugin.toml (excerpt)
name        = "Dev Tools"
version     = "1.0"
author      = "cybersecpwner"
description = "Right-click actions for developers."

[[action]]
name    = "Open in VS Code"
program = "code"
args    = ["{path}"]

[[action]]
name       = "View on GitHub search"
url        = "https://github.com/search?q={name}"
applies_to = "file"
extensions = ["rs", "py", "js", "ts", "go"]
```

Adds entries to the right-click menu of a result. Run a program with arguments, or open a URL. Placeholders: `{path}` `{dir}` `{name}` `{stem}` `{ext}`.

</details>

<details>
<summary><b>Web search providers</b></summary>

```toml
# plugins/web-search/plugin.toml (excerpt)
name = "Web Search"

[[provider]]
name    = "Google"
keyword = "g"
url     = "https://www.google.com/search?q={query}"

[[provider]]
name    = "YouTube"
keyword = "yt"
url     = "https://www.youtube.com/results?search_query={query}"
```

Type the keyword, a space and a query, for example `g rust egui` or `yt lofi mix`. The file search is replaced by an open-in-browser result, and the query is URL-encoded for you. The bundled plugin ships five providers: `g` Google, `ddg` DuckDuckGo, `yt` YouTube, `gh` GitHub and `so` Stack Overflow.

</details>

<details>
<summary><b>Filter presets</b></summary>

```toml
# plugins/quick-filters/plugin.toml (excerpt)
name = "Quick Filters"

[[filter]]
name  = "Screenshots"
query = "screenshot ext:png;jpg"

[[filter]]
name  = "Source code"
query = "ext:rs;py;js;ts;go;c;cpp"
```

Saved queries shown as chips at the bottom of the filter dropdown. They use the same query syntax you type in the search bar.

</details>

<details>
<summary><b>Themes</b></summary>

```toml
# plugins/neon-themes/plugin.toml (excerpt)
name = "Neon Themes"

[[theme]]
name   = "Hacker Terminal"
dark   = true
bg     = "#000000"
accent = "#39ff14"
text   = "#b6ffb0"
```

Only `name`, `bg` and `accent` are required. Panel, elevated, hover, border, accent2 and sub colours are derived when you leave them out.

</details>

The full guide, including placeholders such as `{path}`, `{dir}`, `{name}`, `{stem}` and `{ext}`, is in [docs/PLUGINS.md](docs/PLUGINS.md).

## Desktop experience

A utility that feels native to its own design. Built with [egui](https://github.com/emilk/egui) and drawn entirely by the app, so every animation and control is consistent across themes.

<details>
<summary><b>What the app draws for itself</b></summary>
<br />

| | |
|---|---|
| **Custom borderless window** | Draws its own title bar, window controls and rounded corners. Drag it from the sidebar logo or top bar. |
| **Startup splash** | A typed-logo splash plays when the app opens. |
| **Animated closing** | A CRT-style close animation plays when you quit. |
| **Shrink to tray** | Minimizing shrinks the window into the system tray. Turn on *Close button minimizes to tray* to keep it running. |
| **System tray** | Works on Windows and macOS. On Linux the minimize button simply minimizes. |
| **Drawn icons** | Vector folder icons and per-type file icons for documents, images, audio, video, archives, code and apps. |
| **Keyboard first** | Move, open, reveal, copy, filter, switch theme and rescan without touching the mouse. |
| **Optional animations** | One switch in Settings turns off the splash, close, tray and theme effects. |

</details>

### Keyboard shortcuts

| Key | Action |
|---|---|
| <kbd>↑</kbd> <kbd>↓</kbd> <kbd>PgUp</kbd> <kbd>PgDn</kbd> | Move selection |
| <kbd>Enter</kbd> or double-click | Open |
| <kbd>Ctrl</kbd> + <kbd>Enter</kbd> | Reveal in file manager |
| <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>C</kbd> | Copy full path |
| <kbd>Ctrl</kbd> + <kbd>F</kbd> | Filter dropdown |
| <kbd>Ctrl</kbd> + <kbd>T</kbd> | Next theme |
| <kbd>F5</kbd> | Rescan drives |
| <kbd>Esc</kbd> | Close menu, then clear query, then minimize to tray |

## Download

SearchAnything is free to use for noncommercial purposes, and the source code is available. Use a published release when one is available, or build it yourself in a few commands.

<div align="center">

[![GitHub Releases](https://img.shields.io/badge/GitHub-Releases-2979ff?style=for-the-badge&logo=github&logoColor=white)](https://github.com/CyberSecPwnerrr/SearchAnything/releases)
[![Source code](https://img.shields.io/badge/Source%20code-.zip-262630?style=for-the-badge)](https://github.com/CyberSecPwnerrr/SearchAnything/archive/HEAD.zip)

</div>

<details open>
<summary><b>Windows</b></summary>
<br />

Prebuilt Windows builds are listed on the [Releases page](https://github.com/CyberSecPwnerrr/SearchAnything/releases) when a release has been published. Keep `SearchAnything.exe` and its `plugins` folder side by side. There is no installer. If no release is listed yet, building from source takes a few minutes.

Every push is also built on GitHub Actions as a `SearchAnything-windows-x64` artifact, available from the [Actions tab](https://github.com/CyberSecPwnerrr/SearchAnything/actions) when you are signed in to GitHub.

**Requirements**

- Windows with a GPU driver that supports OpenGL
- No Rust toolchain needed for a release build
- Linux and macOS: build from source (CI only packages Windows)

</details>

<details>
<summary><b>Build from source</b></summary>
<br />

Install Rust from <https://rustup.rs>. On Windows, rustup may ask you to install the Visual Studio C++ Build Tools.

```bash
git clone https://github.com/CyberSecPwnerrr/SearchAnything
cd SearchAnything
cargo run --release
```

**Windows shortcut.** Double-click `build.bat`. It builds a release binary and places `SearchAnything.exe` and `plugins/` in `dist/`.

</details>

<details>
<summary><b>Linux dependencies</b></summary>
<br />

On Debian and Ubuntu:

```bash
sudo apt install libxkbcommon-dev libwayland-dev libx11-dev libgl1-mesa-dev
```

</details>

## Configuration and data

| What | Where |
|---|---|
| Settings and index cache | `%APPDATA%\SearchAnything` on Windows, otherwise `$XDG_CONFIG_HOME/SearchAnything` or `~/.config/SearchAnything` |
| Files | `settings.toml` and `index.bin` |
| Plugins | Next to the executable, in the current working directory, or in the config folder under `plugins` |

Settings is also where you can rescan, clear the index cache, turn animations off and choose whether the close button minimizes to the tray.

## Project structure

<details>
<summary><b>Show the source tree</b></summary>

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
  tray.rs        system tray (Windows and macOS)
plugins/         example plugins
docs/            plugin guide and README assets
website/         project website (Vite and React)
.github/         build and website deployment workflows
```

</details>

The desktop app uses [egui](https://github.com/emilk/egui) through `eframe`, with `rayon` for parallelism, `memchr` for SIMD substring search and `regex` for regular expressions.

## Supported platforms

| Platform | Status |
|---|---|
| Windows | Built and packaged by CI on every push |
| Linux | Builds from source with the packages listed above, no tray icon (the minimize button minimizes) |
| macOS | Builds from source, tray icon supported, not covered by CI |

## Current limitations

- Indexing uses the normal OS directory API, so a first scan of a large drive is not instant. Reading the NTFS MFT or USN journal is not implemented.
- The index is refreshed by rescanning. The app does not watch the filesystem for live changes.
- There is no global hotkey.
- Plugins are declarative `plugin.toml` files. There is no native plugin API yet.
- File icons are drawn by the app, not the operating system's shell icons.

## Roadmap

These are ideas for future work, not implemented features:

- [ ] Live filesystem watching
- [ ] A global hotkey to summon the window
- [ ] A native plugin API for plugins that hook into the search itself
- [ ] Operating system shell icons
- [ ] Faster cold scans on NTFS by reading the MFT and USN journal, which requires administrator rights

## Contributing

Issues and pull requests are welcome.

1. Open an issue describing the bug or idea.
2. Fork the repository and create a branch.
3. Run `cargo build --release` and check the change in the app.
4. Open a pull request that explains what changed and why.

Plugins are the easiest way to contribute: share a folder with a `plugin.toml` and a short description.

<details>
<summary><b>Working on the website</b></summary>
<br />

The project site lives in [`website`](website) and is separate from the app:

```bash
cd website
npm install
npm run dev
npm run build
```

The built site is in `website/dist`. The workflow in `.github/workflows/pages.yml` deploys it to GitHub Pages when Pages is set to use GitHub Actions in the repository settings.

</details>

## Support the project

SearchAnything is an independent, source-available project built with Rust. If you find it useful and want to support its continued development, consider buying me a coffee on Ko-fi. Support is entirely optional, and every feature is free for everyone. Nothing is locked behind a donation.

<!-- Add your Ko-fi link here when you have one:
[![Buy me a coffee](https://img.shields.io/badge/Ko--fi-Buy%20me%20a%20coffee-ff5e5b?style=for-the-badge&logo=ko-fi&logoColor=white)](https://ko-fi.com/yourname)
-->

## License

PolyForm Noncommercial License 1.0.0. See [LICENSE](LICENSE). Copyright (c) 2026 cybersecpwner.

<div align="center">
<sub>Repository: <a href="https://github.com/CyberSecPwnerrr/SearchAnything">CyberSecPwnerrr/SearchAnything</a> · <a href="https://github.com/CyberSecPwnerrr/SearchAnything/releases">Releases</a> · <a href="#top">Back to top</a></sub>
</div>
