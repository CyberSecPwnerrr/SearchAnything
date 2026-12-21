import { useEffect, useMemo, useState } from "react";
import { builtInSkins, cssSkins, pluginSkins } from "../data/skins.js";
import { cleaner } from "../data/cleaner.js";
import { sampleDrives, sampleIndex } from "../data/sample.js";
import { analyze, humanBytes, layout } from "../lib/disk.js";
import { defaultQuery, rankLabels, run } from "../lib/search.js";
import { usePrefersReducedMotion } from "../lib/hooks.js";
import FileIcon from "./FileIcon.jsx";
import Reveal from "./Reveal.jsx";
import SectionHead from "./SectionHead.jsx";
import { Bolt, Disk, Filter, Gear, Refresh, Search as SearchGlyph, Sparkle } from "./Glyphs.jsx";

const typed = ["s", "sc", "scr", "scre", "scree", "screen"];

function Narrowing() {
  const reduced = usePrefersReducedMotion();
  const [step, setStep] = useState(typed.length - 1);
  const rows = useMemo(
    () =>
      typed.map((t) => {
        const q = { ...defaultQuery(), text: t };
        return { text: t, count: run(sampleIndex, q).hits.length };
      }),
    []
  );
  useEffect(() => {
    if (reduced) return undefined;
    const id = window.setInterval(() => setStep((s) => (s + 1) % (typed.length + 2)), 900);
    return () => window.clearInterval(id);
  }, [reduced]);
  const max = rows[0].count;
  return (
    <div className="viz viz-narrow" aria-label="Incremental narrowing example">
      {rows.map((r, i) => (
        <div className={`narrow-row ${i <= step ? "is-on" : ""}`} key={r.text}>
          <code>{r.text}</code>
          <span className="narrow-bar"><i style={{ width: `${(r.count / max) * 100}%` }} /></span>
          <b>{r.count}</b>
        </div>
      ))}
      <p className="viz-cap">Candidates left in the demo index as each letter is typed. When a new query only extends the old one, the real app re-checks the previous hits instead of the whole index.</p>
    </div>
  );
}

function Ladder() {
  const hits = useMemo(() => run(sampleIndex, { ...defaultQuery(), text: "report" }).hits.slice(0, 7), []);
  return (
    <div className="viz viz-ladder" aria-label="Ranking example for the query report">
      <p className="viz-query"><span>query</span> <code>report</code></p>
      <ol>
        {hits.map((h) => (
          <li key={h.dir + h.name}>
            <FileIcon cat={h.cat} size={20} />
            <span className="ladder-name">{h.name}</span>
            <span className={`ladder-tag r${h.rank}`}>{rankLabels[h.rank]}</span>
          </li>
        ))}
      </ol>
      <p className="viz-cap">Computed live from the demo index with the same five ranking classes as the app. Shorter names win ties.</p>
    </div>
  );
}

function Startup() {
  const marks = [
    ["Launch", "0"],
    ["Cache loaded", "cache"],
    ["Searchable", "ok"],
    ["Rescan runs in background", "scan"],
    ["Fresh index swapped in", "swap"]
  ];
  return (
    <div className="viz viz-start" aria-label="Startup timeline">
      <div className="start-track">
        <span className="start-fill" />
        {marks.map(([t, k], i) => (
          <div className={`start-mark m${i}`} key={k}>
            <i />
            <span>{t}</span>
          </div>
        ))}
      </div>
      <p className="viz-cap">The cached index is read from disk at launch, so search works before the rescan finishes. Timing depends on your drives and the size of the index.</p>
    </div>
  );
}

function Themes() {
  const groups = [
    ["Built-in", builtInSkins, ""],
    ["Theme files", cssSkins, "css"],
    ["Plugin", pluginSkins, "plugin"]
  ];
  let n = 0;
  return (
    <div className="viz viz-themes" aria-label="Built-in, CSS and plugin themes">
      <ul>
        {groups.flatMap(([, list, tag]) =>
          list.map((s) => {
            n += 1;
            return (
              <li key={s.name} style={{ background: s.bg, borderColor: s.border, "--i": n }}>
                <span style={{ background: s.panel }}><b style={{ background: s.elevated }} /><i style={{ background: s.accent2 }} /><i style={{ background: s.accent }} /></span>
                <em style={{ color: s.text }}>{s.name}</em>
                {tag && <small style={{ color: s.sub }}>{tag}</small>}
              </li>
            );
          })
        )}
      </ul>
      <p className="viz-cap">Seven built-in themes, five example themes from CSS-style files in the themes folder, and one theme from the Example plugin.</p>
    </div>
  );
}

