import { useEffect, useRef } from 'react';
import { useReducedMotion } from '../hooks/useReducedMotion';
import { useI18n } from '../i18n';
import { q, qa, Run, sleep } from '../lib/anim';
import type { SceneProps } from './types';

export function CreateScene({ active, playKey }: SceneProps) {
  const { t } = useI18n();
  const copy = t.scenes.create;
  const root = useRef<HTMLDivElement>(null);
  const reduced = useReducedMotion();

  useEffect(() => {
    const node = root.current;
    if (!node || !active) return;
    const sources = qa<HTMLElement>(node, '[data-source]');
    const rows = qa<HTMLElement>(node, '[data-row]');
    const arrow = q<HTMLElement>(node, '[data-arrow]');
    const foot = q<HTMLElement>(node, '[data-foot]');

    for (const source of sources) source.classList.remove('is-on', 'is-picked');
    for (const row of rows) row.classList.remove('is-on');
    arrow?.classList.remove('is-on');
    foot?.classList.remove('is-on');

    if (reduced) {
      for (const source of sources) source.classList.add('is-on', 'is-picked');
      for (const row of rows) row.classList.add('is-on');
      arrow?.classList.add('is-on');
      foot?.classList.add('is-on');
      return;
    }

    const run = new Run();
    void (async () => {
      await sleep(180, run);
      for (const source of sources) {
        source.classList.add('is-on');
        await sleep(130, run);
      }
      await sleep(120, run);
      for (const source of sources) {
        source.classList.add('is-picked');
        await sleep(110, run);
      }
      arrow?.classList.add('is-on');
      await sleep(160, run);
      for (const row of rows) {
        row.classList.add('is-on');
        await sleep(200, run);
      }
      foot?.classList.add('is-on');
    })().catch(() => {});
    return () => run.cancel();
  }, [active, playKey, reduced]);

  return (
    <div className="scene scene-create" ref={root}>
      <div className="create-grid">
        <div className="scene-panel">
          <div className="panel-label">
            {copy.source} <b>~/Code/apps</b>
          </div>
          <div className="source-item" data-source>
            <span className="dot" />
            <b>api</b>
            <em>main</em>
            <span className="pick" />
          </div>
          <div className="source-item" data-source>
            <span className="dot" />
            <b>web</b>
            <em>dev</em>
            <span className="pick" />
          </div>
          <div className="source-item" data-source>
            <span className="dot" />
            <b>db</b>
            <em>main</em>
            <span className="pick" />
          </div>
        </div>

        <div className="create-arrow" data-arrow aria-hidden="true">
          →
        </div>

        <div className="scene-panel">
          <div className="panel-label">
            {copy.workspace} <b>apps/checkout</b>
          </div>
          <div className="ws-root">
            <span className="folder">▾</span> checkout <span className="branch-pill">checkout</span>
          </div>
          <div className="ws-row agents" data-row>
            <span className="tree-line">├─</span>
            <span className="file">AGENTS.md</span>
            <em>{copy.copied}</em>
          </div>
          <div className="ws-row" data-row>
            <span className="tree-line">├─</span>
            <b>api</b>
            <span className="branch-pill">checkout</span>
            <em>{copy.from} main</em>
          </div>
          <div className="ws-row" data-row>
            <span className="tree-line">├─</span>
            <b>web</b>
            <span className="branch-pill">checkout</span>
            <em>{copy.from} dev</em>
          </div>
          <div className="ws-row" data-row>
            <span className="tree-line">└─</span>
            <b>db</b>
            <span className="branch-pill">checkout</span>
            <em>{copy.from} main</em>
          </div>
        </div>
      </div>
      <div className="create-foot" data-foot>
        <span className="check">✓</span> {copy.foot}
      </div>
    </div>
  );
}
