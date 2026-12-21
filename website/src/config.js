const repo = "https://github.com/CyberSecPwnerrr/SearchAnything";

export const site = {
  name: "SearchAnything",
  author: "cybersecpwner",
  version: "1.2.0",
  repo,
  releases: `${repo}/releases`,
  latest: `${repo}/releases/latest`,
  actions: `${repo}/actions`,
  sourceZip: `${repo}/archive/HEAD.zip`,
  license: `${repo}/blob/HEAD/LICENSE`,
  licenseText: "https://polyformproject.org/licenses/noncommercial/1.0.0",
  pluginDocs: `${repo}/blob/HEAD/docs/PLUGINS.md`,
  themeDocs: `${repo}/blob/HEAD/docs/THEMES.md`,
  stars: `${repo}/stargazers`,
  issues: `${repo}/issues`,
  profile: "https://github.com/CyberSecPwnerrr",
  rustup: "https://rustup.rs",
  kofiUrl: import.meta.env.VITE_KOFI_URL || ""
};
