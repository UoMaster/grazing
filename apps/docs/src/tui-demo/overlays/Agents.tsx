import type { Dispatch } from 'react';
import { Spinner } from '../ui';
import type { Action, Overlay } from '../types';

type Props = {
  agents: Extract<Overlay, { kind: 'agents' }>;
  dispatch: Dispatch<Action>;
};

export function AgentsOverlay({ agents, dispatch }: Props) {
  const tool = agents.tools[agents.selected - 1];
  return (
    <div className="tui-dialog tui-agents" role="dialog" aria-label="agent tools">
      <div className="tui-dialog-bar">
        <b>agent tools</b>
        <span>attach this workspace to an agent tool</span>
      </div>
      {agents.step === 'tools' ? (
        <div className="tui-build-body">
          <div className="tui-field-label">
            workspace
            <span>{agents.workspace}</span>
          </div>
          <div className="tui-build-list">
            <button
              type="button"
              tabIndex={-1}
              className={`tui-build-row ${agents.selected === 0 ? 'is-cursor' : ''}`}
              onClick={() => {
                dispatch({ type: 'agentMove', delta: -agents.selected });
                dispatch({ type: 'agentChoose' });
              }}
            >
              <span>Nothing</span>
              <em>skip</em>
            </button>
            {agents.tools.map((item, index) => (
              <button
                key={item.id}
                type="button"
                tabIndex={-1}
                className={`tui-build-row ${agents.selected === index + 1 ? 'is-cursor' : ''}`}
                onClick={() => {
                  dispatch({ type: 'agentMove', delta: index + 1 - agents.selected });
                  dispatch({ type: 'agentChoose' });
                }}
              >
                <span>{item.name}</span>
                <em>{item.available ? item.description : (item.reason ?? 'not available')}</em>
              </button>
            ))}
          </div>
          {agents.loading ? (
            <div className="tui-loading">
              <Spinner active /> fetching agent tools…
            </div>
          ) : null}
          {agents.error ? <div className="tui-error">! {agents.error}</div> : null}
          <div className="tui-build-note">the workspace path is added as a folder project</div>
        </div>
      ) : (
        <div className="tui-build-body">
          <div className="tui-field-label">tool</div>
          <div className="tui-build-note">{tool?.name ?? ''}</div>
          <div className="tui-field-label">
            project name
            <span>{agents.path}</span>
          </div>
          <div className="tui-field">
            <input
              autoFocus
              value={agents.value}
              spellCheck={false}
              onChange={(event) => dispatch({ type: 'agentValue', value: event.target.value })}
              onKeyDown={(event) => {
                if (event.key === 'Enter') {
                  event.preventDefault();
                  dispatch({ type: 'agentSubmit' });
                } else if (event.key === 'Escape') {
                  event.preventDefault();
                  dispatch({ type: 'agentBack' });
                }
              }}
              aria-label="project name"
            />
          </div>
          <div className="tui-build-note">
            will create a new Orca project named “{agents.value.trim() || 'demo'}”
          </div>
          <div className="tui-build-note">confirming attaches the workspace folder and opens or switches to Orca</div>
          {agents.error ? <div className="tui-error">! {agents.error}</div> : null}
          {agents.attaching ? (
            <div className="tui-loading">
              <Spinner active /> attaching…
            </div>
          ) : (
            <div className="tui-build-note">attach registers the folder project, then switches to Orca</div>
          )}
        </div>
      )}
      <div className="tui-dialog-actions">
        {agents.step === 'name' ? (
          <>
            <button type="button" tabIndex={-1} className="tui-button is-ghost" onClick={() => dispatch({ type: 'agentBack' })}>
              back <kbd>esc</kbd>
            </button>
            <button type="button" tabIndex={-1} className="tui-button is-accent" onClick={() => dispatch({ type: 'agentSubmit' })}>
              attach <kbd>↵</kbd>
            </button>
          </>
        ) : (
          <button type="button" tabIndex={-1} className="tui-button is-ghost" onClick={() => dispatch({ type: 'closeOverlay' })}>
            skip <kbd>esc</kbd>
          </button>
        )}
      </div>
      <div className="tui-dialog-foot">
        {agents.step === 'tools' ? <span>↑↓ move · ↵ choose · esc skip</span> : <span>type name · ↵ attach · esc back</span>}
        <span>{tool ? tool.name : 'Nothing'}</span>
      </div>
    </div>
  );
}
