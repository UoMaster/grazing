import { useEffect, useRef, type Dispatch, type MouseEvent } from 'react';
import { diffFiles, projectStatusText } from './data';
import { selectedWorkspace } from './state';
import type { Action, TuiState } from './types';

type Props = {
  state: TuiState;
  dispatch: Dispatch<Action>;
  onContext: (project: string | undefined, event: MouseEvent<HTMLElement>) => void;
};

export function Overview({ state, dispatch, onContext }: Props) {
  const workspace = selectedWorkspace(state);
  const listRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!state.project) return;
    const node = listRef.current?.querySelector<HTMLElement>(`[data-project="${state.project}"]`);
    node?.scrollIntoView({ block: 'nearest' });
  }, [state.project]);

  if (!workspace) {
    return (
      <div className="tui-view tui-overview">
        <div className="tui-empty is-large">
          <b>grazing</b>
          <span className="tui-empty-sub">multi-project git worktrees</span>
          <button
            type="button"
            tabIndex={-1}
            className="tui-link"
            onClick={() => dispatch({ type: 'runCommand', command: { kind: 'newWorkspace' } })}
          >
            n &nbsp; create your first workspace
          </button>
          <button type="button" tabIndex={-1} className="tui-link is-dim" onClick={() => dispatch({ type: 'runCommand', command: { kind: 'help' } })}>
            ? &nbsp; keys
          </button>
        </div>
      </div>
    );
  }

  const project = workspace.projects.find((item) => item.name === state.project);
  const files = project ? diffFiles(workspace, 'working', project.name) : [];

  return (
    <div className="tui-view tui-overview">
      <div className="tui-ov-head">
        <b>{workspace.reference}</b>
        <span>branch {workspace.branch}</span>
        {workspace.agents ? <em>AGENTS</em> : null}
      </div>
      <div className="tui-ov-sub">{workspace.intent ? `↳ ${workspace.intent}` : `${workspace.projects.length} projects`}</div>
      <div className="tui-ov-path">
        {workspace.path} &nbsp;·&nbsp; source {workspace.source}
      </div>
      <div className="tui-ov-path">
        ahead/behind vs local base ref (not fetched) &nbsp;·&nbsp; F fetch
      </div>
      <div className="tui-rule" />
      <div className="tui-table-wrap" ref={listRef}>
        <div className="tui-table">
          <div className="tui-tr tui-th">
            <span />
            <span className="tui-col-project">project</span>
            <span className="tui-col-changes">changes</span>
            <span className="tui-col-ahead">ahead</span>
            <span className="tui-col-sync">sync</span>
            <span className="tui-col-pull">pull</span>
            <span className="tui-col-push">push</span>
            <span className="tui-col-conflict">conflict</span>
            <span className="tui-col-last">last</span>
          </div>
          {workspace.projects.length === 0 ? (
            <div className="tui-row-note">
              no projects in this workspace · press a to add one
            </div>
          ) : null}
          {workspace.projects.map((item) => {
            const selected = item.name === state.project;
            const health = !item.present || item.error || item.conflicts > 0 ? 'red' : item.dirty > 0 ? 'yellow' : (item.ahead ?? 0) > 0 || (item.unpushed ?? 0) > 0 ? 'blue' : 'green';
            return (
              <button
                key={item.name}
                type="button"
                tabIndex={-1}
                data-project={item.name}
                className={`tui-tr tui-project-row ${selected ? 'is-selected' : ''}`}
                onClick={() => dispatch({ type: 'selectProject', name: item.name })}
                onDoubleClick={(event) => onContext(item.name, event)}
                onContextMenu={(event) => {
                  event.preventDefault();
                  dispatch({ type: 'selectProject', name: item.name });
                  onContext(item.name, event);
                }}
              >
                <span className={`tui-dot is-${health}`} />
                <span className="tui-col-project">{item.name}</span>
                <span className={`tui-col-changes ${!item.present || item.error ? 'is-red' : item.dirty > 0 ? 'is-yellow' : ''}`}>
                  {!item.present ? 'missing' : item.error ? 'error' : item.dirty > 0 ? item.dirty : 'clean'}
                </span>
                <span className={`tui-col-ahead ${(item.ahead ?? 0) > 0 ? 'is-blue' : ''}`}>
                  {(item.ahead ?? 0) > 0 ? item.ahead : '-'}
                </span>
                <span className={`tui-col-sync ${(item.behind ?? 0) > 0 ? 'is-yellow' : ''}`}>
                  {(item.behind ?? 0) > 0 ? 'yes' : '-'}
                </span>
                <span className={`tui-col-pull ${(item.behind ?? 0) > 0 ? 'is-blue' : ''}`}>
                  {(item.behind ?? 0) > 0 ? item.behind : '-'}
                </span>
                <span className={`tui-col-push ${(item.unpushed ?? 0) > 0 ? 'is-blue' : ''}`}>
                  {(item.unpushed ?? 0) > 0 ? item.unpushed : '-'}
                </span>
                <span className={`tui-col-conflict ${item.conflicts ? 'is-red' : ''}`}>
                  {item.conflicts || '-'}
                </span>
                <span className="tui-col-last">
                  {item.last ? `${item.last.hash} ${item.last.subject} · ${item.last.when}` : '-'}
                </span>
              </button>
            );
          })}
        </div>
      </div>
      <div className="tui-detail">
        {project ? (
          <>
            <div className="tui-detail-head">
              <b>{project.name}</b>
              <span>{workspace.path}/{project.name}</span>
            </div>
            <div className="tui-detail-status">
              {project.branch || 'detached'} · base {project.base || '-'} · {projectStatusText(project)}
            </div>
            <div className="tui-detail-files">
              {files.length > 0
                ? files.slice(0, 3).map((file) => (
                    <span key={file.path}>
                      <b>M</b> {file.path}
                    </span>
                  ))
                : <span className="is-dim">working tree clean</span>}
            </div>
          </>
        ) : (
          <div className="tui-detail-status">select a project</div>
        )}
      </div>
    </div>
  );
}
