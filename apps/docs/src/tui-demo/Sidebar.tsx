import { useEffect, useRef, type Dispatch, type KeyboardEvent, type MouseEvent } from 'react';
import { sidebarGroups } from './state';
import { workspaceBadge, workspaceHealth, workspaceSubtitle } from './data';
import { runtimeBadgeForWorkspace } from './runtime';
import { tuiT, tuiTr } from './copy';
import type { Action, TuiState } from './types';

type Props = {
  state: TuiState;
  dispatch: Dispatch<Action>;
  onContext: (project: string | undefined, event: MouseEvent<HTMLElement>) => void;
};

export function Sidebar({ state, dispatch, onContext }: Props) {
  const scrollRef = useRef<HTMLDivElement>(null);
  const groups = sidebarGroups(state);
  const multiple = groups.filter((group) => group.key).length > 1;
  const projects = state.workspaces.reduce((sum, workspace) => sum + workspace.projects.length, 0);
  const memory = 42.8 + state.workspaces.length * 0.62 + (state.job ? 11.4 : 0);
  const disk = 2.84 + state.workspaces.length * 0.137 + projects * 0.029;
  const language = state.language;
  const t = (en: string) => tuiT(language, en);

  useEffect(() => {
    if (!state.selected) return;
    const node = scrollRef.current?.querySelector<HTMLElement>(`[data-workspace="${state.selected}"]`);
    node?.scrollIntoView({ block: 'nearest' });
  }, [state.selected]);

  const filterKey = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key === 'Escape') {
      event.preventDefault();
      dispatch({ type: 'endFilter', clear: true });
    } else if (event.key === 'Enter') {
      event.preventDefault();
      dispatch({ type: 'endFilter', clear: false });
    } else if (event.key === 'ArrowDown') {
      event.preventDefault();
      dispatch({ type: 'move', delta: 1, scope: 'sidebar' });
    } else if (event.key === 'ArrowUp') {
      event.preventDefault();
      dispatch({ type: 'move', delta: -1, scope: 'sidebar' });
    }
  };

  return (
    <aside className="tui-side">
      <div className="tui-side-head">
        <b>{t('Workspaces')}</b>
        <span>v{state.update.current}</span>
      </div>
      {state.filterActive ? (
        <div className="tui-filter is-active">
          <span>/</span>
          <input
            autoFocus
            value={state.filter}
            spellCheck={false}
            onChange={(event) => dispatch({ type: 'filter', value: event.target.value })}
            onKeyDown={filterKey}
            aria-label={t('Filter workspaces')}
          />
        </div>
      ) : (
        <button
          type="button"
          tabIndex={-1}
          className={`tui-filter ${state.filter ? 'has-value' : ''}`}
          onClick={() => dispatch({ type: 'startFilter' })}
        >
          <span>/</span>
          <span>{state.filter || t('Filter')}</span>
        </button>
      )}
      <div className="tui-rule" />
      <div className="tui-side-body" ref={scrollRef}>
        {groups.length === 0 ? (
          <div className="tui-side-note">{state.filter ? t('No matches') : t('No projects')}</div>
        ) : null}
        {groups.map((group) => {
          const showHeader = Boolean(group.key) && multiple;
          return (
            <div key={group.key || 'ungrouped'} className="tui-group">
              {showHeader ? (
                <button
                  type="button"
                  tabIndex={-1}
                  className="tui-group-head"
                  onClick={() => dispatch({ type: 'toggleGroup', group: group.key })}
                >
                  <span>
                    {group.collapsed ? '▸' : '▾'} {group.key}
                  </span>
                  <em>{group.count}</em>
                </button>
              ) : null}
              {group.collapsed
                ? null
                : group.workspaces.map((workspace) => {
                    const selected = workspace.id === state.selected;
                    const health = workspaceHealth(workspace);
                    const runtimeBadge = runtimeBadgeForWorkspace(state, workspace, language);
                    const badge = runtimeBadge?.text ?? workspaceBadge(workspace, language);
                    const badgeClass = workspace.projects.some((item) => !item.present || item.conflicts > 0)
                      ? 'is-red'
                      : workspace.projects.some((item) => item.dirty > 0 || (item.behind ?? 0) > 0)
                        ? 'is-yellow'
                        : 'is-blue';
                    const displacedGit = runtimeBadge ? workspaceBadge(workspace, language) : '';
                    const subtitle = workspaceSubtitle(workspace, language);
                    return (
                      <button
                        key={workspace.id}
                        type="button"
                        tabIndex={-1}
                        data-workspace={workspace.id}
                        className={`tui-ws ${selected ? 'is-selected' : ''}`}
                        onClick={() => dispatch({ type: 'selectWorkspace', id: workspace.id })}
                        onContextMenu={(event) => {
                          event.preventDefault();
                          dispatch({ type: 'selectWorkspace', id: workspace.id });
                          onContext(undefined, event);
                        }}
                      >
                        <span className="tui-ws-mark">{selected ? '▸' : ' '}</span>
                        <span className={`tui-dot is-${health}`} />
                        <span className="tui-ws-name">{workspace.name}</span>
                        {badge ? (
                          <span
                            className={`tui-badge ${
                              runtimeBadge ? `is-runtime is-${runtimeBadge.tone}` : badgeClass
                            }`}
                          >
                            {badge}
                          </span>
                        ) : null}
                        <span className="tui-ws-sub">
                          <span className="tui-ws-sub-text">{subtitle}</span>
                          {displacedGit ? (
                            <span className={`tui-badge ${badgeClass}`}>{displacedGit}</span>
                          ) : null}
                        </span>
                      </button>
                    );
                  })}
            </div>
          );
        })}
      </div>
      <div className="tui-side-foot">
        <span>{tuiTr(language, 'Mem {value}', { value: `${memory.toFixed(1)} MB` })}</span>
        <span>{tuiTr(language, 'Disk {value}', { value: `${disk.toFixed(2)} GB` })}</span>
      </div>
    </aside>
  );
}
