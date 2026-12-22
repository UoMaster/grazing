import { useEffect, useRef, type Dispatch } from 'react';
import { tuiT, tuiTr } from '../copy';
import { runtimeForWorkspace, runtimeOverviewLine, runtimeServiceLabel } from '../runtime';
import { selectedWorkspace } from '../state';
import { Hint } from '../ui';
import type { Action, TuiState } from '../types';

export function RuntimeOverlay({ state, dispatch }: { state: TuiState; dispatch: Dispatch<Action> }) {
  const workspace = selectedWorkspace(state);
  const project = runtimeForWorkspace(state, workspace);
  const language = state.language;
  const t = (en: string) => tuiT(language, en);
  const logRef = useRef<HTMLDivElement>(null);
  const logCount = project?.logs.length ?? 0;
  useEffect(() => {
    const node = logRef.current;
    if (node) node.scrollTop = node.scrollHeight;
  }, [logCount]);
  useEffect(() => {
    const onKey = (event: globalThis.KeyboardEvent) => {
      if (event.metaKey || event.altKey || event.ctrlKey) return;
      const node = logRef.current;
      if (!node) return;
      if (event.key === 'j' || event.key === 'ArrowDown') {
        event.preventDefault();
        node.scrollBy({ top: 48 });
      } else if (event.key === 'k' || event.key === 'ArrowUp') {
        event.preventDefault();
        node.scrollBy({ top: -48 });
      } else if (event.key === 'g') {
        event.preventDefault();
        node.scrollTop = 0;
      } else if (event.key === 'G') {
        event.preventDefault();
        node.scrollTop = node.scrollHeight;
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);

  return (
    <div className="tui-dialog tui-runtime" role="dialog" aria-label={t('Runtime')}>
      <div className="tui-dialog-bar">
        <b>{workspace ? tuiTr(language, 'Runtime · {reference}', { reference: workspace.reference }) : t('Runtime')}</b>
      </div>
      <div className="tui-runtime-body">
        {!project || !project.configured ? (
          <div className="tui-runtime-line is-warning">
            {project?.configError
              ? tuiTr(language, '! Invalid runtime config · {error}', { error: project.configError })
              : tuiTr(language, '! Not configured · add .grazing/runtime.toml to {source}', { source: workspace?.source ?? '' })}
          </div>
        ) : (
          <>
            <div className="tui-runtime-section">{t('Status')}</div>
            <div className="tui-runtime-line">{runtimeOverviewLine(project, language)}</div>
            <div className="tui-runtime-line is-muted">
              {tuiTr(language, 'Active {reference}', { reference: project.active?.reference ?? '-' })}
            </div>
            {project.params.length > 0 ? (
              <div className="tui-runtime-line is-muted">
                {tuiTr(language, 'Params {params}', {
                  params: project.params
                    .map((param) => `${param.name}=${(project.active?.params ?? project.workspaces[workspace?.id ?? ''] ?? {})[param.name] ?? param.default}`)
                    .join(' · ')
                })}
              </div>
            ) : null}
            {project.verify ? (
              <div className={`tui-runtime-line ${project.verify.ok ? 'is-success' : 'is-danger'}`}>
                {project.verify.ok ? `✓ ${t('Verify passed')}` : `✕ ${t('Verify failed')}${project.verify.error ? ` · ${project.verify.error}` : ''}`}
              </div>
            ) : null}
            {project.lastError ? <div className="tui-runtime-line is-danger">! {project.lastError}</div> : null}
            <div className="tui-runtime-section">{t('Services')}</div>
            {project.services.length === 0 ? (
              <div className="tui-runtime-line is-muted">{t('No services declared')}</div>
            ) : (
              project.services.map((service) => (
                <div
                  key={service.name}
                  className={`tui-runtime-line ${
                    service.healthy === true ? 'is-success' : service.healthy === false ? 'is-danger' : 'is-muted'
                  }`}
                >
                  {service.healthy === true ? '●' : service.healthy === false ? '✕' : '○'} {service.name} · {service.url} ·{' '}
                  {runtimeServiceLabel(service, language)}
                </div>
              ))
            )}
            <div className="tui-runtime-section">{t('Log')}</div>
            <div className="tui-runtime-log" ref={logRef}>
              {project.logs.length === 0 ? (
                <div className="tui-runtime-line is-muted">{t('No log lines yet')}</div>
              ) : (
                project.logs.slice(-200).map((line) => (
                  <div
                    key={line.seq}
                    className={`tui-runtime-line ${
                      line.stream === 'stderr'
                        ? 'is-warning'
                        : line.stream === 'stdout'
                          ? 'is-output'
                          : line.text.startsWith('✓')
                            ? 'is-success'
                            : line.text.startsWith('✕') || line.text.startsWith('!')
                              ? 'is-danger'
                              : 'is-muted'
                    }`}
                  >
                    {line.text}
                  </div>
                ))
              )}
            </div>
          </>
        )}
      </div>
      <div className="tui-dialog-foot">
        <Hint keys="j/k" label={t('Scroll')} />
        <Hint keys="esc" label={t('Close')} onClick={() => dispatch({ type: 'closeOverlay' })} />
      </div>
    </div>
  );
}
