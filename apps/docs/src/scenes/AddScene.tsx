import { useEffect, useRef } from 'react';
import { useReducedMotion } from '../hooks/useReducedMotion';
import { useI18n } from '../i18n';
import { q, qa, Run, sleep } from '../lib/anim';
import type { SceneProps } from './types';

export function AddScene({ active, playKey }: SceneProps) {
  const { t } = useI18n();
  const copy = t.scenes.add;
  const root = useRef<HTMLDivElement>(null);
  const reduced = useReducedMotion();

  useEffect(() => {
    const node = root.current;
    if (!node || !active) return;
    const available = qa<HTMLElement>(node, '[data-avail]');
    const added = q<HTMLElement>(node, '[data-new]');
    const note = q<HTMLElement>(node, '[data-note]');
    const foot = q<HTMLElement>(node, '[data-foot]');

    for (const item of available) item.classList.remove('is-on', 'is-picked');
    added?.classList.remove('is-on');
    note?.classList.remove('is-on');
    foot?.classList.remove('is-on');

    if (reduced) {
      for (const item of available) item.classList.add('is-on');
      available[0]?.classList.add('is-picked');
      added?.classList.add('is-on');
      note?.classList.add('is-on');
      foot?.classList.add('is-on');
      return;
    }

    const run = new Run();
    void (async () => {
      await sleep(200, run);
      for (const item of available) {
        item.classList.add('is-on');
        await sleep(120, run);
      }
      await sleep(180, run);
      available[0]?.classList.add('is-picked');
      await sleep(260, run);
      added?.classList.add('is-on');
      await sleep(260, run);
      note?.classList.add('is-on');
      foot?.classList.add('is-on');
    })().catch(() => {});
    return () => run.cancel();
  }, [active, playKey, reduced]);

  return (
    <div className="scene scene-add" ref={root}>
      <div className="add-grid">
        <div className="scene-panel">
          <div className="panel-label">
            {copy.workspace} <b>apps/checkout</b>
          </div>
          <div className="ws-root">
            <span className="folder">▾</span> checkout <span className="branch-pill">checkout</span>
          </div>
          <div className="ws-row is-on">
            <span className="tree-line">├─</span>
            <b>api</b>
            <span className="branch-pill">checkout</span>
            <em>{copy.from} main</em>
          </div>
          <div className="ws-row is-on">
            <span className="tree-line">├─</span>
            <b>web</b>
            <span className="branch-pill">checkout</span>
            <em>{copy.from} dev</em>
          </div>
          <div className="ws-row is-new" data-new>
            <span className="tree-line">└─</span>
            <b>db</b>
            <span className="branch-pill">checkout</span>
            <em>{copy.from} origin/main</em>
          </div>
        </div>

        <div className="scene-panel">
          <div className="panel-label">
            {copy.available} <b>~/Code/apps</b>
          </div>
          <div className="avail-item" data-avail>
            <b>db</b>
            <em>origin/main</em>
            <span className="pick" />
          </div>
          <div className="avail-item" data-avail>
            <b>cache</b>
            <em>main</em>
            <span className="pick" />
          </div>
          <div className="avail-item" data-avail>
            <b>worker</b>
            <em>dev</em>
            <span className="pick" />
          </div>
          <div className="add-note" data-note>
            <b>{copy.added}</b> · {copy.total} · {copy.branch}
          </div>
        </div>
      </div>
      <div className="create-foot" data-foot>
        <span className="check">✓</span> {copy.foot}
      </div>
    </div>
  );
}
