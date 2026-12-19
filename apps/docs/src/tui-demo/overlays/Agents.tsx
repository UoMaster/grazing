import type { Dispatch } from 'react';
import { tuiT, tuiTr } from '../copy';
import { Hint, Spinner } from '../ui';
import type { Action, Overlay, TuiState } from '../types';

type Props = {
  language: TuiState['language'];
  agents: Extract<Overlay, { kind: 'agents' }>;
  dispatch: Dispatch<Action>;
};

export function AgentsOverlay({ language, agents, dispatch }: Props) {
  const t = (en: string) => tuiT(language, en);
  const tool = agents.tools[agents.selected - 1];
  const title = tuiTr(language, 'Agent tools · {workspace}', { workspace: agents.workspace });
  const name = agents.value.trim() || 'demo';
  return (
    <div className="tui-dialog tui-agents" role="dialog" aria-label={title}>
      <div className="tui-dialog-bar">
        <b>{title}</b>
      </div>
      {agents.step === 'tools' ? (
        <>
          <div className="tui-build-body">
            <div className="tui-section-note">{t('Attach this workspace to an agent tool')}</div>
            <div className="tui-agents-list">
              <button
                type="button"
                tabIndex={-1}
                className={`tui-row tui-agent-row ${agents.selected === 0 ? 'is-selected' : ''}`}
                onClick={() => {
                  dispatch({ type: 'agentMove', delta: -agents.selected });
                  dispatch({ type: 'agentChoose' });
                }}
              >
                <span className="tui-row-mark">{agents.selected === 0 ? '▸' : ' '}</span>
                <span className="tui-row-label">{t('Nothing')}</span>
                <em>{t('Skip')}</em>
              </button>
              {agents.tools.map((item, index) => (
                <button
                  key={item.id}
                  type="button"
                  tabIndex={-1}
                  className={`tui-row tui-agent-row ${agents.selected === index + 1 ? 'is-selected' : ''} ${item.available ? '' : 'is-disabled'}`}
                  onClick={() => {
                    dispatch({ type: 'agentMove', delta: index + 1 - agents.selected });
                    dispatch({ type: 'agentChoose' });
                  }}
                >
                  <span className="tui-row-mark">{agents.selected === index + 1 ? '▸' : ' '}</span>
                  <span className="tui-row-label">{item.name}</span>
                  <em>
                    {item.available
                      ? item.id === 'orca'
                        ? t('Create an Orca project for this workspace')
                        : item.description
                      : item.reason ?? t('Not available')}
                  </em>
                </button>
              ))}
            </div>
            {agents.loading ? (
              <div className="tui-loading">
                <Spinner active /> {t('Fetching agent tools…')}
              </div>
            ) : null}
            {agents.error ? <div className="tui-error">! {agents.error}</div> : null}
          </div>
          <div className="tui-dialog-foot">
            <Hint keys="↑↓" label={t('Move')} />
            <Hint keys="↵" label={t('Choose')} />
            <Hint keys="esc" label={t('Skip')} />
          </div>
        </>
      ) : (
        <div className="tui-build-body">
          <div className="tui-def-row">
            <span>{t('Workspace path')}</span>
            <em>{agents.path}</em>
          </div>
          <div className="tui-def-row">
            <span>{t('Tool')}</span>
            <strong>{tool?.name ?? ''}</strong>
          </div>
          <div className="tui-def-row is-field">
            <span>{t('Project name')}</span>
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
                aria-label={t('Project name')}
              />
            </div>
          </div>
          {agents.previewLoading ? (
            <div className="tui-loading">
              <Spinner active /> {t('Checking existing Orca projects…')}
            </div>
          ) : (
            <div className="tui-build-note is-accent">
              {tuiTr(language, 'Create Orca project “{name}”', { name })}
            </div>
          )}
          <div className="tui-build-note">{t('Confirming attaches the workspace folder and opens or switches to Orca')}</div>
          {agents.error ? <div className="tui-error">! {agents.error}</div> : null}
          {agents.attaching ? (
            <div className="tui-loading">
              <Spinner active /> {t('Attaching…')}
            </div>
          ) : (
            <div className="tui-build-note is-dim">{t('The workspace path is added as a folder project')}</div>
          )}
        </div>
      )}
      {agents.step === 'name' ? (
        <div className="tui-dialog-actions">
          <button type="button" tabIndex={-1} className="tui-button is-accent" onClick={() => dispatch({ type: 'agentSubmit' })}>
            ↵ {t('Attach')}
          </button>
          <button type="button" tabIndex={-1} className="tui-button is-secondary" onClick={() => dispatch({ type: 'agentBack' })}>
            esc {t('Back')}
          </button>
        </div>
      ) : null}
    </div>
  );
}
