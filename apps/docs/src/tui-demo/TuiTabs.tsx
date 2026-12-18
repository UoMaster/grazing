import type { Dispatch } from 'react';
import { relativeUpdated, workspaceHealth, workspaceSummary } from './data';
import { selectedWorkspace } from './state';
import type { Action, TuiState, View } from './types';
import { Spinner } from './ui';

type Props = {
  state: TuiState;
  dispatch: Dispatch<Action>;
};

const labels = (language: TuiState['language']) =>
  language === '简体中文'
    ? { overview: '概览', changes: '改动', activity: '活动' }
    : { overview: 'overview', changes: 'changes', activity: 'activity' };

export function TuiTabs({ state, dispatch }: Props) {
  const workspace = selectedWorkspace(state);
  const health = workspace ? workspaceHealth(workspace) : 'yellow';
  const summary = workspace ? workspaceSummary(workspace) : 'no workspace';
  const copy = labels(state.language);
  const tabs: { view: View; index: string; label: string }[] = [
    { view: 'overview', index: '1', label: copy.overview },
    { view: 'changes', index: '2', label: copy.changes },
    { view: 'activity', index: '3', label: copy.activity }
  ];
  return (
    <div className="tui-tabs" role="tablist" aria-label="dashboard views">
      {tabs.map((tab) => (
        <button
          key={tab.view}
          type="button"
          tabIndex={-1}
          role="tab"
          aria-selected={state.view === tab.view}
          className={`tui-tab ${state.view === tab.view ? 'is-active' : ''}`}
          onClick={() => dispatch({ type: 'setView', view: tab.view })}
        >
          <b>{tab.index}</b>
          {tab.view === 'activity' && state.job ? <Spinner active /> : null}
          {tab.label}
        </button>
      ))}
      <div className="tui-tabs-summary">
        <span className={`tui-dot is-${health}`} />
        <span>{summary}</span>
        <em>{relativeUpdated(state.refreshedAt)}</em>
      </div>
    </div>
  );
}
