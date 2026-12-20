export const shippedPlugins = [
  {
    id: "web-search",
    name: "Web Search",
    version: "1.0",
    author: "cybersecpwner",
    description: "Type a keyword and a space, then your query, e.g.  g rust egui   or   yt lofi mix",
    counts: { actions: 0, providers: 5, filters: 0, themes: 0 },
    providers: [
      { keyword: "g", name: "Google", url: "https://www.google.com/search?q={query}" },
      { keyword: "ddg", name: "DuckDuckGo", url: "https://duckduckgo.com/?q={query}" },
      { keyword: "yt", name: "YouTube", url: "https://www.youtube.com/results?search_query={query}" },
      { keyword: "gh", name: "GitHub", url: "https://github.com/search?q={query}" },
      { keyword: "so", name: "Stack Overflow", url: "https://stackoverflow.com/search?q={query}" }
    ]
  },
  {
    id: "dev-tools",
    name: "Dev Tools",
    version: "1.0",
    author: "cybersecpwner",
    description: "Right-click actions for developers: open in VS Code, open a terminal here.",
    counts: { actions: 4, providers: 0, filters: 0, themes: 0 },
    actions: [
      { name: "Open in VS Code", appliesTo: "any", run: (p) => `code "${p}"` },
      { name: "Open terminal here (Windows Terminal)", appliesTo: "file", run: (p) => `wt -d "${p.slice(0, p.lastIndexOf("\\"))}"` },
      { name: "Open terminal in this folder (Windows Terminal)", appliesTo: "folder", run: (p) => `wt -d "${p}"` },
      { name: "View on GitHub search", appliesTo: "file", extensions: ["rs", "py", "js", "ts", "go", "c", "cpp", "java"], run: (p) => `https://github.com/search?q=${encodeURIComponent(p.slice(p.lastIndexOf("\\") + 1))}` }
    ]
  },
  {
    id: "quick-filters",
    name: "Quick Filters",
    version: "1.0",
    author: "cybersecpwner",
    description: "One-click query presets in the filter menu.",
    counts: { actions: 0, providers: 0, filters: 6, themes: 0 },
    filters: [
      { name: "Screenshots", query: "screenshot ext:png;jpg" },
      { name: "Installers", query: "setup ext:exe;msi" },
      { name: "Source code", query: "ext:rs;py;js;ts;go;c;cpp" },
      { name: "Videos", query: "ext:mp4;mkv;avi;mov" },
      { name: "Archives", query: "ext:zip;rar;7z" },
      { name: "Hacking notes", query: "ext:md;txt pentest" }
    ]
  },
  {
    id: "neon-themes",
    name: "Neon Themes",
    version: "1.0",
    author: "cybersecpwner",
    description: "Extra colour themes. Only name, bg and accent are required - the rest is derived.",
    counts: { actions: 0, providers: 0, filters: 0, themes: 3 }
  }
];

export const pluginExamples = {
  actions: {
    file: "dev-tools/plugin.toml",
    body: `name        = "Dev Tools"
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
extensions = ["rs", "py", "js", "ts", "go"]`,
    note: "Adds entries to the right-click menu of a result. Run a program with arguments, or open a URL. Placeholders: {path} {dir} {name} {stem} {ext}."
  },
  providers: {
    file: "web-search/plugin.toml",
    body: `name = "Web Search"

[[provider]]
name    = "Google"
keyword = "g"
url     = "https://www.google.com/search?q={query}"

[[provider]]
name    = "YouTube"
keyword = "yt"
url     = "https://www.youtube.com/results?search_query={query}"`,
    note: "Type the keyword, a space and a query. The file search is replaced by an open-in-browser result, and the query is URL-encoded for you."
  },
  filters: {
    file: "quick-filters/plugin.toml",
    body: `name = "Quick Filters"

[[filter]]
name  = "Screenshots"
query = "screenshot ext:png;jpg"

[[filter]]
name  = "Source code"
query = "ext:rs;py;js;ts;go;c;cpp"`,
    note: "Saved queries shown as chips at the bottom of the filter dropdown. They use the same query syntax you type in the search bar."
  },
  themes: {
    file: "neon-themes/plugin.toml",
    body: `name = "Neon Themes"

[[theme]]
name   = "Hacker Terminal"
dark   = true
bg     = "#000000"
accent = "#39ff14"
text   = "#b6ffb0"`,
    note: "Only name, bg and accent are required. Panel, elevated, hover, border, accent2 and sub colours are derived when you leave them out."
  }
};
