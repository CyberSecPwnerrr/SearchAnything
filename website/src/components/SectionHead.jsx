import Reveal from "./Reveal.jsx";

export default function SectionHead({ id, kicker, title, children }) {
  return (
    <Reveal className="sec-head">
      <p className="kicker">{kicker}</p>
      <h2 id={id}>{title}</h2>
      {children && <p className="sec-lead">{children}</p>}
    </Reveal>
  );
}
