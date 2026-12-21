import { site } from "../config.js";
import Reveal from "./Reveal.jsx";
import { Coffee, Star } from "./Glyphs.jsx";

export default function Support() {
  return (
    <section className="section support" id="support" aria-labelledby="support-title">
      <div className="wrap">
        <Reveal className="support-card">
          <div className="support-ico" aria-hidden="true"><Coffee width={26} height={26} /></div>
          <div className="support-copy">
            <h2 id="support-title">Support SearchAnything</h2>
            <p>
              SearchAnything is an independent, source-available project built with Rust. If you find it useful and want to support its continued development, consider buying me a coffee.
            </p>
            <p className="fine">Support is entirely optional. Every feature is available to everyone, and nothing is locked behind a donation. Starring the repository helps more people find it.</p>
          </div>
          <div className="support-actions">
            {site.kofiUrl && (
              <a className="btn btn-warm" href={site.kofiUrl} target="_blank" rel="noreferrer">
                <Coffee width={18} height={18} /> Buy Me a Coffee
              </a>
            )}
            <a className="btn btn-ghost" href={site.repo} target="_blank" rel="noreferrer">
              <Star width={18} height={18} /> Star on GitHub
            </a>
          </div>
        </Reveal>
      </div>
    </section>
  );
}
