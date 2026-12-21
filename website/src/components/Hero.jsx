import { useEffect, useRef } from "react";
import { site } from "../config.js";
import { sampleIndex } from "../data/sample.js";
import { usePrefersReducedMotion } from "../lib/hooks.js";
import AppWindow from "./AppWindow.jsx";
import { Arrow, Download, Github } from "./Glyphs.jsx";

export default function Hero() {
  const stage = useRef(null);
  const reduced = usePrefersReducedMotion();

  useEffect(() => {
    const el = stage.current;
    if (!el || reduced) return undefined;
    let raf = 0;
    const set = (rx, ry, ty) => {
      el.style.setProperty("--rx", `${rx}deg`);
      el.style.setProperty("--ry", `${ry}deg`);
      el.style.setProperty("--ty", `${ty}px`);
    };
    const onMove = (e) => {
      cancelAnimationFrame(raf);
      raf = requestAnimationFrame(() => {
        const r = el.getBoundingClientRect();
        const x = (e.clientX - r.left) / r.width - 0.5;
        const y = (e.clientY - r.top) / r.height - 0.5;
        set(8 - y * 4, x * 5, 0);
      });
    };
    const onLeave = () => set(8, 0, 0);
    const onScroll = () => {
      cancelAnimationFrame(raf);
      raf = requestAnimationFrame(() => {
        const y = Math.min(window.scrollY, 600);
        el.style.setProperty("--ty", `${-y * 0.04}px`);
        el.style.setProperty("--rx", `${Math.max(0, 8 - y * 0.014)}deg`);
      });
    };
    el.addEventListener("pointermove", onMove);
    el.addEventListener("pointerleave", onLeave);
    window.addEventListener("scroll", onScroll, { passive: true });
    return () => {
      cancelAnimationFrame(raf);
      el.removeEventListener("pointermove", onMove);
      el.removeEventListener("pointerleave", onLeave);
      window.removeEventListener("scroll", onScroll);
    };
  }, [reduced]);

  return (
    <section className="hero" id="top" aria-labelledby="hero-title">
      <div className="hero-bg" aria-hidden="true">
        <span className="hero-glow" />
        <span className="hero-grid" />
        <span className="hero-beam" />
      </div>
      <div className="wrap hero-inner">
        <div className="hero-copy">
          <p className="eyebrow rise" style={{ "--i": 0 }}>
            <span className="dot" /> Source-available desktop app · Written in Rust
          </p>
          <h1 id="hero-title" className="rise" style={{ "--i": 1 }}>
            Find anything.
            <br />
            <span className="grad">Instantly.</span>
          </h1>
          <p className="lead rise" style={{ "--i": 2 }}>
            A blazing-fast, modern file searcher written in Rust. Search across your drives with real-time results, powerful filters and smart ranking, then see where your space went with disk usage analysis, free it with the built-in cleaner, and make it yours with themes and plugins.
          </p>
          <div className="hero-cta rise" style={{ "--i": 3 }}>
            <a className="btn btn-primary" href="#download">
              <Download width={18} height={18} />
              Download
            </a>
            <a className="btn btn-ghost" href={site.repo} target="_blank" rel="noreferrer">
              <Github width={18} height={18} />
              View on GitHub
              <Arrow width={16} height={16} className="btn-arrow" />
            </a>
          </div>
          <ul className="hero-meta rise" style={{ "--i": 4 }}>
            <li>Single exe, auto-updating</li>
            <li>PolyForm Noncommercial</li>
            <li>v{site.version}</li>
          </ul>
        </div>
        <div className="hero-stage rise" style={{ "--i": 3 }} ref={stage}>
          <div className="hero-tilt">
            <AppWindow initialQuery="report" label="Interactive SearchAnything preview" />
          </div>
          <p className="hero-note">
            Interactive preview of the desktop app over {sampleIndex.length} sample entries. Type, press ↑ ↓, open Filters, right-click a result, or explore Disk usage and AnythingCleaner in the sidebar. The timing shown is how long this demo took in your browser.
          </p>
        </div>
      </div>
    </section>
  );
}
