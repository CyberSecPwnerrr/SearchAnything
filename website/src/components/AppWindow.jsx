import { useEffect, useMemo, useRef, useState } from "react";
import { categories, sampleIndex } from "../data/sample.js";
import { shippedPlugins } from "../data/plugins.js";
import { builtInSkins, pluginSkins, skinVars } from "../data/skins.js";
import { defaultQuery, displayTerms, fmtDate, fmtSize, highlight, run, timeParts } from "../lib/search.js";
import { usePrefersReducedMotion } from "../lib/hooks.js";
import FileIcon from "./FileIcon.jsx";
import Logo from "./Logo.jsx";
import { Bolt, Filter, Gear, Plug, Refresh, Search as SearchGlyph } from "./Glyphs.jsx";

const datePresets = [
  ["Any time", null],
  ["Today", 1],
  ["Past 7 days", 7],
  ["Past 30 days", 30],
  ["Past year", 365]
];

const MB = 1048576;
const sizePresets = [
  ["Any", null, null],
  ["Under 1 MB", null, MB],
  ["1 to 100 MB", MB, 100 * MB],
  ["100 MB to 1 GB", 100 * MB, 1024 * MB],
  ["Over 1 GB", 1024 * MB, null]
];

const sortOptions = [
  ["relevance", "Best match"],
  ["name", "Name"],
  ["size", "Largest first"],
  ["date", "Newest first"]
];

const parseDate = (s) => {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(s)) return null;
  const t = new Date(s + "T00:00:00").getTime();
  return Number.isNaN(t) ? null : t;
};

