import { useEffect, useRef } from 'react';
import { useReducedMotion } from '../hooks/useReducedMotion';
import { useI18n } from '../i18n';
import { countTo, q, qa, Run, sleep } from '../lib/anim';
import type { SceneProps } from './types';

export function WsRmScene({ active, playKey }: SceneProps) {
  const { t } = useI18n();
  const copy = t.scenes.wsrm;
  const root = useRef<HTMLDivElement>(null);
  const reduced = useReducedMotion();

  useEffect(() => {
    const node = root.current;
    if (!node || !active) return;
    const card = q<HTMLElement>(node, '[data-card]');
    const rows = qa<HTMLElement>(node, '[data-x]');
    const worktrees = q<HTMLElement>(node, '[data-wt]');
    const branches = q<HTMLElement>(node, '[data-br]');
    const confirm = q<HTMLElement>(node, '[data-confirm]');
    const done = q<HTMLElement>(node, '[data-done]');

    card?.classList.remove('is-out');
    for (const row of rows) row.classList.remove('is-out');
    if (worktrees) worktrees.textContent = '0';
    if (branches) branches.textContent = '0';
    confirm?.classList.remove('is-on');
    done?.classList.remove('is-on');

    if (reduced) {
      if (worktrees) worktrees.textContent = '3';
      if (branches) branches.textContent = '3';
      confirm?.classList.add('is-on');
      for (const row of rows) row.classList.add('is-out');
      card?.classList.add('is-out');
      done?.classList.add('is-on');
      return;
    }

    const run = new Run();
    void (async () => {
      await sleep(200, run);
      if (worktrees) await countTo(worktrees, 3, run, 420);
      if (branches) await countTo(branches, 3, run, 420);
      confirm?.classList.add('is-on');
      await sleep(420, run);
      for (const row of rows) {
        row.classList.add('is-out');
        await sleep(220, run);
      }
      await sleep(240, run);
      card?.classList.add('is-out');
      await sleep(380, run);
      done?.classList.add('is-on');
    })().catch(() => {});
    return () => run.cancel();
  }, [active, playKey, reduced]);

  return (
    <div className="scene scene-wsrm" ref={root}>
      <div className="wsrm-grid">
        <div className="wsrm-card" data-card>
          <div className="panel-label">
            {copy.workspace} <b>apps/checkout</b>
          </div>
          <div className="wsrm-head">
            <span className="folder">▾</span>
            <b>checkout</b>
            <span className="branch-pill">checkout</span>
            <span className="wsrm-count">3 {t.units.projects}</span>
          </div>
          <div className="wsrm-row" data-x>
            <b>api</b>
            <code>checkout</code>
            <em>{copy.clean}</em>
          </div>
          <div className="wsrm-row" data-x>
            <b>web</b>
            <code>checkout</code>
            <em>{copy.clean}</em>
          </div>
          <div className="wsrm-row" data-x>
            <b>db</b>
            <code>checkout</code>
            <em>{copy.clean}</em>
          </div>
          <div className="wsrm-agents">
            <span className="check">✓</span> {copy.agents}
          </div>
        </div>

        <div className="wsrm-side">
          <div className="panel-label">
            {copy.dryRun} <b>{copy.plan}</b>
          </div>
          <div className="dry-item">
            <span>{copy.worktrees}</span>
            <b data-wt>0</b>
          </div>
          <div className="dry-item">
            <span>{copy.branches}</span>
            <b data-br>0</b>
          </div>
          <div className="dry-item">
            <span>{copy.registry}</span>
            <b>1</b>
          </div>
          <div className="wsrm-confirm" data-confirm>
            {copy.yes}
          </div>
          <div className="scene-note">
            <span className="dot" /> {copy.keep}
          </div>
        </div>
      </div>
      <div className="wsrm-done" data-done>
        <span className="check">✓</span> {copy.done}
      </div>
    </div>
  );
}
