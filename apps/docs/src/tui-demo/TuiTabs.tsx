import type { Dispatch } from 'react';
import { relativeUpdated, workspaceHealth, workspaceSummary } from './data';
import { selectedWorkspace } from './state';
import { tuiT, tuiTr } from './copy';
import type { Action, TuiState, View } from './types';
import { Spinner } from './ui';

type Props = {
  state: TuiState;
  dispatch: Dispatch<Action>;
};

export function TuiTabs({ state, dispatch }: Props) {
  const workspace = selectedWorkspace(state);
  const language = state.language;
  const health = workspace ? workspaceHealth(workspace) : 'yellow';
  const summary = workspace ? workspaceSummary(workspace, language) : tuiT(language, 'No workspace');
  const age = relativeUpdated(state.refreshedAt, language);
  const ageText = age.charAt(0).toLowerCase() + age.slice(1);
  const tabs: { view: View; index: string; label: string }[] = [
    { view: 'overview', index: '1', label: tuiT(language, 'Overview') },
    { view: 'changes', index: '2', label: tuiT(language, 'Changes') },
    { view: 'activity', index: '3', label: tuiT(language, 'Activity') }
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
        <em>{tuiTr(language, 'Status {age}', { age: ageText })}</em>
      </div>
    </div>
  );
}
