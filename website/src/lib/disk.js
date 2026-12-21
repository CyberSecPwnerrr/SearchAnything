const sep = "\\";

export const lower = (s) => s.toLowerCase().replace(/\//g, sep);

export const trimRoot = (s) => (s.length > 3 && s.endsWith(sep) ? s.slice(0, -1) : s);

export const isUnder = (dir, scope) => {
  const d = lower(trimRoot(dir));
  const s = lower(trimRoot(scope));
  if (d === s) return true;
  const prefix = s.endsWith(sep) ? s : s + sep;
  return d.startsWith(prefix);
};

export const isExcluded = (dir, excluded) => excluded.some((e) => isUnder(dir, e));

export const parentOf = (scope) => {
  const t = trimRoot(scope);
  const i = t.lastIndexOf(sep);
  if (i <= 2) return t.slice(0, 3);
  return t.slice(0, i);
};

export const isRoot = (scope) => trimRoot(scope).length <= 3;

export const analyze = (entries, scope) => {
  const files = [];
  const folders = new Map();
  let direct = { bytes: 0, count: 0 };
  let total = 0;
  const base = trimRoot(scope);
  const baseLen = (base.endsWith(sep) ? base : base + sep).length;
  for (const e of entries) {
    if (e.cat === "Folders" || !isUnder(e.dir, scope)) continue;
    total += e.size;
    files.push(e);
    const rel = trimRoot(e.dir).length >= baseLen ? trimRoot(e.dir).slice(baseLen) : "";
    if (!rel) {
      direct = { bytes: direct.bytes + e.size, count: direct.count + 1 };
      continue;
    }
    const first = rel.split(sep)[0];
    const path = (base.endsWith(sep) ? base : base + sep) + first;
    const cur = folders.get(path) || { name: first, path, bytes: 0, count: 0 };
    cur.bytes += e.size;
    cur.count += 1;
    folders.set(path, cur);
  }
  files.sort((a, b) => b.size - a.size);
  const rows = [...folders.values()].sort((a, b) => b.bytes - a.bytes);
  return { total, files, rows, direct };
};

export const layout = (items, x, y, w, h, out = []) => {
  if (!items.length) return out;
  if (items.length === 1) {
    out.push({ ...items[0], x, y, w, h });
    return out;
  }
  const sum = items.reduce((a, b) => a + b.value, 0);
  let acc = 0;
  let cut = 1;
  for (let i = 0; i < items.length - 1; i++) {
    acc += items[i].value;
    cut = i + 1;
    if (acc >= sum / 2) break;
  }
  const a = items.slice(0, cut);
  const b = items.slice(cut);
  const fa = a.reduce((s, i) => s + i.value, 0) / sum;
  if (w >= h) {
    layout(a, x, y, w * fa, h, out);
    layout(b, x + w * fa, y, w * (1 - fa), h, out);
  } else {
    layout(a, x, y, w, h * fa, out);
    layout(b, x, y + h * fa, w, h * (1 - fa), out);
  }
  return out;
};

export const humanBytes = (b) => {
  if (b < 1024) return `${Math.round(b)} B`;
  if (b < 1048576) return `${(b / 1024).toFixed(0)} KB`;
  if (b < 1073741824) return `${(b / 1048576).toFixed(1)} MB`;
  return `${(b / 1073741824).toFixed(1)} GB`;
};

export const joinPath = (dir, name) => (dir.endsWith(sep) ? dir + name : dir + sep + name);
