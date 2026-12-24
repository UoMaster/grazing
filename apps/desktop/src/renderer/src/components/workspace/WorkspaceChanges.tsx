import { AlertTriangle, ArrowRight } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import type { UseQueryResult } from '@tanstack/react-query'
import type { DiffPayload, FileEntry } from '@shared/types'
import type { DiffRow } from '../../lib/diff/types'
import { usePatchQuery } from '../../state/queries'
import { patchTooLargeMessage, formatTooLargeMeta } from '../../lib/queryFns'
import { basename } from '../../lib/paths'
import { HighlightedText } from '../HighlightedText'
import { Spinner } from '../ui'

interface WorkspaceChangesProps {
  workspaceId: string
  diffQuery: UseQueryResult<DiffPayload>
  onOpenDiff: (options?: { project?: string; path?: string }) => void
}

const PREVIEW_LINE_LIMIT = 10

function previewRows(rows: DiffRow[], hunkRowIndex: number): DiffRow[] {
  const output: DiffRow[] = []
  let count = 0
  let pendingDel: DiffRow[] = []
  let pendingAdd: DiffRow[] = []
  const flush = (): void => {
    for (const row of pendingDel) {
      if (count >= PREVIEW_LINE_LIMIT) break
      output.push(row)
      count += 1
    }
    for (const row of pendingAdd) {
      if (count >= PREVIEW_LINE_LIMIT) break
      output.push(row)
      count += 1
    }
    pendingDel = []
    pendingAdd = []
  }
  for (let index = hunkRowIndex; index < rows.length; index += 1) {
    const row = rows[index]
    if (row.type === 'hunk' && index !== hunkRowIndex) break
    if (row.type === 'omit') continue
    if (row.type === 'hunk') {
      output.push(row)
      continue
    }
    if (row.changed) {
      if (row.left.kind === 'del') pendingDel.push(row)
      if (row.right.kind === 'add') pendingAdd.push(row)
      if (row.left.kind !== 'del' && row.right.kind !== 'add') {
        flush()
        if (count < PREVIEW_LINE_LIMIT) {
          output.push(row)
          count += 1
        }
      }
      continue
    }
    flush()
    if (count >= PREVIEW_LINE_LIMIT) break
    output.push(row)
    count += 1
  }
  flush()
  return output
}

