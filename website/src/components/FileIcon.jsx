const tones = {
  Folders: "#f5b840",
  Documents: "#5b9dff",
  Images: "#34d399",
  Video: "#f472b6",
  Audio: "#a78bfa",
  Archives: "#fb923c",
  Code: "#22d3ee",
  Apps: "#f87171",
  Other: "#94a3b8"
};

export default function FileIcon({ cat, size = 22 }) {
  const c = tones[cat] || tones.Other;
  if (cat === "Folders") {
    return (
      <svg width={size} height={size} viewBox="0 0 24 24" aria-hidden="true" focusable="false">
        <path d="M2.5 6.5a2 2 0 0 1 2-2h4.6l2 2.2h8.4a2 2 0 0 1 2 2v8.8a2 2 0 0 1-2 2h-15a2 2 0 0 1-2-2z" fill={c} opacity="0.9" />
        <path d="M2.5 9.5h19v8.3a2 2 0 0 1-2 2h-15a2 2 0 0 1-2-2z" fill={c} />
      </svg>
    );
  }
  const glyph = {
    Documents: <path d="M8 12h8M8 15h8M8 9h4" stroke="#0b0d14" strokeWidth="1.4" strokeLinecap="round" />,
    Images: <path d="M7 16l3.2-3.6 2.4 2.4 2-2.4L17 16zM9 9.6a1 1 0 1 0 0 .01" stroke="#0b0d14" strokeWidth="1.4" strokeLinejoin="round" fill="#0b0d14" />,
    Video: <path d="M10 9l5 3-5 3z" fill="#0b0d14" />,
    Audio: <path d="M10 15.5V9.5l5-1v6M10 15.5a1.4 1.4 0 1 1-1.4-1.4M15 14.5a1.4 1.4 0 1 1-1.4-1.4" stroke="#0b0d14" strokeWidth="1.3" fill="none" strokeLinecap="round" />,
    Archives: <path d="M12 7v9M10.5 8.5h3M10.5 11h3M10.5 13.5h3" stroke="#0b0d14" strokeWidth="1.4" strokeLinecap="round" />,
    Code: <path d="M10 9l-3 3 3 3M14 9l3 3-3 3" stroke="#0b0d14" strokeWidth="1.5" fill="none" strokeLinecap="round" strokeLinejoin="round" />,
    Apps: <path d="M8.5 8.5h3v3h-3zM12.5 8.5h3v3h-3zM8.5 12.5h3v3h-3zM12.5 12.5h3v3h-3z" fill="#0b0d14" />,
    Other: <path d="M9 12h6" stroke="#0b0d14" strokeWidth="1.5" strokeLinecap="round" />
  }[cat] || null;
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" aria-hidden="true" focusable="false">
      <path d="M6 2.5h8l5 5v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2v-15a2 2 0 0 1 2-2z" fill={c} />
      <path d="M14 2.5v4a1 1 0 0 0 1 1h4" fill="#ffffff" opacity="0.35" />
      {glyph}
    </svg>
  );
}
