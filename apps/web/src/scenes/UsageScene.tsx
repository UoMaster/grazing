import { useEffect, useRef } from 'react';
import { useReducedMotion } from '../hooks/useReducedMotion';
import { useI18n } from '../i18n';
import { qa, Run, sleep } from '../lib/anim';
import type { SceneProps } from './types';

const processes = [
  { name: 'grazing', rss: '48.1 MB', cpu: '6m 2s', pid: '4812' },
  { name: 'grazing', rss: '6.2 MB', cpu: '1m 12s', pid: '4930' }
];

const workspaces = [
  { name: 'apps/checkout', size: '1.42 GB', projects: 5 },
  { name: 'apps/hotfix', size: '612 MB', projects: 3 },
  { name: 'apps/billing-split', size: '438 MB', projects: 4 },
  { name: 'labs/vector-search', size: '316 MB', projects: 3 }
];

export function UsageScene({ active, playKey }: SceneProps) {
  const { t } = useI18n();
  const copy = t.scenes.usage;
  const root = useRef<HTMLDivElement>(null);
  const reduced = useReducedMotion();

  useEffect(() => {
    const node = root.current;
    if (!node || !active) return;
    const blocks = qa<HTMLElement>(node, '[data-anim]');
    const rows = qa<HTMLElement>(node, '[data-row]');
    for (const block of blocks) block.classList.remove('is-on');
    for (const row of rows) row.classList.remove('is-on');

    if (reduced) {
      for (const block of blocks) block.classList.add('is-on');
      for (const row of rows) row.classList.add('is-on');
      return;
    }

    const run = new Run();
    void (async () => {
      for (const block of blocks) {
        block.classList.add('is-on');
        await sleep(160, run);
      }
      for (const row of rows) {
        row.classList.add('is-on');
        await sleep(70, run);
      }
    })().catch(() => {});
    return () => run.cancel();
  }, [active, playKey, reduced]);

  return (
    <div className="scene scene-usage" ref={root}>
      <div className="usage-metrics" data-anim>
        <div className="usage-metric">
          <span>{copy.runtime}</span>
          <b>2 {copy.processes}</b>
          <em>54.3 MB {copy.rss}</em>
        </div>
        <div className="usage-metric">
          <span>{copy.memory}</span>
          <b>18.9 GB {copy.free}</b>
          <em>of 48 GB</em>
        </div>
        <div className="usage-metric">
          <span>{copy.disk}</span>
          <b>3.62 GB</b>
          <em>6 {copy.workspaces}</em>
        </div>
      </div>

      <div className="scene-split usage-split">
        <div className="scene-panel" data-anim>
          <div className="panel-label">
            {copy.processes} <b>2</b>
          </div>
          <div className="table usage-table usage-processes">
            <div className="thead">
              <span>process</span>
              <span>{copy.rss}</span>
              <span>cpu</span>
              <span>pid</span>
            </div>
            {processes.map((row) => (
              <div className="trow" data-row key={row.pid}>
                <b>{row.name}</b>
                <span>{row.rss}</span>
                <span>{row.cpu}</span>
                <code>{row.pid}</code>
              </div>
            ))}
          </div>
        </div>

        <div className="scene-panel" data-anim>
          <div className="panel-label">
            {copy.workspaces} <b>6</b>
          </div>
          <div className="table usage-table usage-workspaces">
            <div className="thead">
              <span>{copy.workspace}</span>
              <span>{copy.size}</span>
              <span>{t.units.projects}</span>
            </div>
            {workspaces.map((row) => (
              <div className="trow" data-row key={row.name}>
                <b>{row.name}</b>
                <span>{row.size}</span>
                <span>{row.projects}</span>
              </div>
            ))}
          </div>
        </div>
      </div>

      <div className="scene-summary" data-anim>
        <span className="check">✓</span> {copy.summary}
      </div>
    </div>
  );
}
