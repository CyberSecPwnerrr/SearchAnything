import { shippedPlugins } from "../data/plugins.js";

export default function PluginsPage({ enabled, setEnabled, say }) {
  return (
    <div className="win-page">
      <h3>Plugins</h3>
      <p className="win-sub">Extend SearchAnything with actions, search providers, filter presets, themes and tools.</p>
      <div className="win-btnrow">
        <button type="button" onClick={() => say("In the app this opens the plugins folder")}>Open plugins folder</button>
        <button type="button" onClick={() => say("Plugins reloaded")}>Reload plugins</button>
      </div>
      {shippedPlugins.map((p) => (
        <div className="win-card win-plugin" key={p.id}>
          <div>
            <div className="win-plugin-title"><strong>{p.name}</strong><span>v{p.version}</span></div>
            <em>by {p.author}</em>
            <p>{p.description}</p>
            <small>{p.counts.actions} actions  ·  {p.counts.providers} providers  ·  {p.counts.filters} filters  ·  {p.counts.themes} themes{p.tool ? "  ·  1 tool" : ""}</small>
            {p.providers && <small className="acc">Keywords: {p.providers.map((x) => `${x.keyword} → ${x.name}`).join(", ")}</small>}
          </div>
          <button type="button" role="switch" aria-checked={enabled[p.id]} aria-label={`${p.name} enabled`} className={`win-toggle ${enabled[p.id] ? "is-on" : ""}`} onClick={() => setEnabled((v) => ({ ...v, [p.id]: !v[p.id] }))}>
            <i />
          </button>
        </div>
      ))}
      <div className="win-card">
        <strong>Build your own</strong>
        <p>A plugin is just a folder with a plugin.toml. No compiling needed. Use the Example plugin as a starting point, or read docs/PLUGINS.md.</p>
      </div>
    </div>
  );
}
