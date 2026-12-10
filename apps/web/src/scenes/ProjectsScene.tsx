import { useEffect, useRef } from 'react';
import { useReducedMotion } from '../hooks/useReducedMotion';
import { useI18n } from '../i18n';
import { q, qa, Run, sleep } from '../lib/anim';
import type { SceneProps } from './types';

type StatusKey = 'clean' | 'changes' | 'missing';

const rows: Array<{
  workspace: string;
  project: string;
  branch: string;
  status: StatusKey;
  tone: string;
  dirty: boolean;
}> = [
  { workspace: 'apps/checkout', project: 'api', branch: 'checkout', status: 'clean', tone: 'ok', dirty: false },
  { workspace: 'apps/checkout', project: 'web', branch: 'checkout', status: 'changes', tone: 'warn', dirty: true },
  { workspace: 'apps/checkout', project: 'db', branch: 'checkout', status: 'clean', tone: 'ok', dirty: false },
  { workspace: 'apps/hotfix', project: 'api', branch: 'hotfix', status: 'clean', tone: 'ok', dirty: false },
  { workspace: 'labs/spike', project: 'web', branch: 'spike', status: 'missing', tone: 'bad', dirty: false }
];

export function ProjectsScene({ active, playKey }: SceneProps) {
  const { t } = useI18n();
  const copy = t.scenes.projects;
  const root = useRef<HTMLDivElement>(null);
  const reduced = useReducedMotion();

  useEffect(() => {
    const node = root.current;
    if (!node || !active) return;
    const tableRows = qa<HTMLElement>(node, '[data-row]');
    const chips = qa<HTMLElement>(node, '[data-chip]');
    const note = q<HTMLElement>(node, '[data-note]');
    const foot = q<HTMLElement>(node, '[data-foot-text]');

    const unit = (count: number, one: string, many: string) => (count === 1 ? one : many);
    const setNote = (projects: number, workspaces: number) => {
      if (note) {
        note.innerHTML = `<b>${projects}</b> ${unit(projects, t.units.project, t.units.projects)} · ${workspaces} ${unit(
          workspaces,
          t.units.workspace,
          t.units.workspaces
        )}`;
      }
    };

    const reset = () => {
      for (const row of tableRows) row.classList.remove('is-on', 'is-dim', 'is-gone');
      for (const chip of chips) chip.classList.remove('is-active');
      chips[0]?.classList.add('is-active');
      setNote(5, 3);
      if (foot) foot.textContent = copy.sorted;
    };

    reset();
    if (reduced) {
      for (const row of tableRows) row.classList.add('is-on');
      chips[0]?.classList.remove('is-active');
      chips[1]?.classList.add('is-active');
      setNote(1, 1);
      if (foot) foot.textContent = copy.dirtyOnly;
      return;
    }

    const run = new Run();
    void (async () => {
      await sleep(160, run);
      for (const row of tableRows) {
        row.classList.add('is-on');
        await sleep(120, run);
      }
      await sleep(1400, run);
      chips[0]?.classList.remove('is-active');
      chips[1]?.classList.add('is-active');
      tableRows.forEach((row) => {
        if (row.dataset.dirty !== '1') row.classList.add('is-dim');
      });
      await sleep(260, run);
      setNote(1, 1);
      if (foot) foot.textContent = copy.dirtyOnly;
    })().catch(() => {});
    return () => run.cancel();
  }, [active, playKey, reduced, copy, t]);

  return (
    <div className="scene scene-projects" ref={root}>
      <div className="filter-row">
        <span className="filter-chip is-active" data-chip>
          {copy.all}
        </span>
        <span className="filter-chip" data-chip>
          --dirty
        </span>
        <span className="filter-chip" data-chip>
          --missing
        </span>
        <span className="filter-note" data-note>
          <b>5</b> {t.units.projects} · 3 {t.units.workspaces}
        </span>
      </div>

      <div className="table projects-table">
        <div className="thead">
          <span>{copy.workspace}</span>
          <span>{copy.project}</span>
          <span>{copy.branch}</span>
          <span>{copy.status}</span>
        </div>
        {rows.map((row) => (
          <div className="trow" data-row data-dirty={row.dirty ? '1' : '0'} key={`${row.workspace}-${row.project}`}>
            <span>{row.workspace}</span>
            <b>{row.project}</b>
            <code>{row.branch}</code>
            <em className={row.tone}>{copy[row.status]}</em>
          </div>
        ))}
      </div>

      <div className="projects-foot" data-foot>
        <span className="check">✓</span> <span data-foot-text>{copy.sorted}</span>
      </div>
    </div>
  );
}
