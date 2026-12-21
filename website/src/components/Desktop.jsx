import Reveal from "./Reveal.jsx";
import SectionHead from "./SectionHead.jsx";

const items = [
  ["Custom borderless window", "SearchAnything draws its own title bar, window controls and rounded corners, and you can drag it from the sidebar logo or top bar."],
  ["Startup splash and close animation", "A typed-logo splash plays when the app opens and a CRT-style animation plays when you quit. A switch in Settings turns animations off."],
  ["Tray and single instance", "Minimize shrinks the window into the system tray, which has Show and Quit. Starting the app a second time just brings the running one back, with no splash."],
  ["Real file and folder icons", "Folder icons and per-type logos for Python, C, C++, C#, Java, Rust, Go, HTML, CSS, JS, TS, React, PHP, shell scripts, PDF, Office files, archives, keys and many more."],
  ["Exclude folders", "Keep folders out of the index from Settings, or right-click any result or disk row. Excluded folders are also left out of disk usage totals."],
  ["Auto-update", "On start the app checks GitHub releases and can download a new version, then restart into it with one click. Updates only come from this repository."],
  ["One exe, optional install", "SearchAnything is a single exe, not an installer. On first start it offers to install into Program Files with Desktop and Start menu shortcuts, or you can keep running it portable."],
  ["Personal touch", "The sidebar shows your Windows username, your Windows version and your profile picture when Windows has one."],
  ["Keyboard first", "Move, open, reveal, copy, filter, switch theme and rescan without touching the mouse."]
];

const keys = [
  ["↑ ↓ PgUp PgDn", "Move selection"],
  ["Enter", "Open"],
  ["Ctrl + Enter", "Reveal in file manager"],
  ["Ctrl + Shift + C", "Copy full path"],
  ["Ctrl + F", "Filter dropdown"],
  ["Ctrl + T", "Next theme"],
  ["F5", "Rescan drives"],
  ["Esc", "Close menu, clear query, minimize to tray"]
];

export default function Desktop() {
  return (
    <section className="section" id="desktop" aria-labelledby="desktop-title">
      <div className="wrap">
        <SectionHead id="desktop-title" kicker="Desktop experience" title="A utility that feels native to its own design">
          Built with egui and drawn entirely by the app, so every animation and control is consistent across themes. Windows is the supported platform.
        </SectionHead>
        <div className="desk">
          <ul className="desk-list">
            {items.map(([t, d], i) => (
              <Reveal as="li" key={t} delay={(i % 2) * 70}>
                <h3>{t}</h3>
                <p>{d}</p>
              </Reveal>
            ))}
          </ul>
          <Reveal className="keys" delay={100}>
            <h3>Keyboard shortcuts</h3>
            <table>
              <tbody>
                {keys.map(([k, a]) => (
                  <tr key={k}>
                    <th scope="row">{k.split(" + ").map((x, i, arr) => (<span key={x}><kbd>{x}</kbd>{i < arr.length - 1 ? " + " : ""}</span>))}</th>
                    <td>{a}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </Reveal>
        </div>
      </div>
    </section>
  );
}