export default function AppWindow({
  initialQuery = "",
  initialPage = "search",
  initialFilters = false,
  page: pageProp,
  onPage,
  skinName: skinProp,
  onSkin,
  className = "",
  label = "SearchAnything application preview"
}) {
  const reduced = usePrefersReducedMotion();
  const [pageState, setPageState] = useState(initialPage);
  const [skinState, setSkinState] = useState("Obsidian");
  const [query, setQuery] = useState(initialQuery);
  const [filterOpen, setFilterOpen] = useState(initialFilters);
  const [types, setTypes] = useState([]);
  const [datePreset, setDatePreset] = useState(0);
  const [dateFrom, setDateFrom] = useState("");
  const [dateTo, setDateTo] = useState("");
  const [sizePreset, setSizePreset] = useState(0);
  const [matchCase, setMatchCase] = useState(false);
  const [pathMode, setPathMode] = useState(false);
  const [regex, setRegex] = useState(false);
  const [sort, setSort] = useState("relevance");
  const [selected, setSelected] = useState(0);
  const [menu, setMenu] = useState(null);
  const [toast, setToast] = useState("");
  const [enabled, setEnabled] = useState({ "web-search": true, "dev-tools": true, "quick-filters": true, "neon-themes": true });
  const [closeToTray, setCloseToTray] = useState(false);
  const [animations, setAnimations] = useState(true);
  const [splash, setSplash] = useState(null);
  const [scanTick, setScanTick] = useState(0);
  const frameRef = useRef(null);
  const inputRef = useRef(null);
  const toastTimer = useRef(0);

  const page = pageProp ?? pageState;
  const setPage = (p) => {
    setFilterOpen(false);
    setMenu(null);
    if (onPage) onPage(p);
    else setPageState(p);
  };

  const allSkins = useMemo(() => (enabled["neon-themes"] ? [...builtInSkins, ...pluginSkins] : builtInSkins), [enabled]);
  const skinName = skinProp ?? skinState;
  const skin = allSkins.find((s) => s.name === skinName) || builtInSkins[0];

  const chooseSkin = (name, ev) => {
    if (name === skin.name) return;
    const next = allSkins.find((s) => s.name === name);
    const apply = () => {
      if (onSkin) onSkin(name);
      else setSkinState(name);
    };
    const rect = frameRef.current?.getBoundingClientRect();
    if (!rect || reduced || !animations || !ev) {
      apply();
      return;
    }
    setSplash({ x: ev.clientX - rect.left, y: ev.clientY - rect.top, skin: next, key: Date.now() });
    window.setTimeout(apply, 380);
    window.setTimeout(() => setSplash(null), 460);
  };

  const q = useMemo(() => {
    const base = defaultQuery();
    const from = parseDate(dateFrom);
    const to = parseDate(dateTo);
    const now = Date.now();
    let minDays = datePresets[datePreset][1];
    let maxDays = null;
    if (from !== null || to !== null) {
      minDays = from !== null ? Math.max(0, (now - from) / 86400000) : null;
      maxDays = to !== null ? Math.max(0, (now - (to + 86400000)) / 86400000) : null;
    }
    return {
      ...base,
      text: query,
      types,
      matchCase,
      path: pathMode,
      regex,
      sort,
      minDays,
      maxDays,
      sizeMin: sizePresets[sizePreset][1],
      sizeMax: sizePresets[sizePreset][2]
    };
  }, [query, types, matchCase, pathMode, regex, sort, datePreset, dateFrom, dateTo, sizePreset]);

  const result = useMemo(() => run(sampleIndex, q), [q]);
  const shownMs = useRef(0);
  if (result.ms > 0) shownMs.current = result.ms;
  const terms = useMemo(() => displayTerms(query), [query]);

  const provider = useMemo(() => {
    if (!enabled["web-search"]) return null;
    const m = query.match(/^(\S+)\s+(.+)$/);
    if (!m) return null;
    const p = shippedPlugins[0].providers.find((x) => x.keyword === m[1].toLowerCase());
    return p ? { ...p, rest: m[2] } : null;
  }, [query, enabled]);

  useEffect(() => {
    setSelected(0);
  }, [query, types, datePreset, sizePreset, sort, matchCase, pathMode, regex, dateFrom, dateTo]);

  useEffect(() => {
    const id = window.setInterval(() => setScanTick((t) => t + 1), 1000);
    return () => window.clearInterval(id);
  }, []);

  useEffect(() => {
    if (!menu) return undefined;
    const off = () => setMenu(null);
    window.addEventListener("pointerdown", off);
    window.addEventListener("keydown", off);
    return () => {
      window.removeEventListener("pointerdown", off);
      window.removeEventListener("keydown", off);
    };
  }, [menu]);

  const say = (t) => {
    setToast(t);
    window.clearTimeout(toastTimer.current);
    toastTimer.current = window.setTimeout(() => setToast(""), 2600);
  };

  const chips = [];
  types.forEach((t) => chips.push([t, () => setTypes((v) => v.filter((x) => x !== t))]));
  if (dateFrom || dateTo) chips.push([`${dateFrom || "..."} - ${dateTo || "..."}`, () => { setDateFrom(""); setDateTo(""); }]);
  else if (datePreset) chips.push([datePresets[datePreset][0], () => setDatePreset(0)]);
  if (sizePreset) chips.push([sizePresets[sizePreset][0], () => setSizePreset(0)]);
  if (matchCase) chips.push(["Match case", () => setMatchCase(false)]);
  if (pathMode) chips.push(["Match path", () => setPathMode(false)]);
  if (regex) chips.push(["Regex", () => setRegex(false)]);

  const resetAll = () => {
    setTypes([]);
    setDatePreset(0);
    setDateFrom("");
    setDateTo("");
    setSizePreset(0);
    setMatchCase(false);
    setPathMode(false);
    setRegex(false);
    setSort("relevance");
  };

  const onKey = (ev) => {
    const n = result.hits.length;
    if (ev.key === "ArrowDown" && n) {
      ev.preventDefault();
      setSelected((s) => Math.min(n - 1, s + 1));
    } else if (ev.key === "ArrowUp" && n) {
      ev.preventDefault();
      setSelected((s) => Math.max(0, s - 1));
    } else if (ev.key === "Escape") {
      if (menu) setMenu(null);
      else if (filterOpen) setFilterOpen(false);
      else if (query) setQuery("");
    } else if (ev.key === "Enter" && provider) {
      say(`In the app this opens ${provider.url.replace("{query}", encodeURIComponent(provider.rest))}`);
    } else if (ev.key === "Enter" && result.hits[selected]) {
      say(`In the app this opens ${result.hits[selected].dir}\\${result.hits[selected].name}`);
    } else if ((ev.ctrlKey || ev.metaKey) && ev.key.toLowerCase() === "f") {
      ev.preventDefault();
      setFilterOpen((v) => !v);
    }
  };

  const actionsFor = (hit) => {
    if (!enabled["dev-tools"]) return [];
    const isDir = hit.cat === "Folders";
    const ext = hit.lc.includes(".") ? hit.lc.slice(hit.lc.lastIndexOf(".") + 1) : "";
    return shippedPlugins[1].actions.filter((a) => {
      if (a.appliesTo === "file" && isDir) return false;
      if (a.appliesTo === "folder" && !isDir) return false;
      if (a.extensions && !a.extensions.includes(ext)) return false;
      return true;
    });
  };

  const openMenu = (ev, hit, idx) => {
    ev.preventDefault();
    const rect = frameRef.current.getBoundingClientRect();
    setSelected(idx);
    setMenu({
      x: Math.min(ev.clientX - rect.left, rect.width - 280),
      y: Math.min(ev.clientY - rect.top, rect.height - 260),
      hit
    });
  };

  const presets = enabled["quick-filters"] ? shippedPlugins[2].filters : [];
  const nPlugins = shippedPlugins.filter((p) => enabled[p.id]).length;
  const dirCount = new Set(sampleIndex.map((e) => e.dir)).size;
  const [msNum, msUnit] = timeParts(shownMs.current);
  const scanning = scanTick % 12 === 11;

  const titles = { search: "Search", plugins: "Plugins", settings: "Settings & themes" };

  return (
    <div className={`win ${className}`} style={skinVars(skin)} ref={frameRef} role="group" aria-label={label}>
      <aside className="win-side" aria-label="Application navigation">
        <div className="win-brand">
          <Logo size={26} color="var(--w-accent)" />
          <div className="win-brand-text">
            <strong>SearchAnything</strong>
            <span>by cybersecpwner</span>
          </div>
        </div>
        <nav className="win-nav">
          {[
            ["search", "Search", SearchGlyph],
            ["plugins", "Plugins", Plug],
            ["settings", "Settings", Gear]
          ].map(([id, text, Icon]) => (
            <button key={id} type="button" className={`win-nav-btn ${page === id ? "is-on" : ""}`} onClick={() => setPage(id)} aria-current={page === id ? "page" : undefined}>
              <Icon width={18} height={18} />
              <span>{text}</span>
              {id === "plugins" && nPlugins > 0 && <em>{nPlugins}</em>}
            </button>
          ))}
        </nav>
        <div className="win-status">
          <div className="win-user">
            <i>C</i>
            <div>
              <strong>cybersecpwner</strong>
              <span>SearchAnything v1.1</span>
            </div>
          </div>
          <div className="win-index">
            <b className={scanning ? "is-scan" : ""} />
            <span>{scanning ? "Indexing" : `${sampleIndex.length} indexed`}</span>
          </div>
        </div>
      </aside>

      <section className="win-main">
        <header className="win-top">
          <span>{titles[page]}</span>
          <div className="win-ctrl" aria-hidden="true">
            <i /><i /><i className="x" />
          </div>
        </header>

        {page === "search" && (
          <div className="win-search-page">
            <div className="win-bar">
              <SearchGlyph width={22} height={22} className="win-bar-icon" />
              <input
                ref={inputRef}
                type="text"
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                onKeyDown={onKey}
                placeholder="Search files and folders..."
                aria-label="Search the demo index"
                spellCheck={false}
                autoComplete="off"
              />
              {result.hits.length > 0 && <span className="win-count">{result.hits.length} results</span>}
              {result.ms > 0 && !provider && query && (
                <span className="win-time" title="How long the last search took">
                  <Bolt width={14} height={14} />
                  {msNum} {msUnit}
                </span>
              )}
              <button type="button" className={`win-icon-btn ${filterOpen || chips.length ? "is-on" : ""}`} onClick={() => setFilterOpen((v) => !v)} aria-expanded={filterOpen} aria-label="Filters (Ctrl+F)" title="Filters (Ctrl+F)">
                <Filter width={18} height={18} />
                {chips.length > 0 && <em>{chips.length}</em>}
              </button>
              {scanning && <span className="win-scanline" aria-hidden="true" />}
            </div>

            {chips.length > 0 && (
              <div className="win-chips">
                {chips.map(([text, remove]) => (
                  <button type="button" key={text} onClick={remove} aria-label={`Remove filter ${text}`}>
                    {text}
                    <span aria-hidden="true">×</span>
                  </button>
                ))}
              </div>
            )}

            {filterOpen && (
              <div className="win-filter" role="dialog" aria-label="Filters">
                <div className="win-filter-head">
                  <strong>Filters</strong>
                  <button type="button" onClick={resetAll}>Reset all</button>
                </div>
                <div className="win-filter-cols">
                  <div>
                    <h4>File type</h4>
                    {categories.map((c) => (
                      <label key={c} className="win-check">
                        <input type="checkbox" checked={types.includes(c)} onChange={() => setTypes((v) => (v.includes(c) ? v.filter((x) => x !== c) : [...v, c]))} />
                        <i />
                        {c}
                      </label>
                    ))}
                    <h4>Options</h4>
                    <label className="win-check"><input type="checkbox" checked={matchCase} onChange={() => setMatchCase((v) => !v)} /><i />Match case</label>
                    <label className="win-check"><input type="checkbox" checked={pathMode} onChange={() => setPathMode((v) => !v)} /><i />Match folder path</label>
                    <label className="win-check"><input type="checkbox" checked={regex} onChange={() => setRegex((v) => !v)} /><i />Regular expression</label>
                  </div>
                  <div>
                    <h4>Date modified</h4>
                    {datePresets.map(([text], i) => (
                      <label key={text} className="win-check is-radio">
                        <input type="radio" name="date" checked={datePreset === i && !dateFrom && !dateTo} onChange={() => { setDatePreset(i); setDateFrom(""); setDateTo(""); }} />
                        <i />
                        {text}
                      </label>
                    ))}
                    <input className="win-date" placeholder="From  YYYY-MM-DD" value={dateFrom} onChange={(e) => setDateFrom(e.target.value)} aria-label="Date from" />
                    <input className="win-date" placeholder="To  YYYY-MM-DD" value={dateTo} onChange={(e) => setDateTo(e.target.value)} aria-label="Date to" />
                    <h4>Sort by</h4>
                    {sortOptions.map(([id, text]) => (
                      <label key={id} className="win-check is-radio">
                        <input type="radio" name="sort" checked={sort === id} onChange={() => setSort(id)} />
                        <i />
                        {text}
                      </label>
                    ))}
                  </div>
                  <div>
                    <h4>Size</h4>
                    {sizePresets.map(([text], i) => (
                      <label key={text} className="win-check is-radio">
                        <input type="radio" name="size" checked={sizePreset === i} onChange={() => setSizePreset(i)} />
                        <i />
                        {text}
                      </label>
                    ))}
                    {presets.length > 0 && (
                      <>
                        <h4>Plugin presets</h4>
                        <div className="win-presets">
                          {presets.map((p) => (
                            <button type="button" key={p.name} onClick={() => { setQuery(p.query); setFilterOpen(false); }}>
                              {p.name}
                            </button>
                          ))}
                        </div>
                      </>
                    )}
                  </div>
                </div>
              </div>
            )}

            <div className="win-body" onClick={() => filterOpen && setFilterOpen(false)}>
              {provider ? (
                <div className="win-provider">
                  <i><SearchGlyph width={22} height={22} /></i>
                  <div>
                    <strong>Search {provider.name} for "{provider.rest}"</strong>
                    <span>Plugin: Web Search  ·  keyword "{provider.keyword}"  ·  Enter to open</span>
                  </div>
                </div>
              ) : result.error ? (
                <div className="win-empty"><strong>Invalid regular expression</strong><span>{result.error}</span></div>
              ) : !query && chips.length === 0 ? (
                <Dashboard setPage={setPage} onFilters={() => setFilterOpen(true)} onRescan={() => say("Rescanning drives...")} dirCount={dirCount} ms={shownMs.current} />
              ) : result.hits.length === 0 ? (
                <div className="win-empty"><strong>No results</strong><span>Check the spelling or loosen the filters</span></div>
              ) : (
                <div className="win-results" role="listbox" aria-label="Results">
                  <div className="win-row is-head" aria-hidden="true">
                    <span>NAME</span>
                    <span>SIZE</span>
                    <span>MODIFIED</span>
                  </div>
                  <div className="win-rows">
                    {result.hits.slice(0, 40).map((h, i) => (
                      <div
                        key={h.dir + h.name}
                        role="option"
                        aria-selected={i === selected}
                        className={`win-row ${i === selected ? "is-sel" : ""}`}
                        onClick={() => setSelected(i)}
                        onDoubleClick={() => say(`In the app this opens ${h.dir}\\${h.name}`)}
                        onContextMenu={(ev) => openMenu(ev, h, i)}
                      >
                        <span className="win-name">
                          <FileIcon cat={h.cat} size={24} />
                          <span>
                            <b>
                              {highlight(h.name, terms).map((p, k) => (p.hit ? <mark key={k}>{p.text}</mark> : <span key={k}>{p.text}</span>))}
                            </b>
                            <small>{h.dir}</small>
                          </span>
                        </span>
                        <span className="win-size">{fmtSize(h.size)}</span>
                        <span className="win-date-col">{fmtDate(h.mtime)}</span>
                      </div>
                    ))}
                  </div>
                </div>
              )}
            </div>

            <footer className="win-foot">Enter open  ·  Ctrl+Enter reveal  ·  Ctrl+Shift+C copy path  ·  right-click for more</footer>
          </div>
        )}

        {page === "plugins" && (
          <div className="win-page">
            <h3>Plugins</h3>
            <p className="win-sub">Extend SearchAnything with actions, search providers, filter presets and themes.</p>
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
                  <small>{p.counts.actions} actions  ·  {p.counts.providers} providers  ·  {p.counts.filters} filters  ·  {p.counts.themes} themes</small>
                  {p.providers && <small className="acc">Keywords: {p.providers.map((x) => `${x.keyword} → ${x.name}`).join(", ")}</small>}
                </div>
                <button type="button" role="switch" aria-checked={enabled[p.id]} aria-label={`${p.name} enabled`} className={`win-toggle ${enabled[p.id] ? "is-on" : ""}`} onClick={() => setEnabled((v) => ({ ...v, [p.id]: !v[p.id] }))}>
                  <i />
                </button>
              </div>
            ))}
            <div className="win-card">
              <strong>Build your own</strong>
              <p>A plugin is just a folder with a plugin.toml. No compiling needed.</p>
            </div>
          </div>
        )}

        {page === "settings" && (
          <div className="win-page">
            <h3>Settings &amp; themes</h3>
            <p className="win-sub">Make SearchAnything yours.</p>
            <div className="win-card">
              <strong>Theme</strong>
              <p>Pick a theme. It splashes in from where you click.</p>
              <div className="win-skins">
                {allSkins.map((s) => (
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
            <div className="win-card">
              <strong>Behavior</strong>
              {[
                ["Close button minimizes to tray", "Keep SearchAnything running in the background", closeToTray, setCloseToTray],
                ["Animations", "Startup splash, close / tray effects and the theme splash", animations, setAnimations]
              ].map(([t, s, v, set]) => (
                <div className="win-setting" key={t}>
                  <div><span>{t}</span><small>{s}</small></div>
                  <button type="button" role="switch" aria-checked={v} aria-label={t} className={`win-toggle ${v ? "is-on" : ""}`} onClick={() => set(!v)}><i /></button>
                </div>
              ))}
            </div>
            <div className="win-card">
              <strong>Index</strong>
              <p>{sampleIndex.length} items across 2 drive(s) in this demo. In the app this shows your real totals and last scan time.</p>
              <div className="win-btnrow">
                <button type="button" onClick={() => say("Rescanning drives...")}>Rescan now</button>
                <button type="button" onClick={() => say("Cache cleared")}>Clear index cache</button>
              </div>
            </div>
          </div>
        )}

        {menu && (
          <div className="win-menu" style={{ left: menu.x, top: menu.y }} role="menu" onPointerDown={(e) => e.stopPropagation()}>
            {[
              ["Open", `${menu.hit.dir}\\${menu.hit.name}`],
              ["Open containing folder", menu.hit.dir],
              null,
              ["Copy full path", null],
              ["Copy name", null]
            ].map((it, i) =>
              it ? (
                <button type="button" role="menuitem" key={it[0]} onClick={() => { setMenu(null); say(it[1] ? `In the app this opens ${it[1]}` : `${it[0]} copied`); }}>{it[0]}</button>
              ) : (
                <hr key={i} />
              )
            )}
            {actionsFor(menu.hit).length > 0 && <hr />}
            {actionsFor(menu.hit).map((a) => (
              <button type="button" role="menuitem" key={a.name} onClick={() => { const p = `${menu.hit.dir}\\${menu.hit.name}`; setMenu(null); say(`In the app this runs ${a.run(p)}`); }}>{a.name}</button>
            ))}
          </div>
        )}

        {toast && <div className="win-toast" role="status">{toast}</div>}
      </section>

      {splash && (
        <div
          key={splash.key}
          className="win-splash"
          aria-hidden="true"
          style={{ "--sx": `${splash.x}px`, "--sy": `${splash.y}px`, background: `radial-gradient(circle at var(--sx) var(--sy), ${splash.skin.accent} 0, ${splash.skin.bg} 42%)` }}
        />
      )}
    </div>
  );
}

function Dashboard({ setPage, onFilters, onRescan, dirCount, ms }) {
  const [num, unit] = ms > 0 ? timeParts(ms) : ["-", ""];
  const gauges = [
    ["Files", "Indexed on all drives", String(sampleIndex.length), "", "Items", 0.4],
    ["Speed", "Time of last search", num, unit, "Search time", ms > 0 ? Math.min(ms / 40, 1) : 0],
    ["Indexing", "Last full scan", "n/a", "", "Index time", 0],
    ["Folders", "Directories tracked", String(dirCount), "", "Folders", 0.3]
  ];
  return (
    <div className="win-dash">
      <h3>Search anything.</h3>
      <p>{sampleIndex.length} files and folders indexed in this demo. Start typing to search instantly.</p>
      <div className="win-gauges">
        {gauges.map(([t, s, v, u, l, f]) => (
          <div className="win-gauge" key={t}>
            <strong>{t}</strong>
            <small>{s}</small>
            <svg viewBox="0 0 80 80" aria-hidden="true" focusable="false">
              <circle cx="40" cy="40" r="32" className="track" />
              <circle cx="40" cy="40" r="32" className="fill" strokeDasharray={`${f * 201} 201`} />
            </svg>
            <b>{v}<em>{u}</em></b>
            <span>{l}</span>
          </div>
        ))}
      </div>
      <div className="win-tiles">
        <button type="button" onClick={onRescan}><Refresh width={18} height={18} /><span><b>Rescan drives</b><small>Rebuild the index (F5)</small></span></button>
        <button type="button" onClick={onFilters}><Filter width={18} height={18} /><span><b>Filters</b><small>Type, date, size and more (Ctrl+F)</small></span></button>
        <button type="button" onClick={() => setPage("plugins")}><Plug width={18} height={18} /><span><b>Plugins</b><small>Actions, providers and themes</small></span></button>
        <button type="button" onClick={() => setPage("settings")}><Gear width={18} height={18} /><span><b>Settings &amp; themes</b><small>Colors, behavior and index</small></span></button>
      </div>
      <p className="win-tip">Tip: try   ext:png   "exact phrase"   folder:   project\src   or a plugin keyword like  g rust</p>
    </div>
  );
}
