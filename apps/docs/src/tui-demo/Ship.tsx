import { useEffect, useRef, type Dispatch, type MouseEvent } from 'react';
import { pullsFor } from './jobs';
import { selectedWorkspace } from './state';
import type { Action, Pull, TuiState } from './types';

type Props = {
  state: TuiState;
  dispatch: Dispatch<Action>;
  onContext: (project: string | undefined, event: MouseEvent<HTMLElement>) => void;
};

type Row = Pull & { hasPull: boolean };

function health(pull: Row): string {
  if (pull.checks === 'failing' || pull.merge === 'blocked' || pull.merge === 'dirty') return 'red';
  if (pull.checks === 'pending' || !pull.ready) return 'yellow';
  return 'green';
}

export function Ship({ state, dispatch, onContext }: Props) {
  const workspace = selectedWorkspace(state);
  const listRef = useRef<HTMLDivElement>(null);
  const pulls = workspace ? pullsFor(workspace) : [];
  const rows: Row[] = workspace
    ? workspace.projects.map((project) => {
        const pull = pulls.find((entry) => entry.project === project.name);
        if (pull) return { ...pull, hasPull: true };
        const changed = project.dirty > 0 || (project.ahead ?? 0) > 0 || (project.unpushed ?? 0) > 0;
        return {
          project: project.name,
          number: 0,
          url: '',
          checks: 'none',
          merge: '-',
          ready: !changed,
          hasPull: false
        };
      })
    : [];
  const selected = rows.find((row) => row.project === state.project);
  const selectedPull = selected?.hasPull ? selected : undefined;

  useEffect(() => {
    if (!state.project) return;
    const node = listRef.current?.querySelector<HTMLElement>(`[data-project="${state.project}"]`);
    node?.scrollIntoView({ block: 'nearest' });
  }, [state.project]);

  if (!workspace) {
    return (
      <div className="tui-view tui-overview">
        <div className="tui-empty is-large">
          <b>ship</b>
          <span className="tui-empty-sub">pull requests, checks, and merge readiness</span>
          <button
            type="button"
            tabIndex={-1}
            className="tui-link"
            onClick={() => dispatch({ type: 'runCommand', command: { kind: 'newWorkspace' } })}
          >
            n &nbsp; create your first workspace
          </button>
        </div>
      </div>
    );
  }

  const passing = pulls.filter((pull) => pull.checks === 'passing').length;
  const pending = pulls.filter((pull) => pull.checks === 'pending').length;
  const failing = pulls.filter((pull) => pull.checks === 'failing').length;
  const ready = pulls.filter((pull) => pull.ready).length;

  return (
    <div className="tui-view tui-overview tui-ship">
      <div className="tui-ov-head">
        <b>{workspace.reference}</b>
        <span>branch {workspace.branch}</span>
        <em>checks</em>
      </div>
      <div className="tui-ov-sub">
        {pulls.length === 0
          ? 'no open pull requests · press S to ship'
          : `${pulls.length} open pull requests · ${passing} passing · ${pending} pending · ${failing} failing · ${ready} ready`}
      </div>
      <div className="tui-ov-path">
        {workspace.path} &nbsp;·&nbsp; {workspace.intent ?? 'no workspace intent'}
      </div>
      <div className="tui-rule" />
      <div className="tui-table-wrap" ref={listRef}>
        <div className="tui-table">
          <div className="tui-tr tui-ship-row tui-th">
            <span />
            <span className="tui-col-project">project</span>
            <span className="tui-col-pr">pr</span>
            <span className="tui-col-checks">checks</span>
            <span className="tui-col-merge">merge</span>
            <span className="tui-col-ready">ready</span>
            <span className="tui-col-detail">url</span>
          </div>
          {pulls.length === 0 ? (
            <div className="tui-row-note">
              nothing to land · press S to commit, push, and open the pull request set
            </div>
          ) : null}
          {rows.map((row) => {
            const selectedRow = row.project === state.project;
            return (
              <button
                key={row.project}
                type="button"
                tabIndex={-1}
                data-project={row.project}
                className={`tui-tr tui-ship-row tui-project-row ${selectedRow ? 'is-selected' : ''}`}
                onClick={() => dispatch({ type: 'selectProject', name: row.project })}
                onDoubleClick={(event) => onContext(row.project, event)}
                onContextMenu={(event) => {
                  event.preventDefault();
                  dispatch({ type: 'selectProject', name: row.project });
                  onContext(row.project, event);
                }}
              >
                <span className={`tui-dot is-${health(row)}`} />
                <span className="tui-col-project">{row.project}</span>
                <span className="tui-col-pr">{row.hasPull ? `#${row.number}` : '-'}</span>
                <span className={`tui-col-checks is-${row.checks === 'passing' ? 'green' : row.checks === 'pending' ? 'yellow' : row.checks === 'failing' ? 'red' : 'dim'}`}>
                  {row.checks}
                </span>
                <span className="tui-col-merge">{row.merge}</span>
                <span className={`tui-col-ready ${row.ready ? 'is-green' : 'is-yellow'}`}>{row.ready ? 'yes' : 'no'}</span>
                <span className="tui-col-detail">{row.url}</span>
              </button>
            );
          })}
        </div>
      </div>
      <div className="tui-detail">
        {selected ? (
          <>
            <div className="tui-detail-head">
              <b>{selected.project}</b>
              <span>
                {selectedPull ? `#${selectedPull.number} · ${selectedPull.url}` : 'no pull request · press S to ship'}
              </span>
            </div>
            <div className="tui-detail-status">
              checks {selected.checks} · merge {selected.merge} · {selected.ready ? 'ready to land' : 'not ready'}
            </div>
            <div className="tui-detail-files">
              <span>S ship</span>
              <span>C check</span>
              <span>L land</span>
              <span className="is-dim">r refresh</span>
            </div>
          </>
        ) : (
          <div className="tui-detail-status">select a pull request</div>
        )}
      </div>
    </div>
  );
}
