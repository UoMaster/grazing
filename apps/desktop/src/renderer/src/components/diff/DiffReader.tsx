import { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import * as DropdownMenu from '@radix-ui/react-dropdown-menu'
import type { UseQueryResult } from '@tanstack/react-query'
import { AlertTriangle, ChevronDown, ChevronUp, Copy, Ellipsis, FileDiff, FileText, Search } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import type { DiffMode, FileEntry, WorkspaceDetails } from '@shared/types'
import { useCore } from '../../state/coreContext'
import { callCore, errorParts } from '../../lib/api'
import { languageFromPath } from '../../lib/languages'
import { basename } from '../../lib/paths'
import { patchTooLargeMessage, formatTooLargeMeta, type PatchQueryResult } from '../../lib/queryFns'
import { useDebouncedValue } from '../../lib/hooks'
import { buildMatchesMap, findMatches } from '../../lib/diff/findMatches'
import { applyHighlightTokens } from '../../lib/diff/applyTokens'
import { diffCommandEvent, type DiffCommandDetail } from '../../lib/diffCommands'
import { DiffVirtual, type DiffVirtualHandle } from './DiffVirtual'
import { DiffEmptyError } from './DiffEmptyError'
import { DiffPatchNotice } from './DiffPatchNotice'
import type { DiffViewMode } from './DiffCodeRow'
import { useCopyFeedback, Button, IconButton, Spinner } from '../ui'
import { DiffTextDialog, type DiffTextState } from './DiffTextDialog'
import { useToast } from '../../state/toasts'

export interface DiffReaderProps {
  workspace: WorkspaceDetails
  mode: DiffMode
  onModeChange: (mode: DiffMode) => void
  currentFile: FileEntry | null
  files: FileEntry[]
  errors: [string, string][]
  visibleFiles: FileEntry[]
  modeFilesLoading: boolean
  modeFilesError: { code: string; message: string } | null
  onRetryFiles: () => void
  modeCounts: Record<DiffMode, number | null>
  patchQuery: UseQueryResult<PatchQueryResult>
  onSelectFile: (project: string, path: string) => void
  wrap: boolean
  onToggleWrap: () => void
  viewMode: DiffViewMode
  onToggleView: () => void
  findOpen: boolean
  onFindOpenChange: (open: boolean) => void
  filterActive: boolean
  onClearFilters: () => void
  treeFilterRef: React.RefObject<HTMLInputElement | null>
}

export function DiffReader(props: DiffReaderProps): React.JSX.Element {
  const { t } = useTranslation()
  const connected = useCore().status === 'connected'
  const toast = useToast()
  const copy = useCopyFeedback()
  const { currentFile, mode, patchQuery, viewMode, wrap, findOpen } = props
  const parsed = patchQuery.data?.parsed
  const virtualRef = useRef<DiffVirtualHandle>(null)
  const findInputRef = useRef<HTMLInputElement>(null)
  const [currentHunk, setCurrentHunk] = useState(0)
  const [findQuery, setFindQuery] = useState('')
  const debouncedQuery = useDebouncedValue(findQuery, 120)
  const [currentMatch, setCurrentMatch] = useState(0)
  const [, setTokenVersion] = useState(0)
  const [textOpen, setTextOpen] = useState(false)
  const [textState, setTextState] = useState<DiffTextState>({
    loading: false,
    text: null,
    error: null
  })
  const textRequestRef = useRef(0)
  const resetKey = currentFile ? `${currentFile.project}:${currentFile.path}:${mode}` : 'none'
  const language = currentFile ? languageFromPath(currentFile.path) : null
  const hunkCount = parsed?.hunkRows.length ?? 0

  useEffect(() => {
    setCurrentHunk(0)
    setCurrentMatch(0)
    setTokenVersion(0)
    setFindQuery('')
    setTextOpen(false)
    virtualRef.current?.scrollToTop()
  }, [resetKey])

  useEffect(() => {
    const data = patchQuery.data
    if (!data?.highlightPromise) return
    let cancelled = false
    void data.highlightPromise.then((result) => {
      if (cancelled || !result) return
      applyHighlightTokens(data.parsed, result.parsed)
      data.highlightMs = result.highlightMs
      data.highlightPromise = null
      setTokenVersion((value) => value + 1)
      void window.grazing.perfMark({ name: 'diff-highlighted', data: { highlightMs: result.highlightMs, at: Math.round(performance.now()) } })
    })
    return () => {
      cancelled = true
    }
  }, [patchQuery.data])

  useEffect(() => {
    void window.grazing.perfMark({ name: 'diff-mounted', data: { at: Math.round(performance.now()) } })
  }, [])

  useEffect(() => {
    if (!patchQuery.data) return
    void window.grazing.perfMark({
      name: 'diff-ready',
      data: {
        file: currentFile?.path ?? '',
        parseMs: patchQuery.data.parseMs,
        highlightMs: patchQuery.data.highlightMs,
        rows: patchQuery.data.parsed.rows.length,
        bytes: patchQuery.data.bytes,
        progressive: Boolean(patchQuery.data.progressive),
        at: Math.round(performance.now())
      }
    })
  }, [patchQuery.data, currentFile?.path])

  useEffect(() => {
    if (!findOpen) return
    const timer = setTimeout(() => {
      findInputRef.current?.focus()
      findInputRef.current?.select()
    }, 0)
    return () => clearTimeout(timer)
  }, [findOpen])

  const query = debouncedQuery.trim().toLowerCase()
  const matches = useMemo(() => findMatches(parsed, query), [parsed, query])

  useEffect(() => {
    setCurrentMatch(0)
    if (matches.length > 0) virtualRef.current?.scrollToRow(matches[0].rowIndex, 'center')
  }, [matches])

  const matchesMap = useMemo(() => buildMatchesMap(matches, currentMatch), [matches, currentMatch])

  const goMatch = useCallback(
    (delta: number) => {
      if (matches.length === 0) return
      const next = (currentMatch + delta + matches.length) % matches.length
      setCurrentMatch(next)
      virtualRef.current?.scrollToRow(matches[next].rowIndex, 'center')
    },
    [currentMatch, matches]
  )

  const goHunk = useCallback(
    (delta: number) => {
      if (hunkCount === 0) return
      const next = Math.min(hunkCount - 1, Math.max(0, currentHunk + delta))
      setCurrentHunk(next)
      virtualRef.current?.scrollToHunk(next)
    },
    [currentHunk, hunkCount]
  )

  const copyPath = useCallback(() => {
    if (!currentFile) return
    void copy(`${currentFile.project}/${currentFile.path}`, t('copiedPath'))
  }, [copy, currentFile, t])

  const copyPatch = useCallback(async () => {
    if (!currentFile || !connected) return
    try {
      const result = await callCore('diffPatch', { id: props.workspace.id, project: currentFile.project, path: currentFile.path, mode, oldPath: currentFile.old_path })
      await copy(result.text, t('diff.copiedPatch'))
    } catch (error) {
      const parts = errorParts(error)
      toast.toast({ kind: 'error', title: t('copyFailed'), description: `${parts.code} · ${parts.message}` })
    }
  }, [connected, copy, currentFile, mode, props.workspace.id, t, toast])

  const openTextDialog = useCallback(async () => {
    if (!currentFile) return
    const token = textRequestRef.current + 1
    textRequestRef.current = token
    setTextOpen(true)
    setTextState({ loading: true, text: null, error: null })
    try {
      const result = await callCore('diffPatch', { id: props.workspace.id, project: currentFile.project, path: currentFile.path, mode, oldPath: currentFile.old_path })
      if (textRequestRef.current !== token) return
      setTextState({ loading: false, text: result.text, error: null })
    } catch (error) {
      if (textRequestRef.current !== token) return
      setTextState({ loading: false, text: null, error: errorParts(error) })
    }
  }, [currentFile, mode, props.workspace.id])

  useEffect(() => {
    const handler = (event: Event): void => {
      const detail = (event as CustomEvent<DiffCommandDetail>).detail
      if (!detail) return
      switch (detail.type) {
        case 'prev-hunk':
          goHunk(-1)
          break
        case 'next-hunk':
          goHunk(1)
          break
        case 'goto-hunk':
          if (detail.index >= 0 && detail.index < hunkCount) {
            setCurrentHunk(detail.index)
            virtualRef.current?.scrollToHunk(detail.index)
          }
          break
        case 'toggle-wrap':
          props.onToggleWrap()
          break
        case 'toggle-view':
          props.onToggleView()
          break
        case 'open-find':
          props.onFindOpenChange(true)
          break
        case 'copy-path':
          copyPath()
          break
        case 'copy-patch':
          void copyPatch()
          break
        case 'open-text':
          void openTextDialog()
          break
        default:
          break
      }
    }
    window.addEventListener(diffCommandEvent, handler as EventListener)
    return () => window.removeEventListener(diffCommandEvent, handler as EventListener)
  }, [copyPatch, copyPath, goHunk, hunkCount, openTextDialog, props])

  useEffect(() => {
    const handler = (event: KeyboardEvent): void => {
      if (event.isComposing || event.keyCode === 229) return
      if (!event.altKey || event.metaKey || event.ctrlKey) return
      if (document.querySelector('[role="dialog"]')) return
      const target = event.target as HTMLElement | null
      if (target && (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.isContentEditable)) return
      if (event.code === 'ArrowUp') {
        event.preventDefault()
        goHunk(-1)
      } else if (event.code === 'ArrowDown') {
        event.preventDefault()
        goHunk(1)
      }
    }
    window.addEventListener('keydown', handler)
    return () => window.removeEventListener('keydown', handler)
  }, [goHunk])

  const tooLarge = patchQuery.isError ? patchTooLargeMessage(patchQuery.error) : null
  const patchError = patchQuery.isError && !tooLarge ? errorParts(patchQuery.error) : null
  const sideNote = mode === 'working' ? t('diff.sideNoteWorking') : mode === 'staged' ? t('diff.sideNoteStaged') : t('diff.sideNoteBase')
  const otherModes: DiffMode[] = (['working', 'staged', 'base'] as DiffMode[]).filter((item) => item !== mode)
  const langLabel = language ? (language.id === 'plain' ? t('diff.plainText') : language.label) : ''

  const modeEmptyKey = mode === 'working' ? ['emptyWorkingTitle', 'emptyWorkingDesc'] : mode === 'staged' ? ['emptyStagedTitle', 'emptyStagedDesc'] : ['emptyBaseTitle', 'emptyBaseDesc']

  return (
    <div className="diff-main">
      {currentFile ? (
        <div className="df-head">
          <div className="df-path">
            <span className="proj">{currentFile.project}</span>
            <span className="slash" aria-hidden="true">/</span>
            <span className="file" title={`${currentFile.project}/${currentFile.path}`}>{basename(currentFile.path)}</span>
            <span className="tag">{langLabel}</span>
            <span className="stat"><span className="add">+{currentFile.additions}</span> <span className="del">−{currentFile.deletions}</span></span>
          </div>
          <div className="df-actions">
            <span className="hunk-nav-label">
              {hunkCount > 0 ? t('diff.hunkNav', { index: Math.min(currentHunk + 1, hunkCount), count: hunkCount }) : t('diff.hunkNavNone')}
            </span>
            <IconButton label={t('diff.previousHunk')} tooltip={t('diff.previousHunk')} disabled={hunkCount === 0 || currentHunk <= 0} onClick={() => goHunk(-1)}>
              <ChevronUp size={15} aria-hidden="true" />
            </IconButton>
            <IconButton label={t('diff.nextHunk')} tooltip={t('diff.nextHunk')} disabled={hunkCount === 0 || currentHunk >= hunkCount - 1} onClick={() => goHunk(1)}>
              <ChevronDown size={15} aria-hidden="true" />
            </IconButton>
            <IconButton label={t('diff.copyFilePath')} tooltip={t('diff.copyFilePath')} onClick={copyPath}>
              <Copy size={14} aria-hidden="true" />
            </IconButton>
            <DropdownMenu.Root>
              <DropdownMenu.Trigger asChild>
                <IconButton label={t('more')} tooltip={t('more')}>
                  <Ellipsis size={16} aria-hidden="true" />
                </IconButton>
              </DropdownMenu.Trigger>
              <DropdownMenu.Portal>
                <DropdownMenu.Content className="menu-content" align="end" sideOffset={6}>
                  <DropdownMenu.Item className="menu-item" onSelect={copyPath}>{t('diff.copyFilePath')}</DropdownMenu.Item>
                  <DropdownMenu.Item className="menu-item" onSelect={() => void copyPatch()}>{t('diff.copyPatch')}</DropdownMenu.Item>
                  <DropdownMenu.Item className="menu-item" onSelect={() => void openTextDialog()}>{t('diff.showText')}</DropdownMenu.Item>
                </DropdownMenu.Content>
              </DropdownMenu.Portal>
            </DropdownMenu.Root>
          </div>
        </div>
      ) : null}

      {patchQuery.data ? (
        <DiffPatchNotice
          truncated={patchQuery.data.truncated}
          escaped={patchQuery.data.escaped}
          bytes={patchQuery.data.bytes}
          limit={patchQuery.data.limit}
        />
      ) : null}
      {currentFile && !currentFile.binary && (props.modeFilesLoading || parsed || patchQuery.isPending) ? (
        <div className={`df-cols ${viewMode === 'unified' ? 'unified-cols' : ''}`} aria-hidden="true">
          {viewMode === 'split' ? (
            <>
              <div className="col-head">
                <span>{t('diff.oldSide')}</span>
                {parsed?.oldBlob ? <span className="blob">{parsed.oldBlob}</span> : null}
              </div>
              <div className="col-head">
                <span>{t('diff.newSide')}</span>
                {parsed?.newBlob ? <span className="blob">{parsed.newBlob}</span> : null}
                <span className="side-note">{sideNote}</span>
              </div>
            </>
          ) : (
            <div className="col-head">
              <span>{t('diff.unifiedSide')}</span>
              {parsed?.oldBlob || parsed?.newBlob ? <span className="blob">{(parsed?.oldBlob ?? '0000000000')} → {(parsed?.newBlob ?? '0000000000')}</span> : null}
              <span className="side-note">{sideNote}</span>
            </div>
          )}
        </div>
      ) : null}

      {currentFile && !currentFile.binary && findOpen ? (
        <div className="df-find" role="search">
          <Search size={13} aria-hidden="true" />
          <div className="find-input-wrap">
            <input
              ref={findInputRef}
              type="text"
              value={findQuery}
              onChange={(event) => setFindQuery(event.target.value)}
              onKeyDown={(event) => {
                if (event.nativeEvent.isComposing) return
                if (event.key === 'Escape') {
                  event.preventDefault()
                  event.stopPropagation()
                  props.onFindOpenChange(false)
                } else if (event.key === 'Enter') {
                  event.preventDefault()
                  event.stopPropagation()
                  goMatch(event.shiftKey ? -1 : 1)
                }
              }}
              placeholder={t('diff.findPlaceholder')}
              aria-label={t('diff.findLabel')}
              spellCheck={false}
            />
          </div>
          <span className="find-count" aria-live="polite">
            {query.length === 0 ? '' : matches.length === 0 ? t('diff.findNone') : t('diff.findCount', { current: currentMatch + 1, total: matches.length })}
          </span>
          <IconButton label={t('diff.findPrevious')} tooltip={t('diff.findPrevious')} disabled={matches.length === 0} onClick={() => goMatch(-1)}>
            <ChevronUp size={14} aria-hidden="true" />
          </IconButton>
          <IconButton label={t('diff.findNext')} tooltip={t('diff.findNext')} disabled={matches.length === 0} onClick={() => goMatch(1)}>
            <ChevronDown size={14} aria-hidden="true" />
          </IconButton>
          <IconButton label={t('diff.findClose')} tooltip={t('diff.findClose')} onClick={() => props.onFindOpenChange(false)}>
            <span aria-hidden="true">×</span>
          </IconButton>
        </div>
      ) : null}

      {props.modeFilesError ? (
        <div className="diff-state error" role="alert">
          <div className="ds-ico"><AlertTriangle size={19} aria-hidden="true" /></div>
          <div className="ds-code">{props.modeFilesError.code}</div>
          <div className="ds-title">{t('diff.filesError')}</div>
          <div className="ds-desc">{props.modeFilesError.message}</div>
          <div className="ds-actions">
            <Button variant="secondary" onClick={props.onRetryFiles}>{t('diff.filesRetry')}</Button>
          </div>
        </div>
      ) : props.modeFilesLoading ? (
        <div className="patch-skeleton" aria-label={t('diff.loadingFiles')}>
          <div style={{ display: 'flex', alignItems: 'center', gap: 8, color: 'var(--text-3)', fontSize: 11.5 }}>
            <Spinner /> {t('diff.loadingFiles')}
          </div>
          {Array.from({ length: 8 }).map((_, index) => (
            <div key={index} className="skeleton ps-row" style={{ width: `${50 + ((index * 17) % 42)}%` }} />
          ))}
        </div>
      ) : !currentFile ? (
        props.files.length === 0 ? (
          props.errors.length > 0 ? (
            <DiffEmptyError errors={props.errors} onRetry={props.onRetryFiles} />
          ) : (
          <div className="diff-state empty">
            <div className="ds-ico"><FileDiff size={19} aria-hidden="true" /></div>
            <div className="ds-title">{t(`diff.${modeEmptyKey[0]}`)}</div>
            <div className="ds-desc">{t(`diff.${modeEmptyKey[1]}`)}</div>
            <div className="ds-actions">
              {otherModes.map((other) => {
                const count = props.modeCounts[other]
                if (count === null || count === 0) return null
                const label = other === 'working' ? t('diff.modeWorking') : other === 'staged' ? t('diff.modeStaged') : t('diff.modeBase')
                return (
                  <Button key={other} variant="secondary" onClick={() => props.onModeChange(other)}>
                    {t('diff.switchTo', { mode: label })} ({count})
                  </Button>
                )
              })}
            </div>
          </div>
          )
        ) : props.filterActive ? (
          <div className="diff-state empty">
            <div className="ds-ico"><Search size={18} aria-hidden="true" /></div>
            <div className="ds-title">{t('diff.noMatches')}</div>
            <div className="ds-desc">{t('diff.noMatchesHint')}</div>
            <div className="ds-actions">
              <Button variant="secondary" onClick={props.onClearFilters}>{t('diff.clearFilter')}</Button>
            </div>
          </div>
        ) : (
          <div className="diff-state empty">
            <div className="ds-ico"><FileDiff size={19} aria-hidden="true" /></div>
            <div className="ds-title">{t('diff.noFiles')}</div>
            <div className="ds-desc">{t('diff.noFilesHint')}</div>
          </div>
        )
      ) : currentFile.binary ? (
        <div className="diff-state empty">
          <div className="ds-ico"><FileText size={19} aria-hidden="true" /></div>
          <div className="ds-title">{t('diff.patchBinaryTitle')}</div>
          <div className="ds-desc">{t('diff.patchBinaryDesc')}</div>
          <div className="ds-actions">
            <Button variant="secondary" icon={<Copy size={13} aria-hidden="true" />} onClick={copyPath}>{t('diff.copyFilePath')}</Button>
          </div>
        </div>
      ) : patchQuery.isPending ? (
        <div className="patch-skeleton" aria-label={t('diff.loadingPatch')}>
          <div style={{ display: 'flex', alignItems: 'center', gap: 8, color: 'var(--text-3)', fontSize: 11.5 }}>
            <Spinner /> {t('diff.loadingPatch')}
          </div>
          {Array.from({ length: 10 }).map((_, index) => (
            <div key={index} className="skeleton ps-row" style={{ width: `${42 + ((index * 19) % 50)}%` }} />
          ))}
        </div>
      ) : tooLarge ? (
        <div className="diff-state empty">
          <div className="ds-ico"><AlertTriangle size={19} aria-hidden="true" /></div>
          <div className="ds-title">{t('diff.patchTooLargeTitle')}</div>
          <div className="ds-desc">{t('diff.patchTooLargeDesc', { meta: formatTooLargeMeta(tooLarge) })}</div>
          <div className="ds-actions">
            <Button variant="secondary" icon={<Copy size={13} aria-hidden="true" />} onClick={copyPath}>{t('diff.copyFilePath')}</Button>
          </div>
        </div>
      ) : patchError ? (
        <div className="diff-state error" role="alert">
          <div className="ds-ico"><AlertTriangle size={19} aria-hidden="true" /></div>
          <div className="ds-code">{patchError.code}</div>
          <div className="ds-title">{t('diff.patchError')}</div>
          <div className="ds-desc">{patchError.message}</div>
          <div className="ds-actions">
            <Button variant="secondary" onClick={() => void patchQuery.refetch()} disabled={patchQuery.isFetching}>{t('diff.patchRetry')}</Button>
            <Button variant="ghost" icon={<Copy size={13} aria-hidden="true" />} onClick={copyPath}>{t('diff.copyFilePath')}</Button>
          </div>
        </div>
      ) : parsed && hunkCount === 0 ? (
        <div className="diff-state empty">
          <div className="ds-ico"><FileDiff size={19} aria-hidden="true" /></div>
          <div className="ds-title">{parsed.rows.length === 0 ? t('diff.patchEmpty') : t('diff.patchNoHunks')}</div>
          <div className="ds-desc">{t('diff.wholeFile')}</div>
        </div>
      ) : parsed ? (
        <DiffVirtual
          ref={virtualRef}
          parsed={parsed}
          viewMode={viewMode}
          wrap={wrap}
          matchesMap={matchesMap}
          onActiveHunk={setCurrentHunk}
          resetKey={resetKey}
        />
      ) : null}

      <DiffTextDialog
        open={textOpen}
        state={textState}
        onOpenChange={(open) => {
          setTextOpen(open)
          if (!open) textRequestRef.current += 1
        }}
      />
    </div>
  )
}