function DiskViz() {
  const report = useMemo(() => analyze(sampleIndex, "C:\\"), []);
  const map = useMemo(() => layout(report.rows.slice(0, 8).map((r) => ({ ...r, value: Math.max(r.bytes, 1) })), 0, 0, 100, 100), [report]);
  return (
    <div className="viz viz-disk" aria-label="Disk usage illustration">
      <div className="disk-drives">
        {sampleDrives.map((d) => {
          const frac = (d.total - d.free) / d.total;
          return (
            <div key={d.root} className={frac > 0.9 ? "is-full" : ""}>
              <p><b>{d.label} ({d.root.replace("\\", "")})</b><span>{Math.round(frac * 100)}%</span></p>
              <span className="disk-track"><i style={{ width: `${frac * 100}%` }} /></span>
              <small>{humanBytes(d.free)} free of {humanBytes(d.total)}{frac > 0.9 ? "  ·  Almost full" : ""}</small>
            </div>
          );
        })}
      </div>
      <div className="disk-map" role="img" aria-label="Treemap of folders on the sample C drive">
        {map.map((m, i) => (
          <span key={m.path} style={{ left: `${m.x}%`, top: `${m.y}%`, width: `${m.w}%`, height: `${m.h}%`, "--k": `${100 - (i * 70) / Math.max(map.length, 1)}%` }}>
            {m.w > 18 && m.h > 18 && <b>{m.name}</b>}
          </span>
        ))}
      </div>
      <p className="viz-cap">Sample drives and files. In the app these are your real drives, read from the same index the search uses.</p>
    </div>
  );
}

function CleanerViz() {
  const groups = [...new Set(cleaner.tasks.map((t) => t.group))].map((g) => [g, cleaner.tasks.filter((t) => t.group === g).length]);
  return (
    <div className="viz viz-clean" aria-label="AnythingCleaner overview">
      <p className="clean-label">Presets</p>
      <ul className="clean-pills">
        {cleaner.presets.map((p) => (<li key={p.name}>{p.name}</li>))}
      </ul>
      <p className="clean-label">{cleaner.tasks.length} tasks in {groups.length} groups</p>
      <ul className="clean-groups">
        {groups.map(([g, n]) => (
          <li key={g}><span>{g}</span><i style={{ width: `${(n / 8) * 100}%` }} /><b>{n}</b></li>
        ))}
      </ul>
      <ol className="clean-flow">
        <li>Scan</li>
        <li>See what can be freed</li>
        <li>Confirm</li>
        <li>Clean</li>
      </ol>
    </div>
  );
}

const filters = [
  ["File types", "Folders, documents, images, video, audio, archives, code, apps, other"],
  ["Date modified", "Today, past 7 or 30 days, past year, or a custom range"],
  ["Size", "Under 1 MB, 1 to 100 MB, 100 MB to 1 GB, over 1 GB"],
  ["Sorting", "Best match, name, largest first, newest first"],
  ["Match options", "Match case, match folder path, regular expression"],
  ["Active chips", "Every filter shows as a removable chip under the search bar"]
];

const syntax = [
  ["foo bar", "names containing both words"],
  ['"exact phrase"', "a phrase containing spaces"],
  ["ext:png;jpg", "only these extensions"],
  ["file:  folder:", "only files, or only folders"],
  ["projects\\src", "match against the full path"]
];

