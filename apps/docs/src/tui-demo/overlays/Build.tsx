import type { Dispatch, KeyboardEvent } from 'react';
import { visibleBuildProjects } from '../state';
import { branchesFor } from '../data';
import { Spinner } from '../ui';
import type { Action, BuildState, TuiState } from '../types';

type Props = {
  state: TuiState;
  build: BuildState;
  dispatch: Dispatch<Action>;
};

const createSteps = ['source', 'intent', 'name', 'base', 'preview'];
const addSteps = ['projects', 'base', 'preview'];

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
  const steps = build.mode === 'create' ? createSteps : addSteps;
  const current = stepIndex(build);
  const visible = visibleBuildProjects(build);
  const selectedProjects = build.projects.filter((item) => build.selected.includes(item.name));
  const cursorProject = build.projects[visible[build.cursor] ?? -1];
  const baseProject = selectedProjects[build.baseCursor];
  const group = build.dir.split('/').filter(Boolean).pop() ?? 'apps';
  const workspace = state.workspaces.find((entry) => entry.id === build.targetId);
  const workspaceName = build.mode === 'create' ? build.chosen.trim() : workspace?.branch ?? '';
  const previewPath = build.mode === 'create' ? `~/.grazing/workspace/${group}/${workspaceName}` : workspace?.path ?? '';
  const previewProjects = selectedProjects.map((item) => ({
    name: item.name,
    base: build.bases[item.name] ?? item.branch,
    worktree: `${previewPath}/${item.name}`
  }));
  const conflicts: string[] = [];
  if (build.step === 'preview') {
    if (build.mode === 'create') {
      if (state.workspaces.some((entry) => entry.group === group && entry.name === workspaceName)) {
        conflicts.push(`workspace directory already exists: ${previewPath}`);
      }
      for (const item of selectedProjects) {
        if (branchesFor(item.name).includes(workspaceName)) conflicts.push(`${item.name}: branch ${workspaceName} already exists`);
      }
    } else if (workspace) {
      for (const item of selectedProjects) {
        if (workspace.projects.some((entry) => entry.name === item.name)) {
          conflicts.push(`${item.name} is already in the workspace`);
        }
        if (branchesFor(item.name).includes(workspaceName)) conflicts.push(`${item.name}: branch ${workspaceName} already exists`);
      }
    }
  }

  const nextLabel =
    build.step === 'projects'
      ? 'next'
      : build.step === 'intent'
        ? '3 names'
        : build.step === 'name'
          ? 'use name'
          : build.step === 'bases'
            ? 'preview'
            : 'confirm';

  return (
    <div className="tui-dialog tui-build" role="dialog" aria-label={build.mode === 'create' ? 'new workspace' : 'add projects'}>
      <div className="tui-dialog-bar">
        <b>{build.mode === 'create' ? 'new workspace' : 'add projects'}</b>
        <div className="tui-steps">
          {steps.map((step, index) => (
            <span key={step} className={index === current ? 'is-active' : index < current ? 'is-done' : ''}>
              {index > 0 ? '› ' : ''}
              {index + 1}. {step}
            </span>
          ))}
        </div>
      </div>
      <div className="tui-build-body">
        {build.step === 'projects' ? (
          <>
            <div className="tui-field-label">
              directory
              <span>enter scan · esc close</span>
            </div>
            <div className="tui-field">
              <input
                value={build.dir}
                spellCheck={false}
                onChange={(event) => dispatch({ type: 'buildDir', value: event.target.value })}
                onKeyDown={(event) => inputKeys(event, () => dispatch({ type: 'buildScan' }), () => dispatch({ type: 'buildBack' }))}
                aria-label="source directory"
              />
            </div>
            <div className="tui-build-meta">
              {build.scanning ? (
                <span className="tui-loading">
                  <Spinner active /> scanning directory…
                </span>
              ) : (
                <span>
                  {build.projects.length} projects · {build.selected.length} selected
                </span>
              )}
              {build.error ? <span className="tui-error">! {build.error}</span> : null}
            </div>
            <div className="tui-field-label">
              projects
              <span>/ filter · space select · a all</span>
            </div>
            <div className="tui-field is-filter">
              <span>/</span>
              <input
                value={build.filter}
                spellCheck={false}
                placeholder="filter"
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
                aria-label="filter projects"
              />
            </div>
            <div className="tui-build-list">
              {visible.length === 0 ? <div className="tui-row-note">{build.scanning ? 'scanning…' : 'no projects · change the directory'}</div> : null}
              {visible.map((index, position) => {
                const item = build.projects[index];
                if (!item) return null;
                const selected = build.selected.includes(item.name);
                const marker = item.exists ? '·' : selected ? '●' : '○';
                return (
                  <button
                    key={item.name}
                    type="button"
                    tabIndex={-1}
                    className={`tui-build-row ${position === build.cursor ? 'is-cursor' : ''} ${item.exists ? 'is-existing' : ''}`}
                    onClick={() => {
                      if (item.exists) return;
                      dispatch({ type: 'buildMove', delta: position - build.cursor });
                      dispatch({ type: 'buildToggle' });
                    }}
                  >
                    <span className={`tui-marker ${selected ? 'is-on' : ''}`}>{marker}</span>
                    <span>{item.name}</span>
                    <em>{item.exists ? 'already added' : item.branch}</em>
                  </button>
                );
              })}
            </div>
          </>
        ) : null}

        {build.step === 'intent' ? (
          <>
            <div className="tui-build-kicker">What are you working on?</div>
            <div className="tui-field is-large">
              <input
                autoFocus
                value={build.intent}
                spellCheck={false}
                placeholder="add passkey login"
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
                aria-label="workspace intent"
              />
            </div>
            <div className="tui-build-note">
              <span className="tui-chip">deepseek-flash</span> thinking disabled · three names come back fast
            </div>
            <div className="tui-build-note">describe the work · tab type a name instead</div>
            {build.error ? <div className="tui-error">! {build.error}</div> : null}
          </>
        ) : null}

        {build.step === 'name' ? (
          build.namesLoading ? (
            <>
              <div className="tui-loading is-large">
                <Spinner active /> asking the model for three branch names…
              </div>
              <div className="tui-build-intent">↳ {build.intent}</div>
              <div className="tui-build-note">tab type a name · esc back</div>
            </>
          ) : build.manualMode || build.names.length === 0 ? (
            <>
              <div className="tui-build-kicker">branch name</div>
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
                  aria-label="branch name"
                />
              </div>
              <div className="tui-build-note">lowercase letters, digits, and single hyphens · also the directory name</div>
              {build.error ? <div className="tui-error">! {build.error}</div> : null}
              <div className="tui-build-note">enter use · tab suggestions · esc back</div>
            </>
          ) : (
            <>
              <div className="tui-build-kicker">branch name</div>
              <div className="tui-build-note">↳ {build.intent}</div>
              <div className="tui-build-list is-names">
                {build.names.map((name, index) => (
                  <button
                    key={name}
                    type="button"
                    tabIndex={-1}
                    className={`tui-build-row ${index === build.nameCursor ? 'is-cursor' : ''}`}
                    onClick={() => {
                      dispatch({ type: 'buildNameMove', delta: index - build.nameCursor });
                      dispatch({ type: 'buildNameUse' });
                    }}
                  >
                    <span className="tui-marker is-on">{index === build.nameCursor ? '●' : '○'}</span>
                    <span>
                      {index + 1} &nbsp; {name}
                    </span>
                  </button>
                ))}
              </div>
              {build.error ? <div className="tui-error">! {build.error}</div> : null}
              <div className="tui-build-note">enter use · r regenerate · tab type a name · esc back</div>
            </>
          )
        ) : null}

        {build.step === 'bases' ? (
          <>
            <div className="tui-field-label">
              base branches
              <span>enter change · c preview</span>
            </div>
            <div className="tui-build-list is-bases">
              {selectedProjects.length === 0 ? <div className="tui-row-note">no projects selected</div> : null}
              {selectedProjects.map((item, index) => (
                <button
                  key={item.name}
                  type="button"
                  tabIndex={-1}
                  className={`tui-build-row ${index === build.baseCursor ? 'is-cursor' : ''}`}
                  onClick={() => {
                    dispatch({ type: 'baseMove', delta: index - build.baseCursor });
                    dispatch({ type: 'pickerOpen', project: item.name });
                  }}
                >
                  <span>{item.name}</span>
                  <em>{build.bases[item.name] ?? item.branch}</em>
                </button>
              ))}
            </div>
            {build.error ? <div className="tui-error">! {build.error}</div> : null}
            <div className="tui-build-note">
              {baseProject
                ? `${baseProject.name} will branch from ${build.bases[baseProject.name] ?? baseProject.branch}`
                : 'choose a base branch for each project'}
            </div>
            <div className="tui-build-note">enter change base · c preview · esc back</div>
          </>
        ) : null}

        {build.step === 'preview' ? (
          <>
            <div className="tui-build-kicker">workspace {build.mode === 'create' ? `${group}/${workspaceName}` : workspace?.reference}</div>
            <div className="tui-build-note">path: {previewPath}</div>
            <div className="tui-build-note">
              branch {workspaceName}
              {build.intent.trim() ? ` · intent ${build.intent.trim()}` : ''}
            </div>
            <div className="tui-build-note">
              {build.mode === 'create' ? `AGENTS.md copied from ${build.dir}/AGENTS.md` : 'no AGENTS.md copied'}
            </div>
            <div className="tui-build-list is-bases">
              {previewProjects.map((item) => (
                <div key={item.name} className="tui-build-row">
                  <span>{item.name}</span>
                  <em>
                    {item.base} → {item.worktree}
                  </em>
                </div>
              ))}
            </div>
            {conflicts.map((conflict) => (
              <div key={conflict} className="tui-error">
                ! {conflict}
              </div>
            ))}
            {conflicts.length > 0 ? (
              <div className="tui-build-note">resolve conflicts before continuing</div>
            ) : (
              <div className="tui-build-note">confirm to run; nothing is changed before this step</div>
            )}
          </>
        ) : null}
      </div>
      <div className="tui-dialog-actions">
        <button type="button" tabIndex={-1} className="tui-button is-ghost" onClick={() => dispatch({ type: 'buildBack' })}>
          back <kbd>esc</kbd>
        </button>
        {build.step === 'name' && !build.manualMode && !build.namesLoading && build.names.length > 0 ? (
          <button type="button" tabIndex={-1} className="tui-button is-ghost" onClick={() => dispatch({ type: 'buildNamesLoading' })}>
            regenerate <kbd>r</kbd>
          </button>
        ) : null}
        <button
          type="button"
          tabIndex={-1}
          className="tui-button is-accent"
          onClick={() => dispatch({ type: 'buildNext' })}
        >
          {nextLabel} <kbd>{build.step === 'bases' ? 'c' : '↵'}</kbd>
        </button>
      </div>
      <div className="tui-dialog-foot">
        {build.step === 'projects' ? <span>space select · a all · ↵ next</span> : null}
        {build.step === 'intent' ? <span>↵ 3 names · tab type a name</span> : null}
        {build.step === 'name' ? <span>↵ use · r regenerate · tab manual</span> : null}
        {build.step === 'bases' ? <span>↵ base · c preview</span> : null}
        {build.step === 'preview' ? <span>↵ confirm · esc back</span> : null}
        <span>esc back</span>
        {build.step === 'bases' && baseProject ? <span>{baseProject.name}</span> : cursorProject ? <span>{cursorProject.name}</span> : null}
      </div>
    </div>
  );
}
