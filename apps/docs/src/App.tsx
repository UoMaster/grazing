import { useEffect } from 'react';
import { Agents } from './components/Agents';
import { Commands } from './components/Commands';
import { Core } from './components/Core';
import { End } from './components/End';
import { Features } from './components/Features';
import { Footer } from './components/Footer';
import { Hero } from './components/Hero';
import { Naming } from './components/Naming';
import { Nav } from './components/Nav';
import { Problem } from './components/Problem';
import { RuntimeSection } from './components/RuntimeSection';
import { Quickstart } from './components/Quickstart';
import { Stats } from './components/Stats';
import { WorkspaceLoop } from './components/WorkspaceLoop';
import { TuiPlayground } from './tui-demo/TuiPlayground';
import { useTheme } from './hooks/useTheme';
import { useI18n } from './i18n';

export default function App() {
  const { ground, setGround } = useTheme();
  const { t } = useI18n();

  useEffect(() => {
    const hash = window.location.hash;
    if (!hash) return;
    const id = decodeURIComponent(hash.slice(1));
    const timer = window.setTimeout(() => {
      document.getElementById(id)?.scrollIntoView({ block: 'start' });
    }, 80);
    return () => clearTimeout(timer);
  }, []);

  return (
    <div className="page">
      <a className="skip" href="#main">
        {t.common.skip}
      </a>
      <Nav ground={ground} onGround={setGround} />
      <main id="main" tabIndex={-1}>
        <Hero />
        <Stats />
        <TuiPlayground />
        <Problem />
        <Commands />
        <RuntimeSection />
        <WorkspaceLoop />
        <Naming />
        <Features />
        <Core />
        <Agents />
        <Quickstart />
        <End />
      </main>
      <Footer />
    </div>
  );
}
