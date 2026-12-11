import { useEffect, useRef } from 'react';
import { useReducedMotion } from '../hooks/useReducedMotion';
import { useI18n } from '../i18n';
import { countTo, q, qa, Run, sleep } from '../lib/anim';
import type { SceneProps } from './types';

export function RemoveScene({ active, playKey }: SceneProps) {
  const { t } = useI18n();
  const copy = t.scenes.remove;
  const root = useRef<HTMLDivElement>(null);
  const reduced = useReducedMotion();

  useEffect(() => {
    const node = root.current;
    if (!node || !active) return;
    const target = q<HTMLElement>(node, '[data-target]');
    const checks = qa<HTMLElement>(node, '[data-check]');
    const worktrees = q<HTMLElement>(node, '[data-result-wt]');
    const branches = q<HTMLElement>(node, '[data-result-br]');
    const toast = q<HTMLElement>(node, '[data-toast]');

    target?.classList.remove('is-ejecting');
    for (const check of checks) check.classList.remove('is-on');
    if (worktrees) worktrees.textContent = '0';
    if (branches) branches.textContent = '0';
    toast?.classList.remove('is-on');

    if (reduced) {
      for (const check of checks) check.classList.add('is-on');
      target?.classList.add('is-ejecting');
      if (worktrees) worktrees.textContent = '1';
      if (branches) branches.textContent = '1';
      toast?.classList.add('is-on');
      return;
    }

    const run = new Run();
    void (async () => {
      await sleep(220, run);
      for (const check of checks) {
        check.classList.add('is-on');
        await sleep(260, run);
      }
      if (worktrees) await countTo(worktrees, 1, run, 320);
      if (branches) await countTo(branches, 1, run, 320);
      await sleep(320, run);
      target?.classList.add('is-ejecting');
      await sleep(420, run);
      toast?.classList.add('is-on');
    })().catch(() => {});
    return () => run.cancel();
  }, [active, playKey, reduced]);

  return (
    <div className="scene scene-remove" ref={root}>
      <div className="remove-grid">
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
            <em>{copy.rowClean}</em>
          </div>
          <div className="ws-row is-on is-target" data-target>
            <span className="tree-line">├─</span>
            <b>web</b>
            <span className="branch-pill">checkout</span>
            <em>{copy.rowClean}</em>
          </div>
          <div className="ws-row is-on">
            <span className="tree-line">└─</span>
            <b>db</b>
            <span className="branch-pill">checkout</span>
            <em>{copy.rowClean}</em>
          </div>
        </div>

        <div className="preflight">
          <div className="panel-label">
            {copy.preflight} <b>{copy.checks}</b>
          </div>
          <div className="check-item" data-check>
            <span className="check">✓</span> {copy.clean}
          </div>
          <div className="check-item" data-check>
            <span className="check">✓</span> {copy.branch}
          </div>
          <div className="check-item" data-check>
            <span className="check">✓</span> {copy.last}
          </div>
          <div className="remove-result">
            <b data-result-wt>0</b> {t.units.worktree} · <b data-result-br>0</b> {t.units.branch}
          </div>
          <div className="scene-note">
            <span className="dot warn" /> {copy.force}
          </div>
        </div>
      </div>
      <div className="scene-toast" data-toast>
        <span className="check">✓</span> {copy.toast}
      </div>
    </div>
  );
}
