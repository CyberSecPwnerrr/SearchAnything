import { useState } from "react";
import { site } from "../config.js";
import { pluginExamples } from "../data/plugins.js";
import Reveal from "./Reveal.jsx";
import SectionHead from "./SectionHead.jsx";
import { External } from "./Glyphs.jsx";

const kinds = [
  ["actions", "Right-click actions"],
  ["providers", "Web search providers"],
  ["filters", "Filter presets"],
  ["themes", "Themes"],
  ["tools", "Tools"]
];

const tokenRe = /(\[\[?[a-z]+\]?\])|("[^"]*")|(\b(?:true|false)\b)|(^[a-z_0-9]+)(?=\s*=)/gm;

const colorize = (src) => {
  const out = [];
  let last = 0;
  let m;
  tokenRe.lastIndex = 0;
  while ((m = tokenRe.exec(src))) {
    if (m.index > last) out.push(src.slice(last, m.index));
    const cls = m[1] ? "t-table" : m[2] ? "t-str" : m[3] ? "t-bool" : "t-key";
    out.push(<span className={cls} key={m.index}>{m[0]}</span>);
    last = m.index + m[0].length;
  }
  if (last < src.length) out.push(src.slice(last));
  return out;
};

export default function PluginSystem() {
  const [kind, setKind] = useState("actions");
  const ex = pluginExamples[kind];
  return (
    <section className="section" id="plugins" aria-labelledby="plugins-title">
      <div className="wrap plug">
        <div>
          <SectionHead id="plugins-title" kicker="Plugins" title="Extend it with a text file">
            A plugin is a folder with a <code>plugin.toml</code>. There is nothing to compile and no Rust required. Drop it into the <code>plugins</code> folder and press Reload plugins. Themes are even simpler: a CSS-style file in the <code>themes</code> folder.
          </SectionHead>
          <Reveal>
            <ul className="plug-list">
              <li><b>Five building blocks.</b> Right-click actions, keyword search providers, filter presets, colour themes and whole tool pages, in any mix.</li>
              <li><b>Safe by default.</b> A broken manifest shows an error on the Plugins page instead of crashing the app, and each plugin has an on/off switch.</li>
              <li><b>Two plugins and four theme files ship with the app.</b> Example and AnythingCleaner, plus Neon Pink, Hacker Terminal, Solar Gold and Paper Light. They are created in your config folder on first start.</li>
              <li><b>Trust matters.</b> Plugins can start programs on your PC, so only install plugins you trust.</li>
            </ul>
            <a className="link-arrow" href={site.pluginDocs} target="_blank" rel="noreferrer">
              Read the plugin guide <External width={16} height={16} />
            </a>
            <a className="link-arrow link-second" href={site.themeDocs} target="_blank" rel="noreferrer">
              Read the theme guide <External width={16} height={16} />
            </a>
          </Reveal>
        </div>
        <Reveal className="plug-code" delay={120}>
          <div className="tabs tabs-sm" role="tablist" aria-label="Plugin types">
            {kinds.map(([id, label]) => (
              <button key={id} type="button" role="tab" id={`pt-${id}`} aria-selected={kind === id} aria-controls="plug-panel" className={kind === id ? "is-on" : ""} onClick={() => setKind(id)}>
                {label}
              </button>
            ))}
          </div>
          <div className="code" id="plug-panel" role="tabpanel" aria-labelledby={`pt-${kind}`}>
            <div className="code-bar"><i /><i /><i /><span>plugins/{ex.file} (excerpt)</span></div>
            <pre tabIndex={0}><code>{colorize(ex.body)}</code></pre>
          </div>
          <p className="code-note">{ex.note}</p>
        </Reveal>
      </div>
    </section>
  );
}
