import { useState } from "react";
import { site } from "../config.js";
import Reveal from "./Reveal.jsx";
import SectionHead from "./SectionHead.jsx";
import { Check, Download as DownloadGlyph, External, Github } from "./Glyphs.jsx";

const build = `git clone https://github.com/CyberSecPwnerrr/SearchAnything
cd SearchAnything
cargo run --release`;

const linuxDeps = "sudo apt install libxkbcommon-dev libwayland-dev libx11-dev libgl1-mesa-dev";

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
            <p>
              Prebuilt Windows builds are listed on the GitHub Releases page when a release has been published. Keep <code>SearchAnything.exe</code> and its <code>plugins</code> folder side by side. There is no installer. If no release is listed yet, building from source takes a few minutes.
            </p>
            <div className="dl-actions">
              <a className="btn btn-primary" href={site.releases} target="_blank" rel="noreferrer">
                <DownloadGlyph width={18} height={18} /> GitHub Releases
              </a>
              <a className="btn btn-ghost" href={site.sourceZip} target="_blank" rel="noreferrer">
                Source code (.zip)
              </a>
            </div>
            <p className="fine">
              Every push is also built on GitHub Actions as a <code>SearchAnything-windows-x64</code> artifact, available from the <a href={site.actions} target="_blank" rel="noreferrer">Actions tab</a> when you are signed in to GitHub.
            </p>
            <h4>Requirements</h4>
            <ul className="ticks">
              <li>Windows with a GPU driver that supports OpenGL</li>
              <li>No Rust toolchain needed for a release build</li>
              <li>Linux and macOS: build from source (CI only packages Windows)</li>
            </ul>
          </Reveal>

          <Reveal className="dl-build" delay={100}>
            <h3>Build from source</h3>
            <p>
              Install Rust from <a href={site.rustup} target="_blank" rel="noreferrer">rustup.rs</a>, then use Cargo. On Windows you can double-click <code>build.bat</code> instead: it builds a release binary and places <code>SearchAnything.exe</code> and <code>plugins/</code> in <code>dist/</code>.
            </p>
            <div className="code">
              <div className="code-bar"><i /><i /><i /><span>terminal</span><Copy text={build} label="Copy build commands" /></div>
              <pre tabIndex={0}><code>{build}</code></pre>
            </div>
            <p className="fine">
              On Windows, rustup may ask you to install the Visual Studio C++ Build Tools. On Debian and Ubuntu you also need:
            </p>
            <div className="code code-sm">
              <div className="code-bar"><i /><i /><i /><span>linux dependencies</span><Copy text={linuxDeps} label="Copy Linux dependency command" /></div>
              <pre tabIndex={0}><code>{linuxDeps}</code></pre>
            </div>
            <a className="link-arrow" href={site.repo} target="_blank" rel="noreferrer">
              <Github width={16} height={16} /> Open the repository <External width={16} height={16} />
            </a>
          </Reveal>
        </div>
      </div>
    </section>
  );
}
