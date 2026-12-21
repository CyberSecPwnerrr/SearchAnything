import { useEffect, useState } from "react";
import { site } from "../config.js";
import { useActiveSection } from "../lib/hooks.js";
import Logo from "./Logo.jsx";
import { Close, Github, Menu } from "./Glyphs.jsx";

const links = [
  ["features", "Features"],
  ["tools", "Disk and cleaner"],
  ["how-it-works", "How it works"],
  ["showcase", "Preview"],
  ["plugins", "Plugins and themes"],
  ["download", "Download"]
];

const ids = links.map((l) => l[0]);

export default function Nav() {
  const [open, setOpen] = useState(false);
  const [solid, setSolid] = useState(false);
  const active = useActiveSection(ids);

  useEffect(() => {
    const on = () => setSolid(window.scrollY > 12);
    on();
    window.addEventListener("scroll", on, { passive: true });
    return () => window.removeEventListener("scroll", on);
  }, []);

  useEffect(() => {
    const onKey = (e) => {
      if (e.key === "Escape") setOpen(false);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  return (
    <header className={`nav ${solid ? "is-solid" : ""} ${open ? "is-open" : ""}`}>
      <div className="wrap nav-inner">
        <a className="nav-brand" href="#top" aria-label="SearchAnything home" onClick={() => setOpen(false)}>
          <Logo size={26} color="var(--accent)" />
          <span>SearchAnything</span>
        </a>
        <nav className="nav-links" id="primary-nav" aria-label="Primary">
          {links.map(([id, text]) => (
            <a key={id} href={`#${id}`} className={active === id ? "is-active" : ""} aria-current={active === id ? "true" : undefined} onClick={() => setOpen(false)}>
              {text}
            </a>
          ))}
        </nav>
        <div className="nav-actions">
          <a className="btn btn-ghost btn-sm" href={site.repo} target="_blank" rel="noreferrer">
            <Github width={18} height={18} />
            <span>GitHub</span>
          </a>
          <button type="button" className="nav-toggle" aria-expanded={open} aria-controls="primary-nav" aria-label={open ? "Close menu" : "Open menu"} onClick={() => setOpen((v) => !v)}>
            {open ? <Close /> : <Menu />}
          </button>
        </div>
      </div>
    </header>
  );
}
