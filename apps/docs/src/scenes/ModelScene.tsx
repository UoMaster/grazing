import { useEffect, useRef } from 'react';
import { useReducedMotion } from '../hooks/useReducedMotion';
import { useI18n } from '../i18n';
import { qa, Run, sleep } from '../lib/anim';
import type { SceneProps } from './types';

export function ModelScene({ active, playKey }: SceneProps) {
  const { t } = useI18n();
  const copy = t.scenes.model;
  const root = useRef<HTMLDivElement>(null);
  const reduced = useReducedMotion();

  useEffect(() => {
    const node = root.current;
    if (!node || !active) return;
    const rows = qa<HTMLElement>(node, '[data-row]');
    for (const row of rows) row.classList.remove('is-on');

    if (reduced) {
      for (const row of rows) row.classList.add('is-on');
      return;
    }

    const run = new Run();
    void (async () => {
      await sleep(160, run);
      for (const row of rows) {
        row.classList.add('is-on');
        await sleep(220, run);
      }
    })().catch(() => {});
    return () => run.cancel();
  }, [active, playKey, reduced]);

  return (
    <div className="scene scene-model" ref={root}>
      <div className="model-panel">
        <div className="model-row" data-row>
          <span>{copy.provider}</span>
          <b>{copy.deepseek}</b>
          <em className="model-check">✓</em>
        </div>
        <div className="model-row" data-row>
          <span>{copy.key}</span>
          <code className="model-key">{copy.keyMask}</code>
          <em>{copy.secured}</em>
        </div>
        <div className="model-row" data-row>
          <span>{copy.model}</span>
          <b>{copy.flash}</b>
          <em className="model-badge">{copy.fast}</em>
        </div>
        <div className="model-config" data-row>
          <div className="model-config-head">
            <span>~/.grazing/model.config.json</span>
            <em>{copy.config}</em>
          </div>
          <div className="model-config-line">
            <span>&quot;provider&quot;</span>
            <b>&quot;deepseek&quot;</b>
          </div>
          <div className="model-config-line">
            <span>&quot;model&quot;</span>
            <b>&quot;deepseek-flash&quot;</b>
          </div>
          <div className="model-config-note">{copy.note}</div>
        </div>
        <div className="model-foot" data-row>
          <span className="check">✓</span> {copy.ready}
          <span className="sep">·</span> {copy.thinking}
        </div>
      </div>
    </div>
  );
}
