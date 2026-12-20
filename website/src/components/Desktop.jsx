import Reveal from "./Reveal.jsx";
import SectionHead from "./SectionHead.jsx";

const items = [
  ["Custom borderless window", "SearchAnything draws its own title bar, window controls and rounded corners, and you can drag it from the sidebar logo or top bar."],
  ["Startup splash", "A typed-logo splash plays when the app opens."],
  ["Animated closing", "A CRT-style close animation plays when you quit."],
  ["Shrink to tray", "Minimizing shrinks the window into the system tray. Turn on Close button minimizes to tray to keep it running."],
  ["System tray", "Tray integration works on Windows and macOS. On Linux the minimize button simply minimizes."],
  ["Drawn file and folder icons", "Vector folder icons and per-type file icons for documents, images, audio, video, archives, code and apps."],
  ["Keyboard first", "Move, open, reveal, copy, filter, switch theme and rescan without touching the mouse."],
  ["Animations are optional", "One switch in Settings turns off the splash, close, tray and theme effects."]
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
          Built with egui and drawn entirely by the app, so every animation and control is consistent across themes.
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
