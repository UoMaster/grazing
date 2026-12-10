import { useEffect, useRef } from 'react';
import { useReducedMotion } from '../hooks/useReducedMotion';
import { useI18n } from '../i18n';
import { q, qa, Run, sleep } from '../lib/anim';
import type { SceneProps } from './types';

export function WsScene({ active, playKey }: SceneProps) {
  const { t } = useI18n();
  const copy = t.scenes.ws;
  const root = useRef<HTMLDivElement>(null);
  const reduced = useReducedMotion();

  useEffect(() => {
    const node = root.current;
    if (!node || !active) return;
    const items = qa<HTMLElement>(node, '[data-ws]');
    const detail = q<HTMLElement>(node, '[data-detail]');
    const rows = qa<HTMLElement>(node, '[data-detail-row]');
    const foot = q<HTMLElement>(node, '[data-foot]');

    for (const item of items) item.classList.remove('is-on', 'is-active');
    detail?.classList.remove('is-on');
    for (const row of rows) row.classList.remove('is-on');
    foot?.classList.remove('is-on');

    if (reduced) {
      for (const item of items) item.classList.add('is-on');
      items[0]?.classList.add('is-active');
      detail?.classList.add('is-on');
      for (const row of rows) row.classList.add('is-on');
      foot?.classList.add('is-on');
      return;
    }

    const run = new Run();
    void (async () => {
      await sleep(180, run);
      for (const item of items) {
        item.classList.add('is-on');
        await sleep(130, run);
      }
      items[0]?.classList.add('is-active');
      await sleep(220, run);
      detail?.classList.add('is-on');
      await sleep(260, run);
      for (const row of rows) {
        row.classList.add('is-on');
        await sleep(130, run);
      }
      foot?.classList.add('is-on');
    })().catch(() => {});
    return () => run.cancel();
  }, [active, playKey, reduced]);

  return (
    <div className="scene scene-ws" ref={root}>
      <div className="ws-grid">
        <div className="scene-panel">
          <div className="panel-label">
            {copy.workspaces} <b>3</b>
          </div>
          <div className="ws-item" data-ws>
            <span className="proj-dot ok" />
            <div>
              <b>apps/checkout</b>
              <small>
                3 {t.units.projects} · {copy.present}
              </small>
            </div>
            <code>7c4e2a91b0f3</code>
          </div>
          <div className="ws-item" data-ws>
            <span className="proj-dot ok" />
            <div>
              <b>apps/hotfix</b>
              <small>
                1 {t.units.project} · {copy.present}
              </small>
            </div>
            <code>7627619b9546</code>
          </div>
          <div className="ws-item" data-ws>
            <span className="proj-dot warn" />
            <div>
              <b>labs/spike</b>
              <small>
                2 {t.units.projects} · {copy.missing}
              </small>
            </div>
            <code>a31f0c9d4e72</code>
          </div>
        </div>

        <div className="ws-detail" data-detail>
          <div className="panel-label">
            {copy.show} <b>apps/checkout</b>
          </div>
          <div className="detail-head">
            <b>apps/checkout</b>
            <span className="branch-pill">checkout</span>
          </div>
          <div className="detail-meta">
            <span>{copy.id}</span>
            <code>7c4e2a91b0f3</code>
            <span>{copy.agents}</span>
            <em className="ok">{copy.present}</em>
          </div>
          <div className="detail-intent">
            <span>{copy.intent}</span>
            <p>{copy.intentValue}</p>
          </div>
          <div className="table detail-table">
            <div className="thead">
              <span>{copy.projectCol}</span>
              <span>{copy.base}</span>
              <span>{copy.branch}</span>
              <span>{copy.status}</span>
            </div>
            <div className="trow" data-detail-row>
              <b>api</b>
              <code>main</code>
              <code>checkout</code>
              <em className="ok">{copy.clean}</em>
            </div>
            <div className="trow" data-detail-row>
              <b>web</b>
              <code>dev</code>
              <code>checkout</code>
              <em className="warn">{copy.changes}</em>
            </div>
            <div className="trow" data-detail-row>
              <b>db</b>
              <code>main</code>
              <code>checkout</code>
              <em className="ok">{copy.clean}</em>
            </div>
          </div>
        </div>
      </div>
      <div className="scene-summary" data-foot>
        <span className="check">✓</span> {copy.foot}
      </div>
    </div>
  );
}
