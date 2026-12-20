# Writing SearchAnything plugins

A plugin is a **folder with a `plugin.toml`** - no compiling, no Rust required.

```
plugins/
  my-plugin/
    plugin.toml
```

SearchAnything looks for a `plugins` folder in these places (all are loaded):

1. next to `SearchAnything.exe`
2. the current working directory
3. `%APPDATA%\SearchAnything\plugins` (Linux/macOS: `~/.config/SearchAnything/plugins`)

Open the **Plugins** page in the app and press **Reload plugins** after editing.
Each plugin can be switched on/off there. A broken manifest shows an error on that page instead of crashing the app.

## Manifest

```toml
name        = "My Plugin"      # shown in the Plugins page
version     = "1.0"
author      = "you"
description = "What it does"
```

A plugin can contain any mix of the four sections below.

### `[[action]]` - right-click commands

Adds an entry to the right-click menu of search results.

```toml
[[action]]
name       = "Open in VS Code"
program    = "code"                 # program to run (no shell involved)
args       = ["{path}"]             # arguments
applies_to = "any"                  # "any" (default) | "file" | "folder"
extensions = ["rs", "toml"]         # optional: only for these extensions
```

Or open a URL instead of running a program:

```toml
[[action]]
name = "Look up on GitHub"
url  = "https://github.com/search?q={name}"
```

Placeholders (available in `program`, `args` and `url`):

| Placeholder | Example value |
|---|---|
| `{path}` | `C:\Projects\app\main.rs` |
| `{dir}`  | `C:\Projects\app` |
| `{name}` | `main.rs` |
| `{stem}` | `main` |
| `{ext}`  | `rs` |

### `[[provider]]` - keyword search providers

Type `keyword`, a space, then your query. The file search is replaced by an "open in browser" result.

```toml
[[provider]]
name    = "YouTube"
keyword = "yt"
url     = "https://www.youtube.com/results?search_query={query}"
```

Now `yt lofi mix` + `Enter` opens the search. `{query}` is URL-encoded automatically.

### `[[filter]]` - query presets

Shown as chips at the bottom of the filter dropdown.

```toml
[[filter]]
name  = "Screenshots"
query = "screenshot ext:png;jpg"
```

### `[[theme]]` - colour themes

Only `name`, `bg` and `accent` are required; missing colours are derived automatically.

```toml
[[theme]]
name     = "Hacker Terminal"
dark     = true            # false for light themes
bg       = "#000000"
accent   = "#39ff14"
text     = "#b6ffb0"
# optional: panel, elevated, hover, border, accent2, sub
```

The theme appears in **Settings & themes** with the colour splash animation like the built-in ones.

## Query syntax (for filter presets)

| Syntax | Meaning |
|---|---|
| `foo bar` | names containing both words |
| `"exact phrase"` | phrase with spaces |
| `ext:png;jpg` | only these extensions |
| `file:` / `folder:` | only files / only folders |
| `src\main` | path match (any term containing `\` or `/`) |

## Sharing a plugin

Zip the folder and share it. To install, unzip into the `plugins` folder and press **Reload plugins**.
Plugins can start programs on your PC, so only install plugins you trust.

## Roadmap

A native API (Rust dynamic libraries / WASM) for plugins that need to hook into the search itself is planned.
