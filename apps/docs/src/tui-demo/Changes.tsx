import { useEffect, type Dispatch, type RefObject } from 'react';
import { diffFiles, patchFor } from './data';
import { selectedWorkspace } from './state';
import type { Action, FileEntry, TuiState } from './types';

type Props = {
  state: TuiState;
  dispatch: Dispatch<Action>;
  patchRef: RefObject<HTMLDivElement | null>;
};

function patchClass(line: string) {
  if (line.startsWith('diff --git')) return 'is-accent';
  if (line.startsWith('@@')) return 'is-mauve';
  if (line.startsWith('+++') || line.startsWith('---') || line.startsWith('index ')) return 'is-dim';
  if (line.startsWith('+')) return 'is-green';
  if (line.startsWith('-')) return 'is-red';
  return 'is-muted';
}

export function Changes({ state, dispatch, patchRef }: Props) {
  const workspace = selectedWorkspace(state);
  const files = workspace ? diffFiles(workspace, state.changes.mode, state.changes.project) : [];
  const selected = Math.min(state.changes.selected, Math.max(0, files.length - 1));
  const current = files[selected];
  const groups: { project: string; files: { file: FileEntry; index: number }[] }[] = [];
  files.forEach((file, index) => {
    const group = groups.find((entry) => entry.project === file.project);
    if (group) group.files.push({ file, index });
    else groups.push({ project: file.project, files: [{ file, index }] });
  });
  const additions = files.reduce((sum, file) => sum + file.additions, 0);
  const deletions = files.reduce((sum, file) => sum + file.deletions, 0);
  const scope = state.changes.project ?? 'all projects';

  useEffect(() => {
    if (patchRef.current) patchRef.current.scrollTop = 0;
  }, [current?.path, current?.project, state.changes.mode, patchRef]);

  if (!workspace) {
    return (
      <div className="tui-view">
        <div className="tui-empty">
          <b>changes</b>
          <span>select a workspace first</span>
        </div>
      </div>
    );
  }

  return (
    <div className="tui-view tui-changes">
      <div className="tui-ch-head">
        <div className="tui-modes">
          {(['working', 'staged', 'base'] as const).map((mode) => (
            <button
              key={mode}
              type="button"
              tabIndex={-1}
              className={`tui-mode ${state.changes.mode === mode ? 'is-active' : ''}`}
              onClick={() => dispatch({ type: 'setDiffMode', mode })}
            >
              {mode}
            </button>
          ))}
        </div>
        <div className="tui-ch-totals">
          <span>
            {files.length} files &nbsp; <b className="is-green">+{additions}</b> &nbsp; <b className="is-red">−{deletions}</b>
          </span>
          <button type="button" tabIndex={-1} className="tui-scope" onClick={() => dispatch({ type: 'changesScope' })}>
            {scope}
          </button>
        </div>
      </div>
      <div className="tui-rule" />
      <div className="tui-ch-body">
        <div className="tui-files">
          <div className="tui-files-head">
            files {files.length > 0 ? `· ${files.length}` : ''}
          </div>
          {files.length === 0 ? <div className="tui-row-note">no changes · working tree clean</div> : null}
          {groups.map((group) => (
            <div key={group.project} className="tui-file-group">
              <div className="tui-file-group-head">
                <span>{group.project}</span>
                <em>{group.files.length}</em>
              </div>
              {group.files.map(({ file, index }) => (
                <button
                  key={`${file.project}/${file.path}`}
                  type="button"
                  tabIndex={-1}
                  className={`tui-file ${index === selected ? 'is-selected' : ''}`}
                  onClick={() => dispatch({ type: 'selectFile', index })}
                >
                  <span>{file.path}</span>
                  <em>{file.binary ? 'binary' : `+${file.additions} −${file.deletions}`}</em>
                </button>
              ))}
            </div>
          ))}
        </div>
        <div
          className={`tui-patch ${state.changes.patchFocus ? 'is-focused' : ''}`}
          ref={patchRef}
          onClick={() => dispatch({ type: 'patchFocus', value: true })}
        >
          <div className="tui-patch-head">
            <b>{current ? `${current.project}/${current.path}` : 'patch'}</b>
            {current ? <span>+{current.additions} −{current.deletions}</span> : null}
          </div>
          <div className="tui-rule" />
          {current ? (
            <pre>
              {patchFor(current).map((line, index) => (
                <span key={`${index}-${line}`} className={patchClass(line)}>
                  {line}
                  {'\n'}
                </span>
              ))}
            </pre>
          ) : (
            <div className="tui-patch-empty">
              {state.changes.mode === 'staged' ? 'nothing staged' : 'no changes · working tree clean'}
            </div>
          )}
          {state.changes.patchFocus ? <div className="tui-patch-hint">j/k scroll · esc files</div> : null}
        </div>
      </div>
    </div>
  );
}
