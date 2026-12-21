const hex = (h) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16));
const toHex = (c) => "#" + c.map((v) => v.toString(16).padStart(2, "0")).join("");

export const mix = (a, b, t) => {
  const x = hex(a);
  const y = hex(b);
  return toHex(x.map((v, i) => Math.trunc(v + (y[i] - v) * t)));
};

export const builtInSkins = [
  { name: "Obsidian", dark: true, bg: "#08080b", panel: "#0e0e12", elevated: "#16161c", hover: "#202028", border: "#262630", accent: "#2979ff", accent2: "#00c8ff", text: "#f0f2f8", sub: "#8c92a2" },
  { name: "Midnight", dark: true, bg: "#0c0e1a", panel: "#131626", elevated: "#1c2034", hover: "#242942", border: "#2c3250", accent: "#7aa2ff", accent2: "#bb86fc", text: "#e6e9f5", sub: "#8c94b4" },
  { name: "Cyber Green", dark: true, bg: "#040806", panel: "#09100c", elevated: "#0f1a14", hover: "#16281f", border: "#1c3e2e", accent: "#00ff88", accent2: "#00c8ff", text: "#d2ffe6", sub: "#699e84" },
  { name: "Dracula", dark: true, bg: "#1e1f29", panel: "#282a36", elevated: "#343746", hover: "#3e4254", border: "#44475a", accent: "#bd93f9", accent2: "#ff79c6", text: "#f8f8f2", sub: "#969bb9" },
  { name: "Ocean", dark: true, bg: "#07121c", panel: "#0c1e2c", elevated: "#122a3c", hover: "#18364c", border: "#1e425a", accent: "#38bdf8", accent2: "#2dd4bf", text: "#e0f2fe", sub: "#7da0b9" },
  { name: "Sunset", dark: true, bg: "#160c12", panel: "#24141c", elevated: "#341c26", hover: "#422431", border: "#522c3a", accent: "#fb7185", accent2: "#fbbf24", text: "#ffebee", sub: "#be919b" },
  { name: "Daylight", dark: false, bg: "#f0f2f9", panel: "#ffffff", elevated: "#eceff7", hover: "#e2e6f3", border: "#d4daea", accent: "#4f46e5", accent2: "#0ea5e9", text: "#181c2d", sub: "#646c87" }
];

export const fromDef = (d) => {
  const dark = d.dark ?? true;
  const text = d.text ?? (dark ? "#ebeef5" : "#181c2d");
  const pick = (v, f) => v ?? f;
  return {
    name: d.name,
    dark,
    bg: d.bg,
    panel: pick(d.panel, mix(d.bg, text, 0.04)),
    elevated: pick(d.elevated, mix(d.bg, text, 0.08)),
    hover: pick(d.hover, mix(d.bg, text, 0.13)),
    border: pick(d.border, mix(d.bg, text, 0.16)),
    accent: d.accent,
    accent2: pick(d.accent2, d.accent),
    text,
    sub: pick(d.sub, mix(text, d.bg, 0.45))
  };
};

export const cssSkins = [
  fromDef({ name: "Example Theme", dark: true, bg: "#0b0f14", panel: "#11171f", elevated: "#19212c", hover: "#223041", border: "#2a3a4d", accent: "#4cc9f0", accent2: "#f72585", text: "#e6edf3", sub: "#8b9bb0" }),
  fromDef({ name: "Hacker Terminal", dark: true, bg: "#000000", accent: "#39ff14", text: "#b6ffb0" }),
  fromDef({ name: "Neon Pink", dark: true, bg: "#0b0610", panel: "#130a1b", elevated: "#1d1029", hover: "#291639", border: "#3a1d52", accent: "#ff2d95", accent2: "#a855f7", text: "#fdeaff", sub: "#b48ac8" }),
  fromDef({ name: "Solar Gold", dark: true, bg: "#0e0b05", accent: "#ffb000", accent2: "#ff6a00", text: "#fff3d6" }),
  fromDef({ name: "Paper Light", dark: false, bg: "#f7f4ee", panel: "#ffffff", accent: "#c2410c", accent2: "#0d9488", text: "#292524" })
];

export const pluginSkins = [
  fromDef({ name: "Example Violet", dark: true, bg: "#0d0a14", accent: "#a78bfa", accent2: "#f472b6", text: "#ede9fe" })
];

export const skinVars = (s) => ({
  "--w-bg": s.bg,
  "--w-panel": s.panel,
  "--w-elev": s.elevated,
  "--w-hover": s.hover,
  "--w-border": s.border,
  "--w-accent": s.accent,
  "--w-accent2": s.accent2,
  "--w-text": s.text,
  "--w-sub": s.sub
});
