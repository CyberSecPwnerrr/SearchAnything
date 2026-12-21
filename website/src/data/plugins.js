export const shippedPlugins = [
  {
    id: "example",
    name: "Example",
    version: "1.0",
    author: "cybersecpwner",
    description: "A starter plugin showing every feature: right-click actions, search keywords, filter presets and a theme. Copy this folder to make your own.",
    counts: { actions: 3, providers: 4, filters: 5, themes: 1 },
    providers: [
      { keyword: "g", name: "Google", url: "https://www.google.com/search?q={query}" },
      { keyword: "yt", name: "YouTube", url: "https://www.youtube.com/results?search_query={query}" },
      { keyword: "gh", name: "GitHub", url: "https://github.com/search?q={query}" },
      { keyword: "so", name: "Stack Overflow", url: "https://stackoverflow.com/search?q={query}" }
    ],
    actions: [
      { name: "Open in VS Code", appliesTo: "any", run: (p) => `code "${p}"` },
      { name: "Open terminal in this folder", appliesTo: "folder", run: (p) => `wt -d "${p}"` },
      { name: "Search this file name on GitHub", appliesTo: "file", extensions: ["rs", "py", "js", "ts", "go", "c", "cpp", "java"], run: (p) => `https://github.com/search?q=${encodeURIComponent(p.slice(p.lastIndexOf("\\") + 1))}` }
    ],
    filters: [
      { name: "Screenshots", query: "screenshot ext:png;jpg" },
      { name: "Installers", query: "setup ext:exe;msi" },
      { name: "Source code", query: "ext:rs;py;js;ts;go;c;cpp" },
      { name: "Videos", query: "ext:mp4;mkv;avi;mov" },
      { name: "Archives", query: "ext:zip;rar;7z" }
    ]
  },
  {
    id: "cleaner",
    name: "AnythingCleaner",
    version: "1.0",
    author: "cybersecpwner",
    description: "Detects your Windows version and cleans prefetch, caches, temp files, logs and more. Pick a preset or tick exactly what you want.",
    counts: { actions: 0, providers: 0, filters: 0, themes: 0 },
    tool: true
  }
];

export const pluginExamples = {
  actions: {
    file: "Example/plugin.toml",
    body: `name        = "Example"
version     = "1.0"
author      = "cybersecpwner"
description = "A starter plugin."

[[action]]
name    = "Open in VS Code"
program = "code"
args    = ["{path}"]

[[action]]
name       = "Open terminal in this folder"
program    = "wt"
args       = ["-d", "{path}"]
applies_to = "folder"

[[action]]
name       = "Search this file name on GitHub"
url        = "https://github.com/search?q={name}"
applies_to = "file"
extensions = ["rs", "py", "js", "ts", "go"]`,
    note: "Adds entries to the right-click menu of a result. Run a program with arguments, or open a URL. Placeholders: {path} {dir} {name} {stem} {ext}."
  },
  providers: {
    file: "Example/plugin.toml",
    body: `[[provider]]
name    = "Google"
keyword = "g"
url     = "https://www.google.com/search?q={query}"

[[provider]]
name    = "YouTube"
keyword = "yt"
url     = "https://www.youtube.com/results?search_query={query}"

[[provider]]
name    = "Stack Overflow"
keyword = "so"
url     = "https://stackoverflow.com/search?q={query}"`,
    note: "Type the keyword, a space and a query, for example g rust egui. The file search is replaced by an open-in-browser result, and the query is URL-encoded for you."
  },
  filters: {
    file: "Example/plugin.toml",
    body: `[[filter]]
name  = "Screenshots"
query = "screenshot ext:png;jpg"

[[filter]]
name  = "Installers"
query = "setup ext:exe;msi"

[[filter]]
name  = "Source code"
query = "ext:rs;py;js;ts;go;c;cpp"`,
    note: "Saved queries shown as chips at the bottom of the filter dropdown. They use the same query syntax you type in the search bar."
  },
  themes: {
    file: "themes/neon-pink.css",
    body: `@theme "Neon Pink" {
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
}`,
    note: "Themes are plain CSS-style files. Only --background and --accent are required, everything else is derived. A plugin can also add a theme with a [[theme]] section."
  },
  tools: {
    file: "AnythingCleaner/plugin.toml",
    body: `[tool]
name        = "AnythingCleaner"
description = "Scan, then clean."

[[tool.preset]]
name  = "Safe"
tasks = ["temp", "thumbs", "crash", "dns"]

[[tool.task]]
id          = "temp"
name        = "Temporary files"
description = "User and Windows temp folders"
group       = "System"
paths       = ['%TEMP%', '%WINDIR%\\Temp']

[[tool.task]]
id    = "dns"
name  = "DNS cache"
group = "System"
[[tool.task.command]]
program = "ipconfig"
args    = ["/flushdns"]`,
    note: "A plugin with a [tool] section gets its own page in the sidebar with presets, checkboxes, a scan step and a clean step. AnythingCleaner is built this way."
  }
};
