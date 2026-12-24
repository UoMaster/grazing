import { useEffect, useMemo, useRef, useState, type KeyboardEvent, type RefObject } from 'react'
import { AlertTriangle, ChevronDown, ChevronsUpDown, Search, X } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import type { FileEntry, WorkspaceDetails } from '@shared/types'
import { allExpandableIds, buildFileTree, fileKey, flattenTree, type TreeProject } from '../../lib/diff/fileTree'
import { IconButton, Spinner } from '../ui'

interface DiffTreeProps {
  workspace: WorkspaceDetails
  modeFiles: FileEntry[] | undefined
  errors: [string, string][]
  filesLoading: boolean
  filesError: { code: string; message: string } | null
  onRetryFiles: () => void
  filterQuery: string
  onFilterChange: (value: string) => void
  filterRef: RefObject<HTMLInputElement | null>
  rangeProject: string | null
  selectedKey: string | null
  onSelectFile: (project: string, path: string) => void
  collapsed: Set<string>
  onCollapsedChange: (next: Set<string>) => void
  onClearFilters: () => void
}

export function DiffTree(props: DiffTreeProps): React.JSX.Element {
  const { t } = useTranslation()
  const { workspace, modeFiles, errors, filterQuery, collapsed, rangeProject } = props
  const [focusKey, setFocusKey] = useState<string | null>(null)
  const refs = useRef(new Map<string, HTMLDivElement>())
  const projectNames = useMemo(() => workspace.projects.map((project) => project.name), [workspace.projects])
  const built = useMemo(() => buildFileTree(projectNames, modeFiles ?? [], filterQuery, rangeProject), [projectNames, modeFiles, filterQuery, rangeProject])
  const flat = useMemo(() => flattenTree(built.projects, collapsed), [built.projects, collapsed])
  const expandableIds = useMemo(() => allExpandableIds(built.projects), [built.projects])
  const allCollapsed = expandableIds.length > 0 && expandableIds.every((id) => collapsed.has(id))

  useEffect(() => {
    if (flat.length === 0) {
      setFocusKey(null)
      return
    }
    if (!focusKey || !flat.some((entry) => entry.node.id === focusKey)) {
      const preferred = props.selectedKey ? flat.find((entry) => entry.node.kind === 'file' && fileKey(entry.node.project, entry.node.path) === props.selectedKey) : undefined
      setFocusKey(preferred?.node.id ?? flat[0].node.id)
    }
  }, [flat, focusKey, props.selectedKey])

  const focusNode = (id: string): void => {
    setFocusKey(id)
    refs.current.get(id)?.focus()
  }

  const toggleNode = (node: { id: string; kind: string; children?: unknown[]; fileCount?: number }): void => {
    if (node.kind === 'file') return
    if (node.kind === 'project' && (node.fileCount ?? 0) === 0) return
    const next = new Set(collapsed)
    if (next.has(node.id)) next.delete(node.id)
    else next.add(node.id)
    props.onCollapsedChange(next)
  }

  const activate = (entry: (typeof flat)[number]): void => {
    const node = entry.node
    if (node.kind === 'file') props.onSelectFile(node.project, node.path)
    else toggleNode(node)
  }

  const handleKey = (event: KeyboardEvent<HTMLDivElement>, entry: (typeof flat)[number], index: number): void => {
    if (event.nativeEvent.isComposing) return
    const key = event.key
    const node = entry.node
    if (key === 'ArrowDown' || key === 'j') {
      event.preventDefault()
      if (flat[index + 1]) focusNode(flat[index + 1].node.id)
      return
    }
    if (key === 'ArrowUp' || key === 'k') {
      event.preventDefault()
      if (flat[index - 1]) focusNode(flat[index - 1].node.id)
      return
    }
    if (key === 'Home' || key === 'g') {
      event.preventDefault()
      if (flat[0]) focusNode(flat[0].node.id)
      return
    }
    if (key === 'End' || key === 'G') {
      event.preventDefault()
      if (flat.length > 0) focusNode(flat[flat.length - 1].node.id)
      return
    }
    if (key === 'ArrowLeft') {
      event.preventDefault()
      if (entry.expandable && entry.expanded) toggleNode(node)
      else if (entry.parentId) focusNode(entry.parentId)
      return
    }
    if (key === 'ArrowRight') {
      event.preventDefault()
      if (entry.expandable && !entry.expanded) toggleNode(node)
      else if (entry.expandable && entry.expanded) {
        const child = flat[index + 1]
        if (child && child.parentId === node.id) focusNode(child.node.id)
      }
      return
    }
    if (key === 'Enter' || key === ' ') {
      event.preventDefault()
      activate(entry)
    }
  }

  const tabbable = focusKey && flat.some((entry) => entry.node.id === focusKey) ? focusKey : flat[0]?.node.id ?? null
  const allModeFiles = modeFiles ?? []
  const treeIsEmpty = !props.filesLoading && !props.filesError && allModeFiles.length === 0
  const noMatches = !props.filesLoading && !props.filesError && allModeFiles.length > 0 && built.visibleFiles.length === 0 && built.projects.every((project) => project.fileCount === 0)

  return (
    <aside className="file-tree" aria-label={t('diff.treeLabel')}>
      <div className="ft-head">
        <span className="ft-title">
          {t('diff.filesLabel')} <span className="count">{modeFiles ? modeFiles.length : '…'}</span>
        </span>
        <div className="ft-head-actions">
          <IconButton
            label={allCollapsed ? t('diff.expandAll') : t('diff.collapseAll')}
            tooltip={allCollapsed ? t('diff.expandAll') : t('diff.collapseAll')}
            disabled={expandableIds.length === 0}
            onClick={() => props.onCollapsedChange(allCollapsed ? new Set() : new Set(expandableIds))}
          >
            <ChevronsUpDown size={14} aria-hidden="true" />
          </IconButton>
        </div>
      </div>
      <div className="ft-search">
        <Search size={13} aria-hidden="true" />
        <input
          ref={props.filterRef}
          type="search"
          value={filterQuery}
          onChange={(event) => props.onFilterChange(event.target.value)}
          onKeyDown={(event) => {
            if (event.nativeEvent.isComposing) return
            if (event.key === 'Escape') {
              event.preventDefault()
              if (filterQuery) props.onFilterChange('')
              else props.filterRef.current?.blur()
              return
            }
            if (event.key === 'ArrowDown' && flat[0]) {
              event.preventDefault()
              focusNode(flat[0].node.id)
            }
          }}
          placeholder={t('diff.filterPlaceholder')}
          aria-label={t('diff.filterLabel')}
          spellCheck={false}
        />
        {props.filesLoading ? <Spinner /> : null}
        {filterQuery ? (
          <button type="button" className="clear-btn" aria-label={t('diff.clearFilter')} onClick={() => props.onFilterChange('')}>
            <X size={12} aria-hidden="true" />
          </button>
        ) : null}
      </div>
      <div className="ft-scroll">
        {!props.filesLoading && !props.filesError && errors.length > 0 ? (
          <div className="tree-errors" role="alert">
            {errors.slice(0, 4).map(([project, message], index) => (
              <div className="tree-error-row" key={`${project}-${index}`}>
                <AlertTriangle size={12} aria-hidden="true" />
                <span><b>{project}</b>: {message}</span>
              </div>
            ))}
            {errors.length > 4 ? <div className="tree-error-row">{t('diff.moreErrors', { n: errors.length - 4 })}</div> : null}
            <button type="button" className="link-btn" onClick={props.onRetryFiles}>{t('diff.filesRetry')}</button>
          </div>
        ) : null}
        {props.filesLoading ? (
          <div className="tree-scroll-inner" aria-label={t('diff.loadingFiles')}>
            {[0, 1, 2, 3, 4].map((index) => (
              <div key={index} style={{ height: 30, display: 'flex', alignItems: 'center', padding: '0 8px' }}>
                <span className="skeleton skeleton-line" style={{ width: `${70 - index * 8}%` }} />
              </div>
            ))}
          </div>
        ) : props.filesError ? (
          <div className="tree-empty" role="alert">
            <span className="t" style={{ color: 'var(--red)' }}>
              <AlertTriangle size={13} style={{ display: 'inline', marginRight: 4 }} aria-hidden="true" />
              {t('diff.filesError')}
            </span>
            <span>{props.filesError.code} · {props.filesError.message}</span>
            <button type="button" className="link-btn" onClick={props.onRetryFiles} style={{ marginTop: 4 }}>{t('diff.filesRetry')}</button>
          </div>
        ) : treeIsEmpty ? (
          errors.length > 0 ? null : <div className="tree-empty">
            <span className="t">{t('diff.noFiles')}</span>
            <span>{t('diff.noFilesHint')}</span>
          </div>
        ) : noMatches ? (
          <div className="tree-empty">
            <span className="t">{t('diff.noMatches')}</span>
            <span>{t('diff.noMatchesHint')}</span>
            <button type="button" className="link-btn" onClick={props.onClearFilters} style={{ marginTop: 4 }}>{t('diff.clearFilter')}</button>
          </div>
        ) : (
          <div className="tree-scroll-inner" role="tree" aria-label={t('diff.treeLabel')}>
            {flat.map((entry, index) => {
              const node = entry.node
              const isFile = node.kind === 'file'
              const isProject = node.kind === 'project'
              const isDir = node.kind === 'dir'
              const cleanProject = isProject && (node as TreeProject).fileCount === 0
              const selected = isFile && props.selectedKey === fileKey(node.project, node.path)
              const paddingLeft = isProject ? 8 : 16 + entry.depth * 12
              const baseProps = {
                ref: (element: HTMLDivElement | null) => {
                  if (element) refs.current.set(node.id, element)
                  else refs.current.delete(node.id)
                },
                role: 'treeitem' as const,
                'aria-level': entry.depth + 1,
                ...(entry.expandable ? { 'aria-expanded': entry.expanded } : {}),
                ...(isFile ? { 'aria-selected': selected } : {}),
                tabIndex: node.id === tabbable ? 0 : -1,
                onFocus: () => setFocusKey(node.id),
                onKeyDown: (event: KeyboardEvent<HTMLDivElement>) => handleKey(event, entry, index)
              }
              const stat = isFile ? (
                <span className="tf-stat">
                  <span className="a">+{node.entry.additions}</span> <span className="d">−{node.entry.deletions}</span>
                </span>
              ) : isDir ? null : (node as TreeProject).fileCount > 0 ? (
                <span className="tf-stat">
                  <span className="a">+{node.additions}</span> <span className="d">−{node.deletions}</span>
                </span>
              ) : null

              if (cleanProject) {
                return (
                  <div
                    key={node.id}
                    {...baseProps}
                    className="tree-clean"
                    style={{ paddingLeft }}
                    onClick={() => setFocusKey(node.id)}
                  >
                    <span className="chev" aria-hidden="true"><ChevronDown size={11} style={{ transform: 'rotate(-90deg)' }} /></span>
                    <span className="name">{node.name}</span>
                    <span className="none">{t('diff.cleanProject')}</span>
                  </div>
                )
              }
              return (
                <div
                  key={node.id}
                  {...baseProps}
                  className={
                    isFile
                      ? `tree-file ${selected ? 'selected' : ''}`
                      : isDir
                        ? `tree-dir ${entry.expanded ? '' : 'collapsed'}`
                        : `tree-group ${entry.expanded ? '' : 'collapsed'}`
                  }
                  style={{ paddingLeft }}
                  onClick={() => {
                    setFocusKey(node.id)
                    activate(entry)
                  }}
                >
                  {isFile ? null : (
                    <span className="chev" aria-hidden="true">
                      <ChevronDown size={isProject ? 12 : 11} />
                    </span>
                  )}
                  {isFile ? (
                    <span className="m-badge" aria-hidden="true" title={t(`diff.status_${node.entry.status}`)}>
                      {node.entry.status === 'added' || node.entry.status === 'untracked'
                        ? 'A'
                        : node.entry.status === 'deleted'
                          ? 'D'
                          : node.entry.status === 'renamed'
                            ? 'R'
                            : node.entry.status === 'unmerged'
                              ? '!'
                              : node.entry.status === 'type_changed'
                                ? 'T'
                                : 'M'}
                    </span>
                  ) : null}
                  <span className="name" title={isFile ? (node.entry.old_path ? `${node.entry.old_path} → ${node.path}` : node.path) : node.name}>
                    {isFile ? (node.entry.old_path ? `${node.entry.old_path} → ${node.name}` : node.name) : node.name}
                  </span>
                  {stat}
                </div>
              )
            })}
          </div>
        )}
      </div>
    </aside>
  )
}
