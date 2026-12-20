const tokenize = (s) => {
  const out = [];
  let cur = "";
  let quoted = false;
  for (const ch of s) {
    if (ch === '"') quoted = !quoted;
    else if (/\s/.test(ch) && !quoted) {
      if (cur) out.push(cur);
      cur = "";
    } else cur += ch;
  }
  if (cur) out.push(cur);
  return out;
};

const normalizeSeps = (t) => t.replace(/[\\/]/g, "\\");

export const parse = (text, matchCase) => {
  const p = { terms: [], exts: [], onlyFiles: false, onlyDirs: false };
  for (const tok of tokenize(text)) {
    const low = tok.toLowerCase();
    if (low.startsWith("ext:")) {
      for (const x of low.slice(4).split(/[;,]/)) {
        const v = x.trim().replace(/^\./, "");
        if (v) p.exts.push("." + v);
      }
      continue;
    }
    if (low === "file:") {
      p.onlyFiles = true;
      continue;
    }
    if (low === "folder:" || low === "dir:") {
      p.onlyDirs = true;
      continue;
    }
    p.terms.push(normalizeSeps(matchCase ? tok : low));
  }
  return p;
};

export const rankClass = (name, t) => {
  if (name === t) return 0;
  const dot = name.lastIndexOf(".");
  const stem = dot > 0 ? name.slice(0, dot) : name;
  if (stem === t) return 1;
  if (name.startsWith(t)) return 2;
  const p = name.indexOf(t);
  if (p === 0 || (p > 0 && !/[a-z0-9]/i.test(name[p - 1]))) return 3;
  return 4;
};

export const rankLabels = ["Exact name", "Name without extension", "Prefix", "Word start", "Substring"];

export const defaultQuery = () => ({
  text: "",
  types: [],
  matchCase: false,
  path: false,
  regex: false,
  sort: "relevance",
  minDays: null,
  maxDays: null,
  sizeMin: null,
  sizeMax: null
});

const hasFilters = (q) => q.types.length > 0 || q.minDays !== null || q.maxDays !== null || q.sizeMin !== null || q.sizeMax !== null;

export const run = (index, q) => {
  const t0 = performance.now();
  const parsed = parse(q.text, q.matchCase);
  const now = Date.now();
  let re = null;
  let error = null;
  if (q.regex && q.text.trim()) {
    try {
      re = new RegExp(q.text.trim(), q.matchCase ? "" : "i");
    } catch (err) {
      error = "Invalid regex: " + err.message;
    }
  }
  const nothing = !re && !error && !parsed.terms.length && !parsed.exts.length && !parsed.onlyFiles && !parsed.onlyDirs;
  if (error || (nothing && !hasFilters(q))) {
    return { hits: [], ms: performance.now() - t0, error };
  }
  const sizeActive = q.sizeMin !== null || q.sizeMax !== null;
  const scored = [];
  for (const e of index) {
    if (q.types.length && !q.types.includes(e.cat)) continue;
    const ageDays = (now - e.mtime) / 86400000;
    if (q.minDays !== null && ageDays > q.minDays) continue;
    if (q.maxDays !== null && ageDays < q.maxDays) continue;
    const isDir = e.cat === "Folders";
    if (sizeActive && (isDir || (q.sizeMin !== null && e.size < q.sizeMin) || (q.sizeMax !== null && e.size > q.sizeMax))) continue;
    if ((parsed.onlyFiles && isDir) || (parsed.onlyDirs && !isDir)) continue;
    if (parsed.exts.length && !parsed.exts.some((x) => e.lc.endsWith(x))) continue;
    const name = q.matchCase ? e.name : e.lc;
    const dir = q.matchCase ? e.dir : e.dirLc;
    if (re) {
      const target = q.path ? dir + "\\" + name : name;
      if (!re.test(target)) continue;
    } else {
      let ok = true;
      for (const t of parsed.terms) {
        if (/[\\/]/.test(t)) {
          if (!(dir + "\\" + name).includes(t)) ok = false;
        } else if (!name.includes(t) && !(q.path && dir.includes(t))) ok = false;
        if (!ok) break;
      }
      if (!ok) continue;
    }
    let key;
    if (q.sort === "size") key = -e.size;
    else if (q.sort === "date") key = -e.mtime;
    else if (q.sort === "name") key = 0;
    else if (!re && parsed.terms.length) key = rankClass(name, parsed.terms[0]) * 1e6 + name.length;
    else if (!re) key = -e.mtime;
    else key = name.length;
    scored.push([key, e]);
  }
  if (q.sort === "name") scored.sort((a, b) => a[1].lc.localeCompare(b[1].lc));
  else scored.sort((a, b) => a[0] - b[0]);
  return {
    hits: scored.map((s) => ({ ...s[1], rank: !re && parsed.terms.length ? rankClass(q.matchCase ? s[1].name : s[1].lc, parsed.terms[0]) : null })),
    ms: performance.now() - t0,
    error
  };
};

export const timeParts = (ms) => {
  if (ms < 1) return [String(Math.round(ms * 1000)), "µs"];
  if (ms < 10) return [ms.toFixed(2), "ms"];
  if (ms < 1000) return [ms.toFixed(1), "ms"];
  return [(ms / 1000).toFixed(2), "s"];
};

export const fmtSize = (b) => {
  if (!b) return "";
  if (b < 1024) return `${b} B`;
  if (b < 1048576) return `${(b / 1024).toFixed(0)} KB`;
  if (b < 1073741824) return `${(b / 1048576).toFixed(1)} MB`;
  return `${(b / 1073741824).toFixed(2)} GB`;
};

export const fmtDate = (t) => {
  const d = new Date(t);
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
};

export const highlight = (name, terms) => {
  const lc = name.toLowerCase();
  const marks = new Array(name.length).fill(false);
  for (const t of terms) {
    if (!t || /[\\/]/.test(t)) continue;
    let from = 0;
    for (;;) {
      const p = lc.indexOf(t.toLowerCase(), from);
      if (p < 0) break;
      for (let i = p; i < p + t.length; i++) marks[i] = true;
      from = p + t.length;
    }
  }
  const parts = [];
  let i = 0;
  while (i < name.length) {
    let j = i;
    while (j < name.length && marks[j] === marks[i]) j++;
    parts.push({ text: name.slice(i, j), hit: marks[i] });
    i = j;
  }
  return parts;
};

export const displayTerms = (text) =>
  tokenize(text)
    .map((t) => t.toLowerCase())
    .filter((t) => !t.startsWith("ext:") && t !== "file:" && t !== "folder:" && t !== "dir:");
