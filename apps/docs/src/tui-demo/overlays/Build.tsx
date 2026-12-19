import type { Dispatch, KeyboardEvent } from 'react';
import { visibleBuildProjects } from '../state';
import { branchesFor } from '../data';
import { tuiT, tuiTr } from '../copy';
import { Hint, Spinner } from '../ui';
import type { Action, BuildState, TuiState } from '../types';

type Props = {
  state: TuiState;
  build: BuildState;
  dispatch: Dispatch<Action>;
};

const createSteps = ['Source', 'Intent', 'Name', 'Base', 'Preview'];
const addSteps = ['Projects', 'Base', 'Preview'];

function stepIndex(build: BuildState) {
  if (build.step === 'projects') return 0;
  if (build.step === 'intent') return 1;
  if (build.step === 'name') return 2;
  if (build.step === 'preview') return build.mode === 'create' ? 4 : 2;
  return build.mode === 'create' ? 3 : 1;
}

function inputKeys(event: KeyboardEvent<HTMLInputElement>, run: () => void, back: () => void) {
  if (event.key === 'Enter') {
    event.preventDefault();
    run();
  } else if (event.key === 'Escape') {
    event.preventDefault();
    back();
  }
}

export function BuildOverlay({ state, build, dispatch }: Props) {
  const language = state.language;
  const t = (en: string) => tuiT(language, en);
  const tr = (en: string, args: Record<string, string | number>) => tuiTr(language, en, args);
  const steps = build.mode === 'create' ? createSteps : addSteps;
  const current = stepIndex(build);
  const visible = visibleBuildProjects(build);
  const selectedProjects = build.projects.filter((item) => build.selected.includes(item.name));
  const baseProject = selectedProjects[build.baseCursor];
  const group = build.dir.split('/').filter(Boolean).pop() ?? 'apps';
  const workspace = state.workspaces.find((entry) => entry.id === build.targetId);
  const workspaceName = build.mode === 'create' ? build.chosen.trim() : workspace?.branch ?? '';
  const reference = build.mode === 'create' ? `${group}/${workspaceName}` : workspace?.reference ?? '';
  const previewPath = build.mode === 'create' ? `~/.grazing/workspace/${group}/${workspaceName}` : workspace?.path ?? '';
  const previewProjects = selectedProjects.map((item) => ({
    name: item.name,
    base: build.bases[item.name] ?? item.branch,
    worktree: `${previewPath}/${item.name}`
  }));
  const conflicts: { text: string; path?: string }[] = [];
  if (build.step === 'preview') {
    if (build.mode === 'create') {
      if (state.workspaces.some((entry) => entry.group === group && entry.name === workspaceName)) {
        conflicts.push({ text: tr('Workspace directory already exists: {path}', { path: previewPath }) });
      }
      for (const item of selectedProjects) {
        if (branchesFor(item.name).includes(workspaceName)) {
          conflicts.push({
            text: tr('{project}: branch {branch} already exists', { project: item.name, branch: workspaceName })
          });
        }
      }
    } else if (workspace) {
      for (const item of selectedProjects) {
        if (workspace.projects.some((entry) => entry.name === item.name)) {
          conflicts.push({ text: tr('{project} is already in the workspace', { project: item.name }) });
        }
        if (branchesFor(item.name).includes(workspaceName)) {
          conflicts.push({
            text: tr('{project}: branch {branch} already exists', { project: item.name, branch: workspaceName })
          });
        }
      }
    }
  }
  const nextLabel =
    build.step === 'bases'
      ? `c ${t('Preview')}`
      : build.step === 'preview'
        ? `↵ ${t('Confirm')}`
        : `↵ ${t('Next')}`;
  const title = build.mode === 'create' ? t('New workspace') : t('Add projects');

  return (
    <div className="tui-dialog tui-build" role="dialog" aria-label={title}>
      <div className="tui-dialog-bar">
        <b>{title}</b>
      </div>
      <div className="tui-steps">
        {steps.map((step, index) => (
          <span key={step} className={index === current ? 'is-active' : index < current ? 'is-done' : ''}>
            {index > 0 ? '› ' : ''}
            {index + 1}. {t(step)}
          </span>
        ))}
      </div>
      <div className="tui-build-body">
        {build.step === 'projects' ? (
          <>
            <div className="tui-field-label">
              {t('Directory')}
              <span>{t('enter Scan · tab Projects')}</span>
            </div>
            <div className="tui-field">
              <input
                value={build.dir}
                spellCheck={false}
                onChange={(event) => dispatch({ type: 'buildDir', value: event.target.value })}
                onKeyDown={(event) => inputKeys(event, () => dispatch({ type: 'buildScan' }), () => dispatch({ type: 'buildBack' }))}
                aria-label={t('Directory')}
              />
            </div>
            <div className="tui-build-meta">
              {build.scanning ? (
                <span className="tui-loading">
                  <Spinner active /> {t('Scanning directory…')}
                </span>
              ) : (
                <span>
                  {build.projects.length === 1
                    ? tr('1 project · {selected} selected', { selected: build.selected.length })
                    : tr('{count} projects · {selected} selected', {
                        count: build.projects.length,
                        selected: build.selected.length
                      })}
                </span>
              )}
              {build.error ? <span className="tui-error">! {build.error}</span> : null}
            </div>
            <div className="tui-field-label">
              {t('Projects')}
              <span>/ {t('Filter')} · space {t('Select')} · a {t('All')}</span>
            </div>
            <div className="tui-field is-filter">
              <span>/</span>
              <input
                value={build.filter}
                spellCheck={false}
                placeholder={t('Filter')}
                onChange={(event) => dispatch({ type: 'buildFilter', value: event.target.value })}
                onKeyDown={(event) => {
                  if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
                    event.preventDefault();
                    dispatch({ type: 'buildMove', delta: event.key === 'ArrowDown' ? 1 : -1 });
                  } else if (event.key === 'Enter') {
                    event.preventDefault();
                    dispatch({ type: 'buildNext' });
                  } else if (event.key === 'Escape') {
                    event.preventDefault();
                    dispatch({ type: 'buildBack' });
                  }
                }}
                aria-label={t('Type to filter')}
              />
            </div>
            <div className="tui-build-list">
              {visible.length === 0 ? (
                <div className="tui-row-note">{build.scanning ? t('Scanning…') : t('No projects · change the directory')}</div>
              ) : null}
              {visible.map((index, position) => {
                const item = build.projects[index];
                if (!item) return null;
                const selected = build.selected.includes(item.name);
                const marker = item.exists ? '·' : selected ? '●' : '○';
                const status = item.exists
                  ? t('In workspace')
                  : !item.hasCommits
                    ? t('No commits')
                    : item.changes === 0
                      ? t('Clean')
                      : tr('{count} changes', { count: item.changes });
                return (
                  <button
                    key={item.name}
                    type="button"
                    tabIndex={-1}
                    className={`tui-row tui-build-row ${position === build.cursor ? 'is-selected' : ''} ${item.exists ? 'is-existing' : ''}`}
                    onClick={() => {
                      if (item.exists) return;
                      dispatch({ type: 'buildMove', delta: position - build.cursor });
                      dispatch({ type: 'buildToggle' });
                    }}
                  >
                    <span className="tui-row-mark">{position === build.cursor ? '▸' : ' '}</span>
                    <span className={`tui-marker ${selected ? 'is-on' : ''}`}>{marker}</span>
                    <span className="tui-row-label">{item.name}</span>
                    <em>{status}</em>
                  </button>
                );
              })}
            </div>
          </>
        ) : null}

        {build.step === 'intent' ? (
          <>
            <div className="tui-build-kicker">{t('What are you working on?')}</div>
            <div className="tui-field is-large">
              <input
                autoFocus
                value={build.intent}
                spellCheck={false}
                placeholder={t('Add passkey login')}
                onChange={(event) => dispatch({ type: 'buildIntent', value: event.target.value })}
                onKeyDown={(event) => {
                  if (event.key === 'Tab') {
                    event.preventDefault();
                    dispatch({ type: 'buildNext' });
                    dispatch({ type: 'buildManualMode', value: true });
                  } else {
                    inputKeys(event, () => dispatch({ type: 'buildNext' }), () => dispatch({ type: 'buildBack' }));
                  }
                }}
                aria-label={t('Intent')}
              />
            </div>
            <div className="tui-build-note">{t('Describe the change in any language · the model returns three branch names')}</div>
            <div className="tui-build-note tui-hint-row"><Hint keys="tab" label={t('Type a name yourself')} /></div>
            {build.error ? <div className="tui-error">! {build.error}</div> : null}
          </>
        ) : null}

        {build.step === 'name' ? (
          build.namesLoading ? (
            <>
              <div className="tui-loading is-large">
                <Spinner active /> {t('Asking the model for three branch names…')}
              </div>
              <div className="tui-build-intent">↳ {build.intent}</div>
            </>
          ) : build.manualMode || build.names.length === 0 ? (
            <>
              <div className="tui-build-kicker">{t('Branch name')}</div>
              <div className="tui-field is-large">
                <input
                  autoFocus
                  value={build.manual}
                  spellCheck={false}
                  placeholder="add-passkey-auth"
                  onChange={(event) => dispatch({ type: 'buildManual', value: event.target.value })}
                  onKeyDown={(event) => {
                    if (event.key === 'Tab') {
                      event.preventDefault();
                      dispatch({ type: 'buildManualMode', value: false });
                    } else {
                      inputKeys(event, () => dispatch({ type: 'buildNameUse' }), () => dispatch({ type: 'buildBack' }));
                    }
                  }}
                  aria-label={t('Branch name')}
                />
              </div>
              <div className="tui-build-note">{t('Lowercase letters, digits, and single hyphens · this is also the directory name')}</div>
              {build.error ? <div className="tui-error">! {build.error}</div> : null}
            </>
          ) : (
            <>
              <div className="tui-build-kicker">{t('Branch name')}</div>
              <div className="tui-build-note">↳ {build.intent}</div>
              <div className="tui-build-list is-names">
                {build.names.map((name, index) => (
                  <button
                    key={name}
                    type="button"
                    tabIndex={-1}
                    className={`tui-row tui-build-row ${index === build.nameCursor ? 'is-selected' : ''}`}
                    onClick={() => {
                      dispatch({ type: 'buildNameMove', delta: index - build.nameCursor });
                      dispatch({ type: 'buildNameUse' });
                    }}
                  >
                    <span className="tui-row-mark">{index === build.nameCursor ? '▸' : ' '}</span>
                    <span className="tui-marker is-on">{index === build.nameCursor ? '●' : '○'}</span>
                    <span className="tui-row-label">
                      {index + 1} {name}
                    </span>
                  </button>
                ))}
              </div>
              {build.error ? <div className="tui-error">! {build.error}</div> : null}
              <div className="tui-build-note tui-hint-row"><Hint keys="1/2/3" label={t('Choose')} /><Hint keys="r" label={t('Regenerate')} /><Hint keys="tab" label={t('Type a name')} /></div>
            </>
          )
        ) : null}

        {build.step === 'bases' ? (
          <>
            <div className="tui-field-label">
              {t('Base branches')}
              <span><b>enter</b> {t('Change')}</span>
            </div>
            <div className="tui-build-list is-bases">
              {selectedProjects.length === 0 ? <div className="tui-row-note">{t('No projects')}</div> : null}
              {selectedProjects.map((item, index) => (
                <button
                  key={item.name}
                  type="button"
                  tabIndex={-1}
                  className={`tui-row tui-build-row ${index === build.baseCursor ? 'is-selected' : ''}`}
                  onClick={() => {
                    dispatch({ type: 'baseMove', delta: index - build.baseCursor });
                    dispatch({ type: 'pickerOpen', project: item.name });
                  }}
                >
                  <span className="tui-row-mark">{index === build.baseCursor ? '▸' : ' '}</span>
                  <span className="tui-row-label">{item.name}</span>
                  <em>{build.bases[item.name] ?? item.branch}</em>
                </button>
              ))}
            </div>
            {build.error ? <div className="tui-error">! {build.error}</div> : null}
            <div className="tui-build-note">
              {baseProject
                ? tr('Choose a base branch for {project}', { project: baseProject.name })
                : t('Select at least one project')}
            </div>
          </>
        ) : null}

        {build.step === 'preview' ? (
          <>
            <div className="tui-build-kicker">{tr('Workspace {workspace}', { workspace: reference })}</div>
            <div className="tui-build-note">{tr('Path: {path}', { path: previewPath })}</div>
            <div className="tui-build-note">{tr('Branch {branch}', { branch: workspaceName })}</div>
            {build.intent.trim() ? (
              <div className="tui-build-note">{tr('Intent {intent}', { intent: build.intent.trim() })}</div>
            ) : null}
            <div className="tui-build-note">
              {build.mode === 'create'
                ? tr('AGENTS.md copied from {path}', { path: `${build.dir}/AGENTS.md` })
                : t('No AGENTS.md copied')}
            </div>
            <div className="tui-preview-table">
              <div className="tui-preview-row is-head">
                <span>{t('Project')}</span>
                <span>{t('Base')}</span>
                <span>{t('Worktree')}</span>
              </div>
              {previewProjects.map((item) => (
                <div key={item.name} className="tui-preview-row">
                  <span>{item.name}</span>
                  <span>{item.base}</span>
                  <span>{item.worktree}</span>
                </div>
              ))}
            </div>
            {conflicts.length > 0 ? (
              <div className="tui-preflight is-error">
                <b>{tr('{count} conflict(s) must be resolved before continuing', { count: conflicts.length })}</b>
                {conflicts.map((conflict) => (
                  <span key={conflict.text}>! {conflict.text}</span>
                ))}
              </div>
            ) : null}
          </>
        ) : null}
      </div>
      <div className="tui-dialog-actions tui-build-actions">
        <button type="button" tabIndex={-1} className="tui-button is-secondary" onClick={() => dispatch({ type: 'buildBack' })}>
          esc {build.step === 'projects' ? t('Close') : t('Back')}
        </button>
        {build.step === 'projects' ? (
          <button type="button" tabIndex={-1} className="tui-button is-secondary" onClick={() => dispatch({ type: 'buildToggleAll' })}>
            a {t('All')}
          </button>
        ) : null}
        <button type="button" tabIndex={-1} className="tui-button is-accent tui-build-next" onClick={() => dispatch({ type: 'buildNext' })}>
          {nextLabel}
        </button>
      </div>
    </div>
  );
}
