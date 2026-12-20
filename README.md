<div align="center">

# 🔍 SearchAnything

**A blazing-fast, modern file searcher written in Rust.**
Type and results appear instantly across every drive - with filters, themes, animations and plugins.

*Made by **cybersecpwner***

</div>

---

## ✨ Features

| | |
|---|---|
| ⚡ **Instant search** | Parallel in-memory index, SIMD substring search on all cores, and **incremental narrowing** while you type. The time of every search is shown live in the search bar. |
| 💾 **Instant startup** | The index is cached on disk and loaded in milliseconds; a background rescan swaps in fresh data without interrupting you. |
| 🗂 **Real icons** | Drawn folder icons and per-type file icons (documents, images, audio, video, archives, code, apps). |
| 🎚 **Filter dropdown** | Animated drop-down with checkboxes: file types, date modified (presets or custom range), size, sort order, case / path / regex. Active filters show as removable chips. |
| 🎨 **Themes** | 7 built-in themes plus plugin themes. Changing a theme **splashes** the new colour out from where you clicked. |
| 🧩 **Plugins** | Add right-click actions, keyword search providers (`g rust egui`), filter presets and themes with a simple `plugin.toml` - no coding needed. |
| 🪟 **Polished window** | Custom borderless window, typed-logo startup splash, CRT-style close animation, shrink-to-tray animation. |
| 🧠 **Smart ranking** | Exact name → name without extension → prefix → word start → substring. |

## 🚀 Build & run

Install Rust from <https://rustup.rs>, then:

```bash
git clone https://github.com/<you>/SearchAnything
cd SearchAnything
cargo run --release
```

**Windows shortcut:** double-click `build.bat` - it builds everything and puts `SearchAnything.exe` + `plugins/` into `dist/`.

Linux needs: `sudo apt install libxkbcommon-dev libwayland-dev libx11-dev libgl1-mesa-dev`.
GitHub Actions (`.github/workflows/build.yml`) builds a Windows artifact on every push.

## ⌨️ Keys

| Key | Action |
|---|---|
| `↑ ↓ PgUp PgDn` | Move selection |
| `Enter` / double-click | Open |
| `Ctrl+Enter` | Reveal in file manager |
| `Ctrl+Shift+C` | Copy full path |
| `Ctrl+F` | Filter dropdown |
| `Ctrl+T` | Next theme |
| `F5` | Rescan drives |
| `Esc` | Close menu → clear query → minimize to tray |

## 🔎 Query syntax

| Syntax | Meaning |
|---|---|
| `foo bar` | names containing both words |
| `"exact phrase"` | phrase with spaces |
| `ext:png;jpg` | only these extensions |
| `file:` / `folder:` | only files / only folders |
| `projects\src` | path match |
| `.*` button | regular expression |

## 🧩 Plugins

Drop a folder with a `plugin.toml` into `plugins/`:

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
```

Four examples ship in [`plugins/`](plugins). Full guide: **[docs/PLUGINS.md](docs/PLUGINS.md)**.

## 🗺 Project layout

```
src/
  main.rs        entry point / window options
  app.rs         app state, search worker, filters, phases (splash/close/tray)
  index.rs       parallel indexer, metadata, on-disk cache
  search.rs      parallel search, ranking, filters, incremental narrowing
  plugins.rs     plugin loader (plugin.toml) and runners
  theme.rs       built-in + plugin themes
  settings.rs    persistent settings (%APPDATA%\SearchAnything)
  icons.rs       vector file/folder/UI icons
  widgets.rs     custom widgets and helpers
  ui_chrome.rs   sidebar, top bar, splash, theme splash
  ui_search.rs   search bar, dashboard, results, filter dropdown
  ui_pages.rs    plugins + settings pages
  tray.rs        system tray (Windows/macOS)
plugins/         example plugins
docs/PLUGINS.md  plugin guide
```

## 📌 Notes

- Indexing uses the normal OS directory API (no admin rights). For "Everything"-style sub-second cold scans on NTFS, the next step is reading the MFT / USN journal (needs admin).
- System tray works on Windows and macOS; on Linux the minimize button just minimizes.
- Planned: live file-system watching, global hotkey, native plugin API, real shell icons.

## 📄 License

PolyForm Noncommercial License 1.0.0 - see [LICENSE](LICENSE).
