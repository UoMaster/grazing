import { useEffect, useRef } from 'react';
import { useReducedMotion } from '../hooks/useReducedMotion';
import { useI18n } from '../i18n';
import { countTo, q, qa, Run, sleep } from '../lib/anim';
import type { SceneProps } from './types';

export function DoctorScene({ active, playKey }: SceneProps) {
  const { t } = useI18n();
  const copy = t.scenes.doctor;
  const root = useRef<HTMLDivElement>(null);
  const reduced = useReducedMotion();

  useEffect(() => {
    const node = root.current;
    if (!node || !active) return;
    const cards = qa<HTMLElement>(node, '.proj-card');
    const count = q<HTMLElement>(node, '[data-count]');
    for (const card of cards) card.classList.remove('is-on');
    if (count) count.textContent = '0';

    if (reduced) {
      for (const card of cards) card.classList.add('is-on');
      if (count) count.textContent = '3';
      return;
    }

    const run = new Run();
    void (async () => {
      await sleep(180, run);
      for (const card of cards) {
        card.classList.add('is-on');
        await sleep(320, run);
      }
      if (count) await countTo(count, 3, run, 400);
    })().catch(() => {});
    return () => run.cancel();
  }, [active, playKey, reduced]);

  return (
    <div className="scene scene-doctor" ref={root}>
      <div className="doctor-path">
        <span className="path-icon">▸</span> ~/Code/apps
        <span className="path-sub">{copy.scanning}</span>
      </div>
      <div className="scan-meter" aria-hidden="true">
        <span />
      </div>
      <div className="proj-grid">
        <div className="proj-card">
          <div className="proj-head">
            <span className="proj-dot ok" />
            <b>api</b>
            <em>{copy.git}</em>
          </div>
          <div className="proj-meta">
            <span>{copy.branch}</span>
            <code>main</code>
          </div>
          <div className="proj-status ok">{copy.clean}</div>
        </div>
        <div className="proj-card">
          <div className="proj-head">
            <span className="proj-dot warn" />
            <b>web</b>
            <em>{copy.git}</em>
          </div>
          <div className="proj-meta">
            <span>{copy.branch}</span>
            <code>dev</code>
          </div>
          <div className="proj-status warn">{copy.changes}</div>
        </div>
        <div className="proj-card">
          <div className="proj-head">
            <span className="proj-dot bad" />
            <b>docs</b>
            <em>{copy.git}</em>
          </div>
          <div className="proj-meta">
            <span>{copy.branch}</span>
            <code>—</code>
          </div>
          <div className="proj-status bad">{copy.noCommits}</div>
        </div>
      </div>
      <div className="scene-summary">
        <span className="check">✓</span> <b data-count>0</b> {copy.projects} <span className="sep">·</span> api, web, docs{' '}
        <span className="sep">·</span> <span className="warn">{copy.needsCommit}</span>
      </div>
    </div>
  );
}
