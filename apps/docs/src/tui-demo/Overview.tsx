import { useEffect, useRef, type Dispatch, type MouseEvent } from 'react';
import { projectChangesText, projectGitText } from './data';
import { selectedWorkspace } from './state';
import { runtimeForWorkspace, runtimeOverviewLine } from './runtime';
import { tuiT, tuiTr } from './copy';
import type { Action, TuiState } from './types';

type Props = {
  state: TuiState;
  dispatch: Dispatch<Action>;
  onContext: (project: string | undefined, event: MouseEvent<HTMLElement>) => void;
};

export function Overview({ state, dispatch, onContext }: Props) {
  const workspace = selectedWorkspace(state);
  const listRef = useRef<HTMLDivElement>(null);
  const language = state.language;
  const t = (en: string) => tuiT(language, en);
  const tr = (en: string, args: Record<string, string | number>) => tuiTr(language, en, args);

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
          <span className="tui-empty-sub">{t('Multi-project Git worktrees')}</span>
          <button
            type="button"
            tabIndex={-1}
            className="tui-link"
            onClick={() => dispatch({ type: 'runCommand', command: { kind: 'newWorkspace' } })}
          >
            <b>n</b>
            {t('Create your first workspace')}
          </button>
          <button type="button" tabIndex={-1} className="tui-link is-dim" onClick={() => dispatch({ type: 'runCommand', command: { kind: 'help' } })}>
            <b>?</b>
            {t('Keys')}
          </button>
        </div>
      </div>
    );
  }

  const project = workspace.projects.find((item) => item.name === state.project);
  const projectCount = workspace.projects.length;
  const runtime = runtimeForWorkspace(state, workspace);
  const runtimeText = runtimeOverviewLine(runtime, language);

  return (
    <div className="tui-view tui-overview">
      <div className="tui-ov-head">
        <b>{workspace.reference}</b>
        <span>{tr('Branch {branch}', { branch: workspace.branch })}</span>
        {workspace.agents ? <em>AGENTS</em> : null}
      </div>
      <div className="tui-ov-sub">
        {workspace.intent
          ? `↳ ${workspace.intent}`
          : projectCount === 1
            ? tr('1 project', { count: projectCount })
            : tr('{count} projects', { count: projectCount })}
      </div>
      <div className="tui-ov-path">
        {workspace.path} · {tr('Source {source}', { source: workspace.source })}
      </div>
      <div className="tui-ov-path">{t('Ahead/behind vs local base ref (not fetched) · F fetch')}</div>
      <div className="tui-rule" />
      {runtime ? (
        <div
          className={`tui-runtime-strip ${
            runtime.phase === 'running'
              ? 'is-success'
              : runtime.phase === 'failed' || runtime.configError
                ? 'is-danger'
                : runtime.phase === 'degraded' || !runtime.configured
                  ? 'is-warning'
                  : runtime.phase === 'switching' || runtime.phase === 'stopping'
                    ? 'is-accent'
                    : 'is-muted'
          }`}
        >
          {runtimeText}
        </div>
      ) : null}
      <div className="tui-table-wrap" ref={listRef}>
        {workspace.projects.length === 0 ? (
          <div className="tui-empty tui-table-empty">
            <b>{t('No projects in this workspace · press a to add one')}</b>
            <span>
              <b>a</b> {t('Add project')}
            </span>
          </div>
        ) : (
        <div className="tui-table">
          <div className="tui-tr tui-th">
            <span />
            <span className="tui-col-project">{t('Project')}</span>
            <span className="tui-col-changes">{t('Changes')}</span>
            <span className="tui-col-ahead">{t('Ahead')}</span>
            <span className="tui-col-sync">{t('Sync')}</span>
            <span className="tui-col-pull">{t('Pull')}</span>
            <span className="tui-col-push">{t('Push')}</span>
            <span className="tui-col-conflict">{t('Conflict')}</span>
            <span className="tui-col-last">{t('Last')}</span>
          </div>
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
                <span className="tui-row-mark">{selected ? '▸' : ' '}</span>
                <span className={`tui-dot is-${health}`} />
                <span className="tui-col-project">{item.name}</span>
                <span className={`tui-col-changes ${!item.present || item.error ? 'is-red' : item.dirty > 0 ? 'is-yellow' : ''}`}>
                  {!item.present ? t('Missing') : item.error ? t('Error') : item.dirty > 0 ? item.dirty : t('Clean')}
                </span>
                <span className={`tui-col-ahead ${(item.ahead ?? 0) > 0 ? 'is-blue' : ''}`}>
                  {(item.ahead ?? 0) > 0 ? item.ahead : '-'}
                </span>
                <span className={`tui-col-sync ${(item.behind ?? 0) > 0 ? 'is-yellow' : ''}`}>
                  {(item.behind ?? 0) > 0 ? t('Yes') : '-'}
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
        )}
      </div>
      <div className="tui-detail" key={project?.name ?? 'none'}>
        {project ? (
          <>
            <div className="tui-detail-head">
              <b>{project.name}</b>
              <span>
                {workspace.path}/{project.name}
              </span>
            </div>
            <div className="tui-detail-status">
              {tr('{branch} · base {base} · {status}', {
                branch: project.branch || t('Detached'),
                base: project.base || '-',
                status: projectChangesText(project, language)
              })}
            </div>
            <div className={`tui-detail-git ${project.conflicts > 0 ? 'is-red' : ''}`}>
              {projectGitText(project, language)}
            </div>
            <div className="tui-detail-files">
              {project.last ? (
                <span>
                  {tr('Last {hash} {subject} · {when}', {
                    hash: project.last.hash,
                    subject: project.last.subject,
                    when: project.last.when
                  })}
                </span>
              ) : (
                <span className="is-dim">{t('No commits')}</span>
              )}
            </div>
          </>
        ) : null}
      </div>
    </div>
  );
}
