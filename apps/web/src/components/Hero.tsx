import { useEffect, useRef, useState } from 'react';
import { useInView } from '../hooks/useInView';
import { useReducedMotion } from '../hooks/useReducedMotion';
import { useI18n } from '../i18n';
import { countTo, q, qa, Run, sleep, typeText } from '../lib/anim';
import { ArrowRight, GitHubIcon } from './Icons';
import { InstallBar } from './InstallBar';

const install = 'cargo install --git https://github.com/UoMaster/grazing --locked';
const command =
  'grazing create checkout --dir ~/Code/apps \\\n  --project api --project web --project db \\\n  --base web=dev';

function Ripples() {
  return (
    <svg viewBox="0 0 800 800" aria-hidden="true">
      <g transform="rotate(-11 400 400)">
        <ellipse cx="400" cy="400" rx="108" ry="74" />
        <ellipse cx="400" cy="400" rx="186" ry="132" />
        <ellipse cx="400" cy="400" rx="278" ry="200" />
        <ellipse cx="400" cy="400" rx="382" ry="278" />
        <ellipse cx="400" cy="400" rx="498" ry="366" />
      </g>
    </svg>
  );
}

export function Hero() {
  const { t } = useI18n();
  const { ref: sectionRef, inView } = useInView<HTMLElement>({ threshold: 0.18 });
  const stageRef = useRef<HTMLDivElement>(null);
  const commandRef = useRef<HTMLElement>(null);
  const reduced = useReducedMotion();
  const [replayKey, setReplayKey] = useState(0);

  useEffect(() => {
    const stage = stageRef.current;
    const commandNode = commandRef.current;
    if (!stage || !commandNode) return;
    const nodes = qa<HTMLElement>(stage, '[data-node]');
    const outs = qa<HTMLElement>(stage, '[data-out]');
    const count = q<HTMLElement>(stage, '[data-count]');

    const reset = () => {
      stage.classList.remove('is-live', 'is-done');
      commandNode.textContent = '';
      for (const node of nodes) node.classList.remove('is-on');
      for (const out of outs) out.classList.remove('is-on');
      if (count) count.textContent = '0';
    };

    reset();
    if (!inView) return;

    if (reduced) {
      commandNode.textContent = command;
      stage.classList.add('is-live', 'is-done');
      for (const node of nodes) node.classList.add('is-on');
      for (const out of outs) out.classList.add('is-on');
      if (count) count.textContent = '3';
      return;
    }

    const run = new Run();
    void (async () => {
      while (!run.cancelled) {
        reset();
        await typeText(commandNode, command, run, 8);
        await sleep(160, run);
        stage.classList.add('is-live');
        for (const node of nodes) {
          node.classList.add('is-on');
          await sleep(130, run);
        }
        await sleep(480, run);
        if (count) await countTo(count, 3, run, 420);
        for (const out of outs) {
          out.classList.add('is-on');
          await sleep(170, run);
        }
        stage.classList.add('is-done');
        await sleep(5200, run);
        reset();
        await sleep(300, run);
      }
    })().catch(() => {});

    return () => run.cancel();
  }, [inView, reduced, replayKey]);

  return (
    <section className="hero" id="top" ref={sectionRef}>
      <div className="hero-ripples" aria-hidden="true">
        <Ripples />
      </div>
      <div className="container">
        <div className="hero-grid">
          <div className="hero-copy">
            <div className="eyebrow">
              {t.hero.eyebrow} <span className="sep">/</span>
              <span className="muted">{t.hero.platform}</span>
            </div>
            <h1>
              <span className="line">{t.hero.lines[0]}</span>
              <span className="line accent">{t.hero.lines[1]}</span>
              <span className="line">{t.hero.lines[2]}</span>
            </h1>
            <p className="lede">
              {t.hero.ledeBefore}
              <b>{t.hero.ledeStrong}</b>
              {t.hero.ledeAfter}
            </p>
            <div className="hero-install">
              <InstallBar command={install} />
            </div>
            <div className="hero-actions">
              <a className="btn btn-accent cut" href="#commands">
                {t.hero.watch} <ArrowRight />
              </a>
              <a className="btn btn-ghost cut" href="https://github.com/UoMaster/grazing" target="_blank" rel="noreferrer">
                <GitHubIcon /> {t.common.github}
              </a>
            </div>
            <ul className="hero-meta">
              {t.hero.meta.map((item) => (
                <li key={item}>{item}</li>
              ))}
            </ul>
          </div>

          <div className="hero-stage-wrap">
            <div className="hero-stage" ref={stageRef}>
              <div className="stage-chrome">
                <span className="dots" aria-hidden="true">
                  <i />
                  <i />
                  <i />
                </span>
                <span className="stage-chrome-title">{t.hero.chrome}</span>
                <button type="button" className="replay" onClick={() => setReplayKey((value) => value + 1)}>
                  {t.common.replay} ↻
                </button>
              </div>

              <div className="hero-command">
                <span className="prompt" aria-hidden="true">
                  $
                </span>
                <code ref={commandRef} />
              </div>

              <div className="hero-map">
                <div className="map-source">
                  <div className="map-node" data-node="api">
                    <span className="node-dot" />
                    <b>api</b>
                    <em>main</em>
                  </div>
                  <div className="map-node" data-node="web">
                    <span className="node-dot" />
                    <b>web</b>
                    <em>dev</em>
                  </div>
                  <div className="map-node" data-node="db">
                    <span className="node-dot" />
                    <b>db</b>
                    <em>main</em>
                  </div>
                </div>
                <svg className="map-wires" viewBox="0 0 100 180" preserveAspectRatio="none" aria-hidden="true">
                  <path d="M0 30 C 50 30, 50 90, 100 90" />
                  <path d="M0 90 L 100 90" />
                  <path d="M0 150 C 50 150, 50 90, 100 90" />
                  <circle cx="100" cy="90" r="3" />
                </svg>
                <div className="map-target" data-target>
                  <span className="target-kicker">{t.hero.workspace}</span>
                  <b>apps/checkout</b>
                  <span className="branch-pill">checkout</span>
                  <em>
                    <b data-count>0</b> {t.hero.worktrees}
                  </em>
                </div>
              </div>

              <div className="hero-output">
                <div className="hero-out-line" data-out>
                  <span className="ok">✓</span> {t.hero.created}
                </div>
                <div className="hero-out-line" data-out>
                  <span className="ok">✓</span> {t.hero.copied}
                </div>
              </div>

              <div className="hero-status">
                <span className="status-dot" /> {t.hero.synced} <span className="dim">·</span>
                <code>~/.grazing/workspace.json</code>
              </div>
            </div>
            <div className="hero-caption">
              <b>{t.hero.fig}</b> {t.hero.figCaption}
            </div>
          </div>
        </div>
      </div>
    </section>
  );
}
