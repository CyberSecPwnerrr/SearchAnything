import { useEffect, useRef, useState } from "react";
import { site } from "../config.js";

const Toggle = ({ on, label, set }) => (
  <button type="button" role="switch" aria-checked={on} aria-label={label} className={`win-toggle ${on ? "is-on" : ""}`} onClick={() => set(!on)}>
    <i />
  </button>
);

export default function SettingsPage({ groups, skin, chooseSkin, excluded, setExcluded, behavior, setBehavior, count, say }) {
  const [input, setInput] = useState("");
  const [update, setUpdate] = useState("idle");
  const timer = useRef(0);

  useEffect(() => () => window.clearTimeout(timer.current), []);

  const check = () => {
    setUpdate("checking");
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(() => setUpdate("latest"), 900);
  };

  const add = () => {
    const v = input.trim();
    if (!v || excluded.some((e) => e.toLowerCase() === v.toLowerCase())) return;
    setExcluded([...excluded, v]);
    setInput("");
  };

  const updateText = { idle: "Not checked yet", checking: "Checking GitHub...", latest: "You are on the latest version" }[update];

  return (
    <div className="win-page">
      <h3>Settings &amp; themes</h3>
      <p className="win-sub">Make SearchAnything yours.</p>

      <div className="win-card">
        <strong>Theme</strong>
        <p>Pick a theme. It splashes in from where you click.</p>
        {groups.map(([label, list]) => (
          <div key={label}>
            <h4 className="win-group">{label}</h4>
            <div className="win-skins">
              {list.map((s) => (
                <button type="button" key={s.name} className={`win-skin ${s.name === skin.name ? "is-on" : ""}`} style={{ background: s.bg, borderColor: s.name === skin.name ? s.accent : s.border }} onClick={(ev) => chooseSkin(s.name, ev)} aria-pressed={s.name === skin.name}>
                  <span style={{ background: s.panel }}>
                    <b style={{ background: s.elevated }} />
                    <i style={{ background: s.accent2 }} />
                    <i style={{ background: s.accent }} />
                  </span>
                  <em style={{ color: s.text }}>{s.name}</em>
                </button>
              ))}
            </div>
          </div>
        ))}
        <p>Custom themes are plain CSS-style files in the themes folder.</p>
        <div className="win-btnrow">
          <button type="button" onClick={() => say("In the app this opens the themes folder")}>Open themes folder</button>
          <button type="button" onClick={() => say("Themes reloaded")}>Reload themes</button>
        </div>
      </div>

      <div className="win-card">
        <strong>Excluded folders</strong>
        <p>These folders (and everything inside) are never indexed. You can also right-click any result.</p>
        {excluded.length === 0 && <small>Nothing excluded yet.</small>}
        {excluded.map((e) => (
          <div className="win-setting" key={e}>
            <code>{e}</code>
            <button type="button" className="win-mini" onClick={() => setExcluded(excluded.filter((x) => x !== e))}>Remove</button>
          </div>
        ))}
        <div className="win-add">
          <input type="text" value={input} onChange={(e) => setInput(e.target.value)} onKeyDown={(e) => e.key === "Enter" && add()} placeholder="Paste a folder path, e.g. D:\Games" aria-label="Folder to exclude" spellCheck={false} />
          <button type="button" className="win-mini" onClick={add}>Exclude</button>
        </div>
      </div>

      <div className="win-card">
        <strong>Behavior</strong>
        {[
          ["Close button minimizes to tray", "Keep SearchAnything running in the background", "closeToTray"],
          ["Animations", "Startup splash, close / tray effects and the theme splash", "animations"]
        ].map(([t, s, k]) => (
          <div className="win-setting" key={k}>
            <div><span>{t}</span><small>{s}</small></div>
            <Toggle on={behavior[k]} label={t} set={(v) => setBehavior((b) => ({ ...b, [k]: v }))} />
          </div>
        ))}
      </div>

      <div className="win-card">
        <strong>Index</strong>
        <p>{count} items indexed in this demo. In the app this shows your real totals and cache location.</p>
        <div className="win-btnrow">
          <button type="button" onClick={() => say("Rescanning drives...")}>Rescan now</button>
          <button type="button" onClick={() => say("Cache cleared")}>Clear index cache</button>
        </div>
      </div>

      <div className="win-card">
        <strong>Updates</strong>
        <p>Installed version {site.version}</p>
        <small className={update === "latest" ? "ok" : "acc"}>{updateText}</small>
        <div className="win-btnrow">
          {update !== "checking" && <button type="button" onClick={check}>Check for updates</button>}
          <button type="button" onClick={() => say("In the app this opens the GitHub release page")}>View release</button>
        </div>
        <div className="win-setting">
          <div><span>Check for updates automatically</span><small>Looks at the GitHub releases when the app starts and downloads new versions</small></div>
          <Toggle on={behavior.autoUpdate} label="Check for updates automatically" set={(v) => setBehavior((b) => ({ ...b, autoUpdate: v }))} />
        </div>
      </div>

      <div className="win-card">
        <strong>Installation</strong>
        <p>Running portable from C:\Users\you\Downloads</p>
        <div className="win-btnrow">
          <button type="button" className="win-primary" onClick={() => say("In the app this installs to Program Files and adds shortcuts")}>Install to Program Files</button>
        </div>
      </div>

      <div className="win-card">
        <strong>About</strong>
        <p>SearchAnything v{site.version} - made by cybersecpwner</p>
        <div className="win-btnrow">
          <a className="win-linkbtn" href={site.repo} target="_blank" rel="noreferrer">Open GitHub repository</a>
        </div>
      </div>
    </div>
  );
}
