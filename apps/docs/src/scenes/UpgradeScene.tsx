import { useEffect, useRef } from 'react';
import { useReducedMotion } from '../hooks/useReducedMotion';
import { useI18n } from '../i18n';
import { q, qa, Run, sleep } from '../lib/anim';
import type { SceneProps } from './types';

export function UpgradeScene({ active, playKey }: SceneProps) {
  const { t } = useI18n();
  const copy = t.scenes.upgrade;
  const root = useRef<HTMLDivElement>(null);
  const reduced = useReducedMotion();

  useEffect(() => {
    const node = root.current;
    if (!node || !active) return;
    const steps = qa<HTMLElement>(node, '[data-step]');
    const version = q<HTMLElement>(node, '[data-version]');
    const result = q<HTMLElement>(node, '[data-result]');
    const foot = q<HTMLElement>(node, '[data-foot]');
    for (const step of steps) step.classList.remove('is-on');
    version?.classList.remove('is-on');
    result?.classList.remove('is-on');
    foot?.classList.remove('is-on');

    if (reduced) {
      for (const step of steps) step.classList.add('is-on');
      version?.classList.add('is-on');
      result?.classList.add('is-on');
      foot?.classList.add('is-on');
      return;
    }

    const run = new Run();
    void (async () => {
      await sleep(180, run);
      version?.classList.add('is-on');
      for (const step of steps) {
        step.classList.add('is-on');
        await sleep(320, run);
      }
      result?.classList.add('is-on');
      foot?.classList.add('is-on');
    })().catch(() => {});
    return () => run.cancel();
  }, [active, playKey, reduced]);

  return (
    <div className="scene scene-upgrade" ref={root}>
      <div className="doctor-path">
        <span className="path-icon">▸</span> github.com/UoMaster/grazing/releases/latest
        <span className="path-sub">{copy.release}</span>
      </div>
      <div className="scene-split">
        <div className="scene-panel">
          <div className="panel-label">
            {copy.version} <b>v0.11.0</b>
          </div>
          <div className="upgrade-versions">
            <div className="upgrade-version">
              <em>{copy.current}</em>
              <b>v0.10.0</b>
            </div>
            <span className="upgrade-arrow">→</span>
            <div className="upgrade-version is-new" data-version>
              <em>{copy.latest}</em>
              <b>v0.11.0</b>
            </div>
          </div>
          <div className="upgrade-result" data-result>
            <span className="check">✓</span> {copy.installed}
          </div>
        </div>
        <div className="preflight">
          <div className="panel-label">
            {copy.steps} <b>4</b>
          </div>
          <div className="check-item" data-step>
            <span className="check">✓</span> {copy.download}
          </div>
          <div className="check-item" data-step>
            <span className="check">✓</span> {copy.verify}
          </div>
          <div className="check-item" data-step>
            <span className="check">✓</span> {copy.replace}
          </div>
          <div className="check-item" data-step>
            <span className="check">✓</span> {copy.restart}
          </div>
        </div>
      </div>
      <div className="scene-summary" data-foot>
        <span className="check">✓</span> {copy.done}
      </div>
    </div>
  );
}