export function WorkspaceChanges({ workspaceId, diffQuery, onOpenDiff }: WorkspaceChangesProps): React.JSX.Element {
  const { t } = useTranslation()
  const diff = diffQuery.data
  const files = diff?.files ?? []
  const errors = diff?.errors ?? []
  const additions = files.reduce((sum, file) => sum + file.additions, 0)
  const deletions = files.reduce((sum, file) => sum + file.deletions, 0)
  const firstFile: FileEntry | undefined = files[0]
  const needsPatch = Boolean(firstFile && !firstFile.binary)
  const patchQuery = usePatchQuery(
    firstFile && needsPatch
      ? { id: workspaceId, project: firstFile.project, path: firstFile.path, mode: 'working', oldPath: firstFile.old_path }
      : null,
    needsPatch
  )
  const tooLarge = patchQuery.isError ? patchTooLargeMessage(patchQuery.error) : null
  const parsed = patchQuery.data?.parsed

  return (
    <section aria-labelledby="pending-changes-heading">
      <div className="sec-head-row">
        <span className="sec-title" id="pending-changes-heading">{t('workspace.pendingTitle')}</span>
        <span className="sec-note">
          {diff
            ? t('workspace.pendingNote', {
                files: files.length,
                add: additions,
                del: deletions,
                untracked: diff.untracked
              })
            : ''}
          {diff && diff.staged > 0 ? <span> · {t('workspace.pendingStaged', { n: diff.staged })}</span> : null}
          {diffQuery.isFetching ? <Spinner /> : null}
        </span>
      </div>

      {!diffQuery.isPending && !diffQuery.isError && errors.length > 0 ? (
        <div className="panel" style={{ padding: 12, marginBottom: 8 }}>
          <div className="inline-error" role="alert">
            <AlertTriangle size={13} aria-hidden="true" />
            <span className="grow">
              {errors.slice(0, 3).map(([project, message]) => (
                <span key={`${project}-${message}`}><b>{project}</b>: {message} </span>
              ))}
            </span>
            <button type="button" className="link-btn" onClick={() => void diffQuery.refetch()}>{t('retry')}</button>
          </div>
        </div>
      ) : null}

      {diffQuery.isPending ? (
        <div className="panel">
          {[0, 1].map((index) => (
            <div key={index} className="chg-row" style={{ display: 'flex', alignItems: 'center', padding: '0 12px', gap: 10 }}>
              <span className="skeleton skeleton-line" style={{ width: 12 }} />
              <span className="skeleton skeleton-line" style={{ width: 82 }} />
              <span className="skeleton skeleton-line" style={{ width: '38%' }} />
              <span className="skeleton skeleton-line" style={{ width: 48, marginLeft: 'auto' }} />
            </div>
          ))}
        </div>
      ) : diffQuery.isError ? (
        <div className="panel" style={{ padding: 12 }}>
          <div className="inline-error" role="alert">
            <AlertTriangle size={13} aria-hidden="true" />
            <span className="grow">{t('workspace.pendingError')}</span>
            <button type="button" className="link-btn" onClick={() => void diffQuery.refetch()}>{t('retry')}</button>
          </div>
        </div>
      ) : files.length === 0 ? (
        errors.length > 0 ? (
          <div className="panel">
            <div className="pv-empty">{t('workspace.pendingError')}</div>
          </div>
        ) : (
          <div className="panel">
            <div className="pv-empty">{diff && diff.staged > 0 ? t('workspace.pendingOnlyStaged', { n: diff.staged }) : t('workspace.pendingEmpty')}</div>
          </div>
        )
      ) : (
        <>
          <div className="panel">
            <div className="chg-list">
              {files.map((file) => (
                <button
                  key={`${file.project}:${file.path}`}
                  type="button"
                  className="chg-row"
                  onClick={() => onOpenDiff({ project: file.project, path: file.path })}
                >
                  <span className="m-badge" aria-hidden="true">M</span>
                  <span className="chg-proj" title={file.project}>{file.project}</span>
                  <span className="chg-path" title={file.path}>{file.old_path ? `${file.old_path} → ${file.path}` : file.path}</span>
                  <span className="chg-kind">{t('workspace.pendingKindUnstaged')}</span>
                  <span className="chg-stat">
                    {file.binary ? (
                      <span className="c-muted">{t('workspace.pendingBinary')}</span>
                    ) : (
                      <>
                        <span className="add">+{file.additions}</span> <span className="del">−{file.deletions}</span>
                      </>
                    )}
                  </span>
                </button>
              ))}
            </div>
          </div>

          {firstFile ? (
            <div className="preview" style={{ marginTop: 12 }}>
              <div className="pv-head">
                <span className="truncate">
                  <span className="mono">{firstFile.project}/{firstFile.old_path ? `${firstFile.old_path} → ${firstFile.path}` : firstFile.path}</span> · {t('workspace.previewTitle', { file: '' }).trim()}
                </span>
                <span>
                  {firstFile.binary
                    ? t('workspace.pendingKindUnstaged')
                    : parsed && parsed.hunkRows.length > 0
                      ? t('workspace.previewPosition', { index: 1, count: parsed.hunkRows.length })
                      : t('workspace.pendingKindUnstaged')}
                </span>
              </div>
              {firstFile.binary ? (
                <div className="pv-empty">{t('workspace.previewBinary')}</div>
              ) : patchQuery.isPending ? (
                <div className="pv-loading"><Spinner /> {t('workspace.previewLoading')}</div>
              ) : tooLarge ? (
                <div className="pv-empty">
                  {t('diff.patchTooLargeTitle')} · {t('diff.patchTooLargeDesc', { meta: formatTooLargeMeta(tooLarge) })}
                </div>
              ) : patchQuery.isError ? (
                <div className="pv-error">
                  <div className="inline-error" role="alert">
                    <AlertTriangle size={13} aria-hidden="true" />
                    <span className="grow">{t('workspace.previewError')} · {patchQuery.error instanceof Error ? patchQuery.error.message : ''}</span>
                    <button type="button" className="link-btn" onClick={() => void patchQuery.refetch()}>{t('retry')}</button>
                  </div>
                </div>
              ) : !parsed || parsed.hunkRows.length === 0 ? (
                <div className="pv-empty">{t('workspace.previewEmpty')}</div>
              ) : (
                <div className="pv-code">
                  {previewRows(parsed.rows, parsed.hunkRows[0]).map((row, index) => {
                    if (row.type === 'hunk') {
                      return (
                        <div key={index} className="pv-hunk">
                          <span>{row.hunk.header}</span>
                        </div>
                      )
                    }
                    if (row.type === 'omit') return null
                    const side = row.left.kind === 'del' ? row.left : row.right.kind === 'add' ? row.right : row.left
                    const kind = side.kind === 'del' ? 'removed' : side.kind === 'add' ? 'added' : 'context'
                    return (
                      <div key={index} className={`pv-line ${kind}`}>
                        <span className="pv-sign" aria-hidden="true">{kind === 'added' ? '+' : kind === 'removed' ? '−' : ' '}</span>
                        <span className="pv-text">
                          <HighlightedText text={side.text || ' '} tokens={side.tokens} />
                        </span>
                      </div>
                    )
                  })}
                </div>
              )}
              <div className="chg-foot">
                <span className="chg-note">
                  {firstFile.binary
                    ? t('workspace.previewBinary')
                    : files.length > 1
                      ? t('workspace.previewNotePartial', {
                          file: basename(firstFile.path),
                          more: t('workspace.previewMoreFiles', { n: files.length - 1 })
                        })
                      : t('workspace.previewNotePartial', {
                          file: basename(firstFile.path),
                          more: t('workspace.previewNoMore')
                        })}
                </span>
                <button type="button" className="chg-link" onClick={() => onOpenDiff({ project: firstFile.project, path: firstFile.path })}>
                  {t('overview.inspectorOpenReader')} <ArrowRight size={13} aria-hidden="true" />
                </button>
              </div>
            </div>
          ) : null}
        </>
      )}
    </section>
  )
}
