import Reveal from "./Reveal.jsx";
import SectionHead from "./SectionHead.jsx";

const lanes = [
  {
    id: "first",
    tone: "a",
    title: "First launch",
    sub: "No cache yet",
    nodes: ["Scan every drive with the OS directory API, skipping excluded folders", "Collect name, size, modified time and type", "Results stream in while the scan runs", "Index saved to disk as a cache"]
  },
  {
    id: "cached",
    tone: "b",
    title: "Cached startup",
    sub: "Every launch after that",
    nodes: ["Load the cached index from disk", "Search works immediately", "A background rescan starts"]
  },
  {
    id: "rescan",
    tone: "c",
    title: "Background rescan",
    sub: "After a cached start, or when you press F5",
    nodes: ["Scan drives again in the background", "Current index stays searchable", "Fresh data is swapped in", "Cache is updated"]
  }
];

const steps = [
  ["Scan", "SearchAnything scans available directories using the operating system's filesystem APIs. No administrator rights are needed, and folders you excluded are skipped.", "Indexing"],
  ["Index", "File information is collected and stored in an in-memory index of names, sizes, modified times and file types.", "Indexing"],
  ["Cache", "The index is cached on disk so it can be loaded quickly on subsequent launches.", "Startup"],
  ["Search", "When you type, the query is matched against the index using parallel searching and SIMD-accelerated substring matching.", "Every keystroke"],
  ["Narrow", "If the new query extends the previous one, only the previous hits are re-checked instead of the whole index.", "Every keystroke"],
  ["Rank and filter", "Results are ranked by relevance and filtered by the criteria you selected: type, date, size, options and sort order.", "Every keystroke"],
  ["Analyze", "The Disk usage page reads the same in-memory index to total up folders and find the largest files, so it needs no second scan.", "Disk usage"],
  ["Act", "Open a file, reveal it in the file manager, copy its path or name, exclude its folder, or run an action added by a plugin.", "Results"]
];

export default function HowItWorks() {
  return (
    <section className="section" id="how-it-works" aria-labelledby="how-title">
      <div className="wrap">
        <SectionHead id="how-title" kicker="How it works" title="One index, three ways to build it, instant ways to use it">
          Indexing is separate from searching. Once an index exists in memory, every query runs against it, not against your disk.
        </SectionHead>

        <div className="lanes">
          {lanes.map((l, li) => (
            <Reveal className={`lane lane-${l.tone}`} key={l.id} delay={li * 90}>
              <header>
                <h3>{l.title}</h3>
                <p>{l.sub}</p>
              </header>
              <ol>
                {l.nodes.map((n, i) => (
                  <li key={n} style={{ "--i": i }}>
                    <span className="node-dot" aria-hidden="true" />
                    {n}
                  </li>
                ))}
              </ol>
            </Reveal>
          ))}
        </div>

        <p className="honest">
          How long the first scan takes depends on your drives and how many files they hold. SearchAnything reads directories through the normal OS API, so it does not claim instant cold scans. The Settings page shows the duration of your own last full scan.
        </p>

        <ol className="steps">
          {steps.map(([t, d, tag], i) => (
            <Reveal as="li" className="step" key={t} delay={(i % 3) * 70}>
              <span className="step-n">{String(i + 1).padStart(2, "0")}</span>
              <div>
                <h3>{t}</h3>
                <p>{d}</p>
              </div>
              <span className="step-tag">{tag}</span>
            </Reveal>
          ))}
        </ol>
      </div>
    </section>
  );
}
