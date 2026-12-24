import { Check } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import type { ParsedPatch, TokenSpan } from '../../lib/diff/types'
import type { WorkspaceDetails } from '@shared/types'
import { useConnected } from '../../state/coreContext'
import { useNavigation } from '../../state/navigation'
import { usePrefs } from '../../state/prefs'
import { useDiffFilesQuery, usePatchQuery, useSnapshotQuery, useStatusQueries } from '../../state/queries'
import { orderedWorkspaces, workspaceTitle } from '../../lib/grouping'
import { basename } from '../../lib/paths'
import { HighlightedText } from '../HighlightedText'
import { Keycap } from '../ui'

interface MiniLine {
  kind: 'add' | 'del' | 'ctx'
  text: string
  tokens: TokenSpan[] | null
}

function miniLines(parsed: ParsedPatch | undefined): MiniLine[] {
  if (!parsed || parsed.hunkRows.length === 0) return []
  const lines: MiniLine[] = []
  const start = parsed.hunkRows[0]
  for (let index = start + 1; index < parsed.rows.length && lines.length < 4; index += 1) {
    const row = parsed.rows[index]
    if (row.type === 'hunk') break
    if (row.type !== 'code') continue
    if (row.changed) {
      if (row.left.kind === 'del' && lines.length < 4) lines.push({ kind: 'del', text: row.left.text, tokens: row.left.tokens })
      if (row.right.kind === 'add' && lines.length < 4) lines.push({ kind: 'add', text: row.right.text, tokens: row.right.tokens })
    } else if (lines.length < 4) {
      lines.push({ kind: 'ctx', text: row.left.text, tokens: row.left.tokens })
    }
  }
  return lines
}

