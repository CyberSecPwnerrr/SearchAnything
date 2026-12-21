import { useState } from "react";
import AppWindow from "./AppWindow.jsx";
import Reveal from "./Reveal.jsx";
import SectionHead from "./SectionHead.jsx";

const tabs = [
  { id: "search", label: "Search", props: { initialQuery: "report" }, text: "Live results with highlighted matches, size and modified columns, and the search time in the bar. Use ↑ ↓ to move, or right-click a result." },
  { id: "filters", label: "Filters", props: { initialQuery: "", initialFilters: true }, text: "The filter dropdown groups file types, options, date, sort order and size. Plugin presets appear at the bottom." },
  { id: "disk", label: "Disk usage", props: { initialPage: "disk" }, text: "Pick a drive, drill into folders, and switch between largest files, folders and a treemap. Right-click a folder to exclude it from the index." },
  { id: "cleaner", label: "AnythingCleaner", props: { initialPage: "tool" }, text: "Choose a preset or tick tasks, press Scan, then Clean now and confirm. This preview animates the flow and deletes nothing." },
  { id: "themes", label: "Themes", props: { initialPage: "settings" }, text: "Click a theme and the new colours splash out from your cursor. Theme files and plugin themes appear next to the built-in ones." },
  { id: "plugins", label: "Plugins", props: { initialPage: "plugins" }, text: "Every plugin can be switched on or off. Turn Example off and its right-click actions, keywords, filter presets and theme disappear." }
];

export default function Showcase() {
  const [tab, setTab] = useState("search");
  const [skin, setSkin] = useState("Obsidian");
  const current = tabs.find((t) => t.id === tab);
  return (
    <section className="section" id="showcase" aria-labelledby="showcase-title">
      <div className="wrap">
        <SectionHead id="showcase-title" kicker="Application preview" title="The real interface, recreated in your browser">
          This preview is rebuilt from the application's own layout, labels and theme colours. It runs on a small sample index, not on your files.
        </SectionHead>
        <Reveal>
          <div className="tabs" role="tablist" aria-label="Preview views">
            {tabs.map((t) => (
              <button key={t.id} role="tab" type="button" id={`tab-${t.id}`} aria-selected={tab === t.id} aria-controls="showcase-panel" className={tab === t.id ? "is-on" : ""} onClick={() => setTab(t.id)}>
                {t.label}
              </button>
            ))}
          </div>
          <p className="tab-text" aria-live="polite">{current.text}</p>
          <div className="show-stage" id="showcase-panel" role="tabpanel" aria-labelledby={`tab-${tab}`}>
            <div className="show-tilt">
              <AppWindow key={tab} skinName={skin} onSkin={setSkin} label={`${current.label} view of the SearchAnything preview`} {...current.props} />
            </div>
          </div>
        </Reveal>
      </div>
    </section>
  );
}
