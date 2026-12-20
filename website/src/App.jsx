import Nav from "./components/Nav.jsx";
import Hero from "./components/Hero.jsx";
import Features from "./components/Features.jsx";
import HowItWorks from "./components/HowItWorks.jsx";
import Showcase from "./components/Showcase.jsx";
import PluginSystem from "./components/PluginSystem.jsx";
import Desktop from "./components/Desktop.jsx";
import Download from "./components/Download.jsx";
import Support from "./components/Support.jsx";
import Footer from "./components/Footer.jsx";

export default function App() {
  return (
    <>
      <a className="skip" href="#main">Skip to content</a>
      <Nav />
      <main id="main">
        <Hero />
        <Features />
        <HowItWorks />
        <Showcase />
        <PluginSystem />
        <Desktop />
        <Download />
        <Support />
      </main>
      <Footer />
    </>
  );
}
