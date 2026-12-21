# Custom themes

Themes are plain CSS-style files. Drop a `.css` file into a `themes` folder and press **Reload themes** in **Settings & themes**.

Folders that are scanned:

1. `themes` next to `SearchAnything.exe`
2. `themes` in the current working directory
3. `%APPDATA%\SearchAnything\themes`

## Example

```css
@theme "Neon Pink" {
    mode: dark;
    --background: #0b0610;
    --panel: #130a1b;
    --elevated: #1d1029;
    --hover: #291639;
    --border: #3a1d52;
    --accent: #ff2d95;
    --accent-2: #a855f7;
    --text: #fdeaff;
    --muted: #b48ac8;
}
```

A file may hold several `@theme` blocks, and `/* comments */` are allowed.

## Variables

| Variable | Aliases | Used for |
|---|---|---|
| `mode` | `scheme`, `color-scheme` | `dark` (default) or `light` |
| `--background` | `bg` | window background |
| `--panel` | `surface`, `card` | cards and panels |
| `--elevated` | `surface-2` | inputs and raised areas |
| `--hover` | | hover state |
| `--border` | `outline` | borders |
| `--accent` | `primary` | main highlight colour |
| `--accent-2` | `accent2`, `secondary` | second highlight colour |
| `--text` | `foreground`, `fg` | text |
| `--muted` | `sub` | secondary text |

Only `--background` and `--accent` are required. Everything else is derived from them when missing.

Colours can be written as `#rrggbb`, `#rgb` or `rgb(r, g, b)`.
