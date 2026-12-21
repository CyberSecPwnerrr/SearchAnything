import { site } from "../config.js";
import Logo from "./Logo.jsx";

export default function Footer() {
  return (
    <footer className="footer">
      <div className="wrap foot-inner">
        <div className="foot-brand">
          <Logo size={22} color="var(--accent)" />
          <div>
            <strong>SearchAnything</strong>
            <span>An independent, source-available project by <a href={site.profile} target="_blank" rel="noreferrer">{site.author}</a></span>
          </div>
        </div>
        <nav aria-label="Project links">
          <a href={site.repo} target="_blank" rel="noreferrer">GitHub</a>
          <a href={site.releases} target="_blank" rel="noreferrer">Releases</a>
          <a href={site.pluginDocs} target="_blank" rel="noreferrer">Plugin guide</a>
          <a href={site.issues} target="_blank" rel="noreferrer">Issues</a>
          <a href={site.license} target="_blank" rel="noreferrer">PolyForm Noncommercial 1.0.0</a>
        </nav>
      </div>
      <div className="wrap foot-base">
        <span>Copyright © 2026 {site.author}. Released under the PolyForm Noncommercial License 1.0.0.</span>
        <span>v{site.version}</span>
      </div>
    </footer>
  );
}