export function SettingsSide(): React.JSX.Element {
  const { t } = useTranslation()
  const nav = useNavigation()
  const connected = useConnected()
  const { themeResolved, language } = usePrefs()
  const snapshotQuery = useSnapshotQuery()
  const workspaces = orderedWorkspaces(snapshotQuery.data?.workspaces ?? [])
  const activeId = nav.activeWorkspaceId
  const previewWorkspace: WorkspaceDetails | null = workspaces.find((workspace) => workspace.id === activeId) ?? workspaces[0] ?? null
  const diffQuery = useDiffFilesQuery(previewWorkspace?.id ?? '', 'working', Boolean(previewWorkspace))
  const statusResult = useStatusQueries(previewWorkspace ? [previewWorkspace.id] : [])[0]
  const files = diffQuery.data?.files ?? []
  const firstFile = files.find((file) => !file.binary) ?? null
  const patchQuery = usePatchQuery(previewWorkspace && firstFile ? { id: previewWorkspace.id, project: firstFile.project, path: firstFile.path, mode: 'working', oldPath: firstFile.old_path } : null, Boolean(firstFile))
  const lines = miniLines(patchQuery.data?.parsed)
  const summary = statusResult?.data?.summary
  const changes = summary ? summary.dirty : previewWorkspace ? previewWorkspace.projects.reduce((sum, project) => sum + project.changes, 0) : 0
  const behind = summary?.behind ?? 0
  const commits = (statusResult?.data?.projects ?? []).filter((project) => project.last_commit).slice(0, 2)
  const themeMeta = `${themeResolved === 'light' ? t('settings.themeLight') : t('settings.themeDark')} · ${language === 'zh-CN' ? t('settings.languageZh') : t('settings.languageEn')}`

  return (
    <aside className="set-side" aria-label={t('settings.previewLabel')}>
      <div>
        <div className="side-label">
          <span>{t('settings.previewLabel')}</span>
          <span className="meta">{themeMeta}</span>
        </div>
        <div className={`live-preview ${themeResolved === 'dark' ? 'dark' : 'light'}`}>
          <div className="live-card">
            <div className="lv-bar"><i /><i /><i /><span className="ttl">{t('settings.previewTitle')}</span></div>
            <div className="lv-body">
              <div className="lv-side">
                <div className="lv-brand"><i />grazing</div>
                <div className="lv-search">{t('sidebar.filterPlaceholder')}</div>
                {workspaces.slice(0, 3).map((workspace) => (
                  <div key={workspace.id} className={`lv-ws ${workspace.id === previewWorkspace?.id ? 'on' : ''}`}>
                    <div className="t">{workspaceTitle(workspace)}</div>
                    <div className="s">{workspace.branch}</div>
                  </div>
                ))}
              </div>
              <div className="lv-main">
                {previewWorkspace ? (
                  <>
                    <div className="lv-title">{workspaceTitle(previewWorkspace)}</div>
                    <div className="lv-ref">{previewWorkspace.reference}</div>
                    <div className="lv-status">
                      <span className={`dot ${changes > 0 ? 'amber' : 'green'}`} aria-hidden="true" />
                      <span>{t('settings.previewStatus', { changes, behind })}</span>
                    </div>
                    <div className="lv-panel">
                      {files.slice(0, 2).map((file) => (
                        <div key={`${file.project}:${file.path}`} className="lv-file">
                          <span className="mb" aria-hidden="true">M</span>
                          <span className="nm">{basename(file.path)}</span>
                          <span className="st"><span className="add">+{file.additions}</span> <span className="del">−{file.deletions}</span></span>
                        </div>
                      ))}
                      {files.length === 0 ? <div className="lv-file"><span className="nm">{t('settings.previewNoChanges')}</span></div> : null}
                      {lines.length > 0 ? (
                        <div className="lv-code">
                          {lines.map((line, index) => (
                            <div key={index} className={`lv-cl ${line.kind === 'add' ? 'add' : line.kind === 'del' ? 'del' : ''}`}>
                              <span className="sg">{line.kind === 'add' ? '+' : line.kind === 'del' ? '−' : ' '}</span>
                              <span>{line.text ? <HighlightedText text={line.text} tokens={line.tokens} /> : ' '}</span>
                            </div>
                          ))}
                        </div>
                      ) : null}
                    </div>
                    <div className="lv-foot">
                      <span className="meta">{t('workspace.statFiles', { count: files.length })}</span>
                      <button type="button" className="btn-mini" onClick={() => nav.openWorkspaceChanges(previewWorkspace.id, { mode: 'working' })}>
                        {t('settings.previewOpenChanges')}
                      </button>
                    </div>
                    {commits.length > 0 ? (
                      <div className="lv-recent">
                        <div className="rh">{t('settings.previewRecent')}</div>
                        {commits.map((project) => (
                          <div key={project.name} className="lv-commit">
                            <span className="h">{project.last_commit?.hash.slice(0, 8)}</span>
                            <span className="sj">{project.last_commit?.subject}</span>
                          </div>
                        ))}
                      </div>
                    ) : null}
                  </>
                ) : (
                  <div className="lv-empty">{connected ? t('settings.previewNoWorkspace') : t('sidebar.offlineTitle')}</div>
                )}
              </div>
            </div>
          </div>
        </div>
        <div className="live-cap">{t('settings.previewCaption')}</div>
      </div>

      <div>
        <div className="side-label"><span>{t('settings.shortcutsCardTitle')}</span></div>
        <div className="shortcut-card">
          <div className="sc-row"><span>{t('settings.shortcutsCardPalette')}</span><span className="keys"><Keycap>⌘K</Keycap></span></div>
          <div className="sc-row"><span>{t('settings.shortcutsCardNew')}</span><span className="keys"><Keycap>⌘N</Keycap></span></div>
          <div className="sc-row"><span>{t('settings.shortcutsCardSidebar')}</span><span className="keys"><Keycap>⌘\</Keycap></span></div>
          <div className="sc-row"><span>{t('settings.shortcutsCardSettings')}</span><span className="keys"><Keycap>⌘,</Keycap></span></div>
        </div>
      </div>

      <div>
        <div className="side-label">
          <span>{t('settings.boundaryCardTitle')}</span>
          <span className="meta">{t('settings.boundaryLocalMeta')}</span>
        </div>
        <div className="boundary-card">
          <div className="bd-row"><Check size={13} aria-hidden="true" /><span>{t('settings.boundaryRead')}</span></div>
          <div className="bd-row"><Check size={13} aria-hidden="true" /><span>{t('settings.boundaryNoWrite')}</span></div>
          <div className="bd-row"><Check size={13} aria-hidden="true" /><span>{t('settings.boundaryNoLaunch')}</span></div>
        </div>
      </div>
    </aside>
  )
}
