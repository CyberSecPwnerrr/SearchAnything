# Writing SearchAnything plugins

A plugin is a **folder with a `plugin.toml`**. No compiling and no Rust needed.

```
plugins/
  my-plugin/
    plugin.toml
```

SearchAnything loads plugins from all of these places:

1. a `plugins` folder next to `SearchAnything.exe`
2. a `plugins` folder in the current working directory
3. `%APPDATA%\SearchAnything\plugins`

Two plugins are created for you on first start: **Example** (a starter showing every feature) and **AnythingCleaner**.
Open the **Plugins** page and press **Reload plugins** after editing. Each plugin has an on/off switch. A broken manifest shows an error on that page instead of crashing the app.

## Manifest

```toml
name        = "My Plugin"
version     = "1.0"
author      = "you"
description = "What it does"
```

A plugin can contain any mix of the sections below.

## `[[action]]` - right-click commands

```toml
[[action]]
name       = "Open in VS Code"
program    = "code"
args       = ["{path}"]
applies_to = "any"
extensions = ["rs", "toml"]
```

`applies_to` is `any` (default), `file` or `folder`. `extensions` is optional. Instead of `program` you can set `url` to open a web address.

| Placeholder | Example |
|---|---|
| `{path}` | `C:\Projects\app\main.rs` |
| `{dir}`  | `C:\Projects\app` |
| `{name}` | `main.rs` |
| `{stem}` | `main` |
| `{ext}`  | `rs` |

## `[[provider]]` - keyword search

```toml
[[provider]]
name    = "YouTube"
keyword = "yt"
url     = "https://www.youtube.com/results?search_query={query}"
```

Typing `yt lofi mix` then `Enter` opens the search. `{query}` is URL-encoded for you.

## `[[filter]]` - query presets

```toml
[[filter]]
name  = "Screenshots"
query = "screenshot ext:png;jpg"
```

Shown as chips at the bottom of the filter dropdown.

## `[[theme]]` - colour themes

```toml
[[theme]]
name   = "Hacker Terminal"
dark   = true
bg     = "#000000"
accent = "#39ff14"
text   = "#b6ffb0"
```

Only `name`, `bg` and `accent` are required. Optional: `panel`, `elevated`, `hover`, `border`, `accent2`, `sub`.
You can also write themes as CSS files, see [THEMES.md](THEMES.md).

## `[tool]` - a cleaner page in the sidebar

A plugin with a `[tool]` section gets its own page with checkboxes, presets, a scan step and a clean step, including animations. **AnythingCleaner** is built this way.

```toml
[tool]
name        = "AnythingCleaner"
description = "Scan, then clean."

[[tool.preset]]
name  = "Safe"
tasks = ["temp", "thumbs"]

[[tool.task]]
id          = "temp"
name        = "Temporary files"
description = "User and Windows temp folders"
group       = "System"
admin       = false
min_build   = 0
max_build   = 0
paths       = ['%TEMP%', '%WINDIR%\Temp']

[[tool.task]]
id    = "dns"
name  = "DNS cache"
group = "System"
[[tool.task.command]]
program = "ipconfig"
args    = ["/flushdns"]
```

| Field | Meaning |
|---|---|
| `paths` | Folders or files to empty. Environment variables like `%TEMP%` work. `*` wildcards work in any part of the path, e.g. `...\Profiles\*\cache2`. |
| `command` | Programs to run after the paths are cleaned. |
| `admin` | `true` tasks are skipped when the app is not running as administrator. |
| `min_build` / `max_build` | Only show the task for Windows builds in this range. Windows 11 starts at build 22000. |

Safety rules built into the cleaner: only the **contents** of the listed folders are removed, the folders themselves stay, symbolic links are never followed, and paths such as drive roots, the user profile, Documents, Desktop, Downloads, Pictures, Videos, Music, OneDrive, Program Files and System32 are always refused.

## Query syntax (for filter presets)

| Syntax | Meaning |
|---|---|
| `foo bar` | names containing both words |
| `"exact phrase"` | phrase with spaces |
| `ext:png;jpg` | only these extensions |
| `file:` / `folder:` | only files / only folders |
| `src\main` | path match |

## Sharing a plugin

Zip the folder and share it. Plugins can start programs on your PC, so only install plugins you trust.
