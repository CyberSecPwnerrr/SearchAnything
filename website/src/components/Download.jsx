import { useState } from "react";
import { site } from "../config.js";
import Reveal from "./Reveal.jsx";
import SectionHead from "./SectionHead.jsx";
import { Check, Download as DownloadGlyph, External, Github } from "./Glyphs.jsx";

const build = `git clone https://github.com/CyberSecPwnerrr/SearchAnything
cd SearchAnything
cargo run --release`;

function Copy({ text, label }) {
  const [done, setDone] = useState(false);
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(text);
      setDone(true);
      window.setTimeout(() => setDone(false), 1800);
    } catch (err) {
      setDone(false);
    }
  };
  return (
    <button type="button" className="copy" onClick={copy} aria-label={label}>
      {done ? <><Check width={14} height={14} /> Copied</> : "Copy"}
    </button>
  );
}

export default function Download() {
  return (
    <section className="section" id="download" aria-labelledby="download-title">
      <div className="wrap">
        <SectionHead id="download-title" kicker="Download" title="Get SearchAnything">
          SearchAnything is free to use for noncommercial purposes, and the source code is available. Use a published release when one is available, or build it yourself in a few commands.
        </SectionHead>

        <div className="dl">
          <Reveal className="dl-main">
            <h3>Windows</h3>
            <ol className="dl-steps">
              <li>Download <code>SearchAnything.exe</code> from the latest release.</li>
              <li>Run it. On first start it offers to install into <code>C:\Program Files\SearchAnything</code> and adds Desktop and Start menu shortcuts. It is a single exe, not an installer.</li>
              <li>That is it. Updates arrive from this repository, and you can choose Not now to stay portable.</li>
            </ol>
            <div className="dl-actions">
              <a className="btn btn-primary" href={site.latest} target="_blank" rel="noreferrer">
                <DownloadGlyph width={18} height={18} /> Latest release
              </a>
              <a className="btn btn-ghost" href={site.sourceZip} target="_blank" rel="noreferrer">
                Source code (.zip)
              </a>
            </div>
            <p className="fine">
              Releases also include <code>SearchAnything-windows-x64.zip</code> with the exe, the <code>plugins</code> folder and the <code>themes</code> folder. Every push is built on GitHub Actions as a <code>SearchAnything-windows-x64</code> artifact, available from the <a href={site.actions} target="_blank" rel="noreferrer">Actions tab</a> when you are signed in to GitHub.
            </p>
            <h4>Requirements</h4>
            <ul className="ticks">
              <li>Windows 10 or Windows 11 with a GPU driver that supports OpenGL</li>
              <li>No administrator rights needed. Only installing into Program Files and cleaner tasks marked ADMIN ask for them</li>
              <li>No Rust toolchain needed for a release build</li>
              <li>Linux and macOS are not supported</li>
            </ul>
          </Reveal>

          <Reveal className="dl-build" delay={100}>
            <h3>Build from source</h3>
            <p>
              Install Rust from <a href={site.rustup} target="_blank" rel="noreferrer">rustup.rs</a>, then use Cargo. You can also double-click <code>build.bat</code>: it builds the app and puts <code>SearchAnything.exe</code>, <code>plugins</code> and <code>themes</code> into <code>dist/</code>.
            </p>
            <div className="code">
              <div className="code-bar"><i /><i /><i /><span>terminal</span><Copy text={build} label="Copy build commands" /></div>
              <pre tabIndex={0}><code>{build}</code></pre>
            </div>
            <p className="fine">
              rustup may ask you to install the Visual Studio C++ Build Tools. Accept it, because Rust needs them on Windows.
            </p>
            <a className="link-arrow" href={site.repo} target="_blank" rel="noreferrer">
              <Github width={16} height={16} /> Open the repository <External width={16} height={16} />
            </a>
          </Reveal>
        </div>
      </div>
    </section>
  );
}
