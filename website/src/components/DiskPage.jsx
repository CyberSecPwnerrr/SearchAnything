import { useMemo, useState } from "react";
import { sampleDrives } from "../data/sample.js";
import { analyze, humanBytes, isRoot, joinPath, layout, parentOf } from "../lib/disk.js";
import FileIcon from "./FileIcon.jsx";

const views = [
  ["files", "Largest files"],
  ["folders", "Folders"],
  ["map", "Treemap"]
];

export default function DiskPage({ entries, say, openMenu }) {
  const [scope, setScope] = useState(sampleDrives[0].root);
  const [view, setView] = useState("folders");
  const report = useMemo(() => analyze(entries, scope), [entries, scope]);
  const driveRoot = sampleDrives.find((d) => scope.toLowerCase().startsWith(d.root.toLowerCase())) || sampleDrives[0];

  const folderRows = useMemo(() => {
    const rows = report.rows.map((r) => ({ ...r, drill: true }));
    if (report.direct.count) rows.push({ name: "Files directly in this folder", path: "", bytes: report.direct.bytes, count: report.direct.count, drill: false });
    return rows.sort((a, b) => b.bytes - a.bytes);
  }, [report]);

  const map = useMemo(() => {
    const items = report.rows.slice(0, 12).map((r) => ({ ...r, value: Math.max(r.bytes, 1) }));
    return layout(items, 0, 0, 100, 100);
  }, [report]);

  const maxFile = report.files[0]?.size || 1;
  const maxFolder = folderRows[0]?.bytes || 1;

  return (
    <div className="win-page win-disk">
      <h3>Disk usage</h3>
      <p className="win-sub">See which drives are filling up and which files and folders take the most space.</p>

      <div className="win-sect">
        <span>DRIVES</span>
        <button type="button" className="win-mini" onClick={() => say("Drives refreshed")}>Refresh</button>
      </div>
      <div className="win-drives">
        {sampleDrives.map((d) => {
          const used = d.total - d.free;
          const frac = used / d.total;
          const active = d.root === driveRoot.root;
          return (
            <button type="button" key={d.root} className={`win-drive ${active ? "is-on" : ""} ${frac > 0.9 ? "is-full" : ""}`} onClick={() => setScope(d.root)} aria-pressed={active}>
              <span className="win-drive-top">
                <b>{d.label} ({d.root.replace("\\", "")})</b>
                <em>{Math.round(frac * 100)}%</em>
              </span>
              <small>{d.kind}</small>
              <span className="win-drive-bar"><i style={{ width: `${frac * 100}%` }} /></span>
              <span className="win-drive-foot">
                <span>{humanBytes(d.free)} free of {humanBytes(d.total)}</span>
                {frac > 0.9 && <strong>Almost full</strong>}
              </span>
            </button>
          );
        })}
      </div>

      <div className="win-sect">
        <span>SCOPE</span>
        {!isRoot(scope) && <button type="button" className="win-mini" onClick={() => setScope(parentOf(scope))}>Up one level</button>}
      </div>
      <p className="win-scope"><code>{scope}</code> <em>{humanBytes(report.total)} in {report.files.length} files</em></p>

      <div className="win-views" role="tablist" aria-label="Disk views">
        {views.map(([id, label]) => (
          <button key={id} type="button" role="tab" aria-selected={view === id} className={view === id ? "is-on" : ""} onClick={() => setView(id)}>{label}</button>
        ))}
      </div>

      {view === "files" && (
        <div className="win-list">
          {report.files.length === 0 && <p className="win-none">No files found in this scope yet.</p>}
          {report.files.slice(0, 12).map((f) => (
            <div className="win-bar-row" key={f.dir + f.name} onContextMenu={(ev) => openMenu(ev, f, -1)} onDoubleClick={() => say(`In the app this opens ${joinPath(f.dir, f.name)}`)}>
              <FileIcon cat={f.cat} size={22} />
              <span className="win-bar-name"><b>{f.name}</b><small>{f.dir}</small></span>
              <span className="win-bar-track"><i style={{ width: `${(f.size / maxFile) * 100}%` }} /></span>
              <span className="win-bar-size">{humanBytes(f.size)}</span>
            </div>
          ))}
        </div>
      )}

      {view === "folders" && (
        <div className="win-list">
          {folderRows.length === 0 && <p className="win-none">No folders found in this scope yet.</p>}
          {folderRows.map((r) => (
            <div
              className={`win-bar-row ${r.drill ? "is-link" : ""}`}
              key={r.name}
              role={r.drill ? "button" : undefined}
              tabIndex={r.drill ? 0 : undefined}
              onClick={() => r.drill && setScope(r.path)}
              onKeyDown={(e) => r.drill && (e.key === "Enter" || e.key === " ") && setScope(r.path)}
              onContextMenu={(ev) => r.drill && openMenu(ev, { dir: parentOf(r.path), name: r.name, cat: "Folders" }, -1)}
            >
              <FileIcon cat="Folders" size={22} />
              <span className="win-bar-name"><b>{r.name}</b><small>{r.count} files</small></span>
              <span className="win-bar-track"><i style={{ width: `${(r.bytes / maxFolder) * 100}%` }} /></span>
              <span className="win-bar-size">{humanBytes(r.bytes)}</span>
            </div>
          ))}
        </div>
      )}

      {view === "map" && (
        <div className="win-map" role="img" aria-label="Treemap of the largest folders in this scope">
          {map.length === 0 && <p className="win-none">No files to draw yet</p>}
          {map.map((m, i) => (
            <button
              type="button"
              key={m.path}
              className="win-tile"
              style={{ left: `${m.x}%`, top: `${m.y}%`, width: `${m.w}%`, height: `${m.h}%`, "--k": `${100 - (i * 70) / Math.max(map.length, 1)}%` }}
              onClick={() => setScope(m.path)}
              title={`${m.name}  ${humanBytes(m.bytes)}`}
            >
              {m.w > 14 && m.h > 14 && (<><b>{m.name}</b><small>{humanBytes(m.bytes)}</small></>)}
            </button>
          ))}
        </div>
      )}

      <p className="win-foot-note">Sizes come from the live search index, so they update as the index does. Folders you excluded are not counted. Drives and sizes in this preview are sample values.</p>
    </div>
  );
}