export default function Features() {
  return (
    <section className="section" id="features" aria-labelledby="features-title">
      <div className="wrap">
        <SectionHead id="features-title" kicker="Features" title="Built for the moment you start typing">
          Everything below is implemented in the repository today. Nothing here is on a wishlist.
        </SectionHead>

        <div className="feat">
          <Reveal className="feat-copy">
            <span className="feat-ico"><Bolt /></span>
            <h3>Instant search</h3>
            <p>
              SearchAnything keeps a parallel in-memory index. Each query is a SIMD substring scan across every available CPU core, and results narrow incrementally while you type. The time of every search is shown live in the search bar.
            </p>
            <ul className="ticks">
              <li>Flat arena of names with SIMD <code>memmem</code> matching</li>
              <li>All cores via a parallel iterator</li>
              <li>Incremental narrowing on extended queries</li>
            </ul>
          </Reveal>
          <Reveal className="feat-viz" delay={120}><Narrowing /></Reveal>
        </div>

        <div className="feat is-flip">
          <Reveal className="feat-copy">
            <span className="feat-ico"><Refresh /></span>
            <h3>Instant startup</h3>
            <p>
              The index is cached on disk and loaded quickly on the next launch, so you can search right away. A background rescan then builds fresh data and swaps it in without interrupting what you are doing.
            </p>
            <ul className="ticks">
              <li>Cache stored in your user config folder</li>
              <li>Press F5 to rescan, or clear the cache from Settings</li>
              <li>Exclude folders from the index in Settings or with a right-click on any result</li>
              <li>First launch streams results in as the scan progresses</li>
            </ul>
          </Reveal>
          <Reveal className="feat-viz" delay={120}><Startup /></Reveal>
        </div>

        <div className="feat">
          <Reveal className="feat-copy">
            <span className="feat-ico"><SearchGlyph /></span>
            <h3>Smart ranking</h3>
            <p>
              Results are ordered by how well the name matches, so the file you meant comes first: exact name, then name without extension, then prefix, then word start, then any substring.
            </p>
          </Reveal>
          <Reveal className="feat-viz" delay={120}><Ladder /></Reveal>
        </div>

        <div className="feat is-flip">
          <Reveal className="feat-copy">
            <span className="feat-ico"><Filter /></span>
            <h3>Powerful filters</h3>
            <p>An animated filter dropdown (Ctrl+F) narrows results without leaving the keyboard, and a compact query syntax covers the rest.</p>
          </Reveal>
          <Reveal className="feat-viz" delay={120}>
            <div className="viz viz-filters">
              <dl>
                {filters.map(([t, d]) => (
                  <div key={t}><dt>{t}</dt><dd>{d}</dd></div>
                ))}
              </dl>
              <table className="syntax">
                <caption>Query syntax</caption>
                <tbody>
                  {syntax.map(([a, b]) => (
                    <tr key={a}><th scope="row"><code>{a}</code></th><td>{b}</td></tr>
                  ))}
                </tbody>
              </table>
            </div>
          </Reveal>
        </div>

        <div className="feat" id="tools">
          <Reveal className="feat-copy">
            <span className="feat-ico"><Disk /></span>
            <h3>Disk usage</h3>
            <p>
              See which drives are full, and which folders and files take the most space. Click a folder to drill down, or switch to the treemap to spot space hogs at a glance.
            </p>
            <ul className="ticks">
              <li>Drive cards with used space, free space and an Almost full warning</li>
              <li>Largest files, folders and treemap views</li>
              <li>Sizes come from the search index, so there is no second scan</li>
            </ul>
          </Reveal>
          <Reveal className="feat-viz" delay={120}><DiskViz /></Reveal>
        </div>

        <div className="feat is-flip">
          <Reveal className="feat-copy">
            <span className="feat-ico"><Sparkle /></span>
            <h3>AnythingCleaner</h3>
            <p>
              A built-in plugin that detects your Windows version and cleans prefetch, caches, temp files, logs and more. Pick a preset or tick exactly what you want, scan first, then clean with a confirmation step.
            </p>
            <ul className="ticks">
              <li>Tasks that need administrator rights are marked and skipped unless you restart as administrator</li>
              <li>Only the contents of the listed cache and temp folders are removed, and symbolic links are never followed</li>
              <li>Documents, Desktop, Downloads, Pictures, Videos, Music, OneDrive, Program Files and System32 are always refused</li>
            </ul>
          </Reveal>
          <Reveal className="feat-viz" delay={120}><CleanerViz /></Reveal>
        </div>

        <div className="feat">
          <Reveal className="feat-copy">
            <span className="feat-ico"><Gear /></span>
            <h3>Custom themes</h3>
            <p>
              Seven built-in themes, plus your own. Themes are plain CSS-style files: drop one in the themes folder, press Reload themes, and it appears in Settings. Plugins can add themes too. Switching theme splashes the new colours out from where you clicked, and the animation can be turned off.
            </p>
          </Reveal>
          <Reveal className="feat-viz" delay={120}><Themes /></Reveal>
        </div>
      </div>
    </section>
  );
}
