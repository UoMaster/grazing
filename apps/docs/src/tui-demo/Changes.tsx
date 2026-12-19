import {
  useEffect,
  useRef,
  useState,
  type CSSProperties,
  type Dispatch,
  type PointerEvent as ReactPointerEvent,
  type RefObject
} from 'react';
import { buildChangeTree } from './changesTree';
import { diffFiles, patchFor, relativeUpdated } from './data';
import { tuiT, tuiTr } from './copy';
import { patchLineNumbers } from './patchNumbers';
import { Hint } from './ui';
import { selectedWorkspace } from './state';
import type { Action, DiffMode, TuiState } from './types';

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

const modeLabel: Record<DiffMode, string> = { working: 'Working', staged: 'Staged', base: 'Base' };

export function Changes({ state, dispatch, patchRef }: Props) {
  const workspace = selectedWorkspace(state);
  const language = state.language;
  const t = (en: string) => tuiT(language, en);
  const tr = (en: string, args: Record<string, string | number>) => tuiTr(language, en, args);
  const files = workspace ? diffFiles(workspace, state.changes.mode, state.changes.project) : [];
  const rows = buildChangeTree(files, state.changes.collapsed);
  const selected = Math.min(state.changes.selected, Math.max(0, rows.length - 1));
  const row = rows[selected];
  const current = row?.kind === 'file' ? files[row.index] : undefined;
  const dir = row?.kind === 'dir' ? row : undefined;
  const patchLines = current ? patchFor(current) : [];
  const patchNumbers = current ? patchLineNumbers(patchLines) : [];
  const filesRef = useRef<HTMLDivElement>(null);
  const bodyRef = useRef<HTMLDivElement>(null);
  const dragRef = useRef<{ startX: number; startWidth: number } | null>(null);
  const [listWidth, setListWidth] = useState<number | null>(null);
  const [dragging, setDragging] = useState(false);
  const additions = files.reduce((sum, file) => sum + file.additions, 0);
  const deletions = files.reduce((sum, file) => sum + file.deletions, 0);
  const scope = state.changes.project ?? t('All projects');
  const untracked = workspace
    ? workspace.projects
        .filter((item) => !state.changes.project || item.name === state.changes.project)
        .reduce((sum, item) => sum + item.untracked, 0)
    : 0;
  const notice =
    state.changes.mode !== 'base' && untracked > 0
      ? `! ${tr(untracked === 1 ? '1 untracked file not shown · b Base diff includes new files' : '{count} untracked files not shown · b Base diff includes new files', { count: untracked })}`
      : null;
  const stats =
    files.length === 1
      ? tr('1 file +{additions} −{deletions}', { additions, deletions })
      : tr('{files} files +{additions} −{deletions}', { files: files.length, additions, deletions });
  const age = relativeUpdated(state.refreshedAt, language);
  const diffAge = tr('Diff {age}', { age: age.charAt(0).toLowerCase() + age.slice(1) });

  useEffect(() => {
    if (patchRef.current) patchRef.current.scrollTop = 0;
  }, [current?.path, current?.project, dir?.key, state.changes.mode, patchRef]);

  useEffect(() => {
    const element = filesRef.current?.querySelector<HTMLElement>('.tui-file.is-selected');
    element?.scrollIntoView({ block: 'nearest' });
  }, [selected, rows.length, state.changes.collapsed, state.changes.mode, state.changes.project]);

  if (!workspace) {
    return (
      <div className="tui-view">
        <div className="tui-empty">
          <b>{t('Changes')}</b>
          <span>{t('Select a workspace first')}</span>
        </div>
      </div>
    );
  }

  const splitterDown = (event: ReactPointerEvent<HTMLDivElement>) => {
    event.preventDefault();
    const currentWidth = filesRef.current?.getBoundingClientRect().width ?? 0;
    dragRef.current = { startX: event.clientX, startWidth: currentWidth };
    setDragging(true);
    event.currentTarget.setPointerCapture(event.pointerId);
  };

  const splitterMove = (event: ReactPointerEvent<HTMLDivElement>) => {
    const drag = dragRef.current;
    const body = bodyRef.current;
    if (!drag || !body) return;
    const total = body.getBoundingClientRect().width;
    const min = 140;
    const max = Math.max(min, total - 220);
    const width = Math.min(Math.max(drag.startWidth + event.clientX - drag.startX, min), max);
    setListWidth(width);
  };

  const splitterUp = (event: ReactPointerEvent<HTMLDivElement>) => {
    dragRef.current = null;
    setDragging(false);
    if (event.currentTarget.hasPointerCapture(event.pointerId)) {
      event.currentTarget.releasePointerCapture(event.pointerId);
    }
  };

  const bodyStyle = listWidth !== null ? ({ '--tui-files-width': `${listWidth}px` } as CSSProperties) : undefined;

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
              {t(modeLabel[mode])}
            </button>
          ))}
        </div>
        <div className="tui-ch-totals">
          <span>
            {diffAge} · {stats} · {scope}
          </span>
          <button type="button" tabIndex={-1} className="tui-full" onClick={() => dispatch({ type: 'toggleFullscreen' })}>
            <b>f</b> {t(state.changes.fullscreen ? 'Exit full' : 'Full')}
          </button>
        </div>
      </div>
      {notice ? <div className="tui-ch-notice">{notice}</div> : null}
      <div className="tui-rule" />
      <div className="tui-ch-body" ref={bodyRef} style={bodyStyle}>
        {rows.length === 0 ? (
          <div className="tui-ch-empty">
            <span>{t('No changes · working tree clean')}</span>
            <Hint keys="w/S/b" label={t('Mode')} />
          </div>
        ) : (
          <>
            <div className="tui-files" ref={filesRef}>
              <div className="tui-files-head">{t('Files')}</div>
              <div className="tui-rule" />
              {rows.map((entry, index) =>
                entry.kind === 'dir' ? (
                  <button
                    key={`dir-${entry.key}`}
                    type="button"
                    tabIndex={-1}
                    className={`tui-file tui-dir ${index === selected ? 'is-selected' : ''}`}
                    style={{ paddingLeft: `${4 + entry.depth * 12}px` }}
                    onClick={() => dispatch({ type: 'selectRow', index })}
                  >
                    <span className="tui-row-mark">{index === selected ? '▸' : ' '}</span>
                    <span className="tui-tree-arrow">{entry.collapsed ? '▸' : '▾'}</span>
                    <span>{entry.label}</span>
                    <em>
                      +{entry.additions} −{entry.deletions}
                    </em>
                  </button>
                ) : (
                  <button
                    key={`file-${entry.index}`}
                    type="button"
                    tabIndex={-1}
                    className={`tui-file ${index === selected ? 'is-selected' : ''}`}
                    style={{ paddingLeft: `${4 + entry.depth * 12 + 9}px` }}
                    onClick={() => dispatch({ type: 'selectRow', index })}
                  >
                    <span className="tui-row-mark">{index === selected ? '▸' : ' '}</span>
                    <span className="tui-tree-arrow" />
                    <span>{entry.label}</span>
                    <em>{entry.binary ? t('Binary') : `+${entry.additions} −${entry.deletions}`}</em>
                  </button>
                )
              )}
            </div>
            <div
              className={`tui-splitter ${dragging ? 'is-dragging' : ''}`}
              role="separator"
              aria-orientation="vertical"
              onPointerDown={splitterDown}
              onPointerMove={splitterMove}
              onPointerUp={splitterUp}
              onPointerCancel={splitterUp}
            />
            <div
              className={`tui-patch ${state.changes.patchFocus ? 'is-focused' : ''}`}
              onClick={() => dispatch({ type: 'patchFocus', value: true })}
            >
              <div className="tui-patch-head">
                <b>
                  {state.changes.patchFocus ? '▸ ' : '  '}
                  {current ? `${current.project}/${current.path}` : dir ? dir.title : t('Patch')}
                </b>
                {current ? (
                  <span>
                    +{current.additions} −{current.deletions}
                  </span>
                ) : dir ? (
                  <span>
                    {dir.files === 1
                      ? tr('1 file +{additions} −{deletions}', { additions: dir.additions, deletions: dir.deletions })
                      : tr('{files} files +{additions} −{deletions}', {
                          files: dir.files,
                          additions: dir.additions,
                          deletions: dir.deletions
                        })}
                  </span>
                ) : null}
              </div>
              <div className="tui-rule" />
              {current ? (
                <div className={`tui-patch-code ${state.changes.wrap ? 'is-wrap' : ''}`} ref={patchRef}>
                  {patchLines.map((line, index) => {
                    const numbers = patchNumbers[index];
                    return (
                      <div className="tui-patch-line" key={`${index}-${line}`}>
                        <span className="tui-patch-gutter">
                          <span>{numbers.old ?? ''}</span>
                          <span>{numbers.next ?? ''}</span>
                          <span>│</span>
                        </span>
                        <span className={`tui-patch-text ${patchClass(line)}`}>{line}</span>
                      </div>
                    );
                  })}
                </div>
              ) : dir ? (
                <div className="tui-patch-empty">{t('Select a file to view patch')}</div>
              ) : (
                <div className="tui-patch-empty">{t('No changes · working tree clean')}</div>
              )}
            </div>
          </>
        )}
      </div>
    </div>
  );
}
