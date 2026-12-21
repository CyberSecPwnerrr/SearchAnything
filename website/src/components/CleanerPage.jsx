import { useEffect, useMemo, useRef, useState } from "react";
import { cleaner } from "../data/cleaner.js";
import { humanBytes } from "../lib/disk.js";
import { Check } from "./Glyphs.jsx";

const BUILD = 22631;

const visible = (t) => !((t.maxBuild && BUILD > t.maxBuild) || (t.minBuild && BUILD < t.minBuild));

export default function CleanerPage({ say }) {
  const tasks = useMemo(() => cleaner.tasks.filter(visible), []);
  const [sel, setSel] = useState(() => new Set(cleaner.presets[0].tasks.filter((id) => tasks.some((t) => t.id === id))));
  const [mode, setMode] = useState("idle");
  const [status, setStatus] = useState({});
  const [confirm, setConfirm] = useState(false);
  const [counter, setCounter] = useState(0);
  const timer = useRef(0);
  const confirmTimer = useRef(0);

  useEffect(() => () => {
    window.clearInterval(timer.current);
    window.clearTimeout(confirmTimer.current);
  }, []);

  const running = mode === "scanning" || mode === "cleaning";
  const chosen = tasks.filter((t) => sel.has(t.id));
  const adminChosen = chosen.filter((t) => t.admin).length;
  const runnable = chosen.filter((t) => !t.admin);
  const est = mode === "scanDone" ? runnable.reduce((a, t) => a + t.bytes, 0) : 0;
  const groups = [...new Set(tasks.map((t) => t.group))];
  const maxBytes = Math.max(...tasks.map((t) => t.bytes), 1);

  const preset = (p) => {
    if (running) return;
    setSel(new Set(p.tasks.filter((id) => tasks.some((t) => t.id === id))));
    setConfirm(false);
  };

  const toggle = (id) => {
    if (running) return;
    setSel((s) => {
      const n = new Set(s);
      if (n.has(id)) n.delete(id);
      else n.add(id);
      return n;
    });
  };

  const walk = (nextMode, doneMode, label) => {
    const queue = chosen.slice();
    const st = {};
    queue.forEach((t) => {
      st[t.id] = t.admin ? "skipped" : "wait";
    });
    setStatus(st);
    setMode(nextMode);
    setCounter(0);
    let i = 0;
    let sum = 0;
    window.clearInterval(timer.current);
    timer.current = window.setInterval(() => {
      if (i >= queue.length) {
        window.clearInterval(timer.current);
        setMode(doneMode);
        if (label) say(`Freed ${humanBytes(sum)}`);
        return;
      }
      const t = queue[i];
      i += 1;
      if (!t.admin) {
        sum += t.bytes;
        setCounter(sum);
        setStatus((s) => ({ ...s, [t.id]: nextMode === "scanning" ? "found" : "cleaned" }));
      }
    }, 150);
  };

  const scan = () => {
    if (running || chosen.length === 0) return;
    setConfirm(false);
    walk("scanning", "scanDone", false);
  };

  const clean = () => {
    if (running || chosen.length === 0) return;
    if (!confirm) {
      setConfirm(true);
      window.clearTimeout(confirmTimer.current);
      confirmTimer.current = window.setTimeout(() => setConfirm(false), 3500);
      return;
    }
    setConfirm(false);
    walk("cleaning", "cleanDone", true);
  };

  const caption = { idle: "Ready to scan", scanning: "Scanning...", scanDone: "Can be freed", cleaning: "Cleaning...", cleanDone: "Freed" }[mode];
  const total = mode === "idle" ? 0 : counter || (mode === "scanDone" || mode === "cleanDone" ? runnable.reduce((a, t) => a + t.bytes, 0) : 0);
  const frac = mode === "idle" ? 0 : mode === "scanning" || mode === "cleaning" ? Math.min(Object.values(status).filter((v) => v !== "wait").length / Math.max(chosen.length, 1), 1) : 1;
  const C = 2 * Math.PI * 52;

  return (
    <div className="win-page win-clean">
      <h3>{cleaner.name}</h3>
      <p className="win-sub">{cleaner.description}</p>

      <div className="win-clean-top">
        <div className="win-ring" aria-live="polite">
          <svg viewBox="0 0 120 120" aria-hidden="true" focusable="false">
            <circle cx="60" cy="60" r="52" className="track" />
            <circle cx="60" cy="60" r="52" className="fill" strokeDasharray={`${frac * C} ${C}`} />
          </svg>
          <div>
            <b>{humanBytes(total)}</b>
            <span>{caption}</span>
          </div>
        </div>
        <div className="win-card win-clean-info">
          <div className="win-os">
            <strong>Windows 11</strong>
            <span>●  Standard user</span>
          </div>
          <small>Build {BUILD}  ·  23H2</small>
          <h4>PRESETS</h4>
          <div className="win-pills">
            {cleaner.presets.map((p) => {
              const active = tasks.every((t) => sel.has(t.id) === p.tasks.includes(t.id));
              return (
                <button type="button" key={p.name} className={active ? "is-on" : ""} onClick={() => preset(p)} aria-pressed={active}>{p.name}</button>
              );
            })}
          </div>
          <div className="win-btnrow">
            <button type="button" onClick={scan}>Scan</button>
            <button type="button" className={`win-primary ${confirm ? "is-pulse" : ""}`} onClick={clean} disabled={running || chosen.length === 0}>
              {confirm ? `Click again to clean ${chosen.length}` : "Clean now"}
            </button>
            <button type="button" onClick={() => !running && setSel(new Set(tasks.map((t) => t.id)))}>Select all</button>
            <button type="button" onClick={() => !running && setSel(new Set())}>None</button>
          </div>
          <small>{chosen.length} of {tasks.length} tasks selected{est > 0 ? `  ·  about ${humanBytes(est)} to free` : ""}</small>
          {adminChosen > 0 && (
            <p className="win-warn">
              {adminChosen} selected task(s) need administrator rights and will be skipped.
              <button type="button" onClick={() => say("In the app this restarts SearchAnything as administrator")}>Restart as administrator</button>
            </p>
          )}
        </div>
      </div>

      {groups.map((g) => (
        <div key={g}>
          <h4 className="win-group">{g.toUpperCase()}</h4>
          <div className="win-card win-tasks">
            {tasks.filter((t) => t.group === g).map((t) => {
              const s = status[t.id];
              return (
                <label className={`win-task ${sel.has(t.id) ? "is-sel" : ""}`} key={t.id}>
                  <input type="checkbox" checked={sel.has(t.id)} onChange={() => toggle(t.id)} disabled={running} />
                  <i aria-hidden="true">{sel.has(t.id) && <Check width={12} height={12} strokeWidth={3} />}</i>
                  <span className="win-task-text">
                    <b>{t.name}{t.admin && <em>ADMIN</em>}</b>
                    <small>{t.description}</small>
                  </span>
                  <span className="win-task-state">
                    {s === "found" && <><u style={{ width: `${Math.max((t.bytes / maxBytes) * 100, 4)}%` }} />{humanBytes(t.bytes)}</>}
                    {s === "cleaned" && <>freed {humanBytes(t.bytes)}</>}
                    {s === "skipped" && <>needs admin</>}
                    {s === "wait" && <>...</>}
                  </span>
                </label>
              );
            })}
          </div>
        </div>
      ))}
      <p className="win-foot-note">Cleaner tasks only empty the cache and temp folders listed in the plugin. Documents, desktop and downloads are protected and never touched. This preview does not delete anything, and its sizes are sample values.</p>
    </div>
  );
}
