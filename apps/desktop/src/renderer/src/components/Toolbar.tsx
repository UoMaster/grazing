import * as DropdownMenu from '@radix-ui/react-dropdown-menu'
import { Check, ChevronRight, Ellipsis, Link2, Plus, RefreshCw, Search, Trash2 } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import type { WorkspaceDetails } from '@shared/types'
import { useCore } from '../state/coreContext'
import { useNavigation } from '../state/navigation'
import { workspaceTitle } from '../lib/grouping'
import { IconButton, Keycap, Spinner } from './ui'

interface ToolbarProps {
  workspace: WorkspaceDetails | null
  sidebarVisible: boolean
  refreshing: boolean
  disconnected?: boolean
  onToggleSidebar: () => void
  onOpenPalette: () => void
  onRefresh: () => void
  onNewWorkspace: () => void
  onAddProject: (workspaceId: string) => void
  onAttach: (workspaceId: string) => void
  onRemove: (workspaceId: string) => void
  onCopyPath: (path: string) => void
}

export function Toolbar(props: ToolbarProps): React.JSX.Element {
  const { t } = useTranslation()
  const core = useCore()
  const nav = useNavigation()
  const connected = core.status === 'connected'
  const rawView = nav.view
  const view = props.disconnected && rawView.kind !== 'settings' ? { kind: 'overview' as const } : rawView
  const { workspace, sidebarVisible } = props

  const moreMenu = workspace ? (
    <DropdownMenu.Root>
      <DropdownMenu.Trigger asChild>
        <IconButton label={t('toolbar.moreActions')} tooltip={t('toolbar.moreActions')}>
          <Ellipsis size={16} aria-hidden="true" />
        </IconButton>
      </DropdownMenu.Trigger>
      <DropdownMenu.Portal>
        <DropdownMenu.Content className="menu-content" align="end" sideOffset={6}>
          <DropdownMenu.Item className="menu-item" onSelect={() => nav.openWorkspace(workspace.id)}>
            {t('palette.cmdOpenDetail')}
          </DropdownMenu.Item>
          <DropdownMenu.Item className="menu-item" onSelect={() => props.onAttach(workspace.id)}>
            <Link2 size={13} aria-hidden="true" />
            {t('palette.cmdAttach')}
          </DropdownMenu.Item>
          <DropdownMenu.Item className="menu-item" onSelect={() => props.onCopyPath(workspace.path)}>
            {t('workspace.railCopyPath')}
          </DropdownMenu.Item>
          <DropdownMenu.Separator className="menu-sep" />
          <DropdownMenu.Item className="menu-item danger" onSelect={() => props.onRemove(workspace.id)}>
            <Trash2 size={13} aria-hidden="true" />
            {t('workspace.railRemoveButton')}
          </DropdownMenu.Item>
        </DropdownMenu.Content>
      </DropdownMenu.Portal>
    </DropdownMenu.Root>
  ) : null

  return (
    <header className="toolbar">
      <div className="tb-left">
        <IconButton
          label={sidebarVisible ? t('sidebar.collapseSidebar') : t('sidebar.expandSidebar')}
          tooltip={sidebarVisible ? t('toolbar.toggleSidebar') : t('toolbar.toggleSidebar')}
          onClick={props.onToggleSidebar}
        >
          <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.7" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
            <rect x="3" y="4" width="18" height="16" rx="2.5" />
            <path d="M9 4v16" />
          </svg>
        </IconButton>
        {view.kind === 'overview' ? (
          <span className="tb-title">{t('overview.title')}</span>
        ) : view.kind === 'settings' ? (
          <span className="tb-title">{t('toolbar.settingsSectionTitle')}</span>
        ) : (
          <nav className="crumbs" aria-label="Breadcrumb">
            <button type="button" className="crumb" onClick={() => nav.navigateOverview()}>
              {t('overview.title')}
            </button>
            {view.kind === 'workspace' && workspace?.group ? (
              <>
                <span className="sep" aria-hidden="true">
                  <ChevronRight size={12} />
                </span>
                <span className="crumb group">{workspace.group}</span>
              </>
            ) : null}
            {workspace ? (
              <>
                <span className="sep" aria-hidden="true">
                  <ChevronRight size={12} />
                </span>
                <button type="button" className={`crumb ${view.kind === 'workspace' ? 'here' : ''}`} onClick={() => nav.openWorkspace(workspace.id)}>
                  {workspaceTitle(workspace)}
                </button>
              </>
            ) : null}
            {view.kind === 'diff' ? (
              <>
                <span className="sep" aria-hidden="true">
                  <ChevronRight size={12} />
                </span>
                <span className="crumb here">{t('diff.focusTitle')}</span>
              </>
            ) : null}
          </nav>
        )}
      </div>

      <div className="tb-center">
        <button
          type="button"
          className={`cmd-center ${connected ? '' : 'off'}`}
          onClick={props.onOpenPalette}
          disabled={!connected}
          aria-keyshortcuts="Meta+K"
        >
          <Search size={13} aria-hidden="true" />
          <span>{t('toolbar.palettePlaceholder')}</span>
          <Keycap>⌘K</Keycap>
        </button>
      </div>

      <div className="tb-right">
        {view.kind === 'overview' ? (
          <>
            {!props.disconnected ? (
              <button
                type="button"
                className="btn btn-ghost"
                onClick={props.onRefresh}
                disabled={!connected || props.refreshing}
              >
                {props.refreshing ? <Spinner /> : <RefreshCw size={14} aria-hidden="true" />}
                <span>{props.refreshing ? t('toolbar.refreshing') : t('toolbar.refresh')}</span>
              </button>
            ) : null}
            <button
              type="button"
              className="btn btn-primary"
              onClick={props.onNewWorkspace}
              disabled={!connected}
            >
              <Plus size={14} aria-hidden="true" />
              <span>{t('toolbar.newWorkspace')}</span>
            </button>
          </>
        ) : null}
        {view.kind === 'workspace' && workspace ? (
          <>
            <button
              type="button"
              className="btn btn-ghost"
              onClick={props.onRefresh}
              disabled={!connected || props.refreshing}
            >
              {props.refreshing ? <Spinner /> : <RefreshCw size={14} aria-hidden="true" />}
              <span>{props.refreshing ? t('toolbar.refreshing') : t('toolbar.refresh')}</span>
            </button>
            <button
              type="button"
              className="btn btn-secondary"
              onClick={() => props.onAddProject(workspace.id)}
              disabled={!connected}
            >
              <Plus size={14} aria-hidden="true" />
              <span>{t('toolbar.addProject')}</span>
            </button>
            {moreMenu}
          </>
        ) : null}
        {view.kind === 'diff' ? (
          <>
            <button
              type="button"
              className="btn btn-ghost"
              onClick={props.onRefresh}
              disabled={!connected || props.refreshing}
            >
              {props.refreshing ? <Spinner /> : <RefreshCw size={14} aria-hidden="true" />}
              <span>{props.refreshing ? t('toolbar.refreshing') : t('toolbar.refresh')}</span>
            </button>
            {moreMenu}
          </>
        ) : null}
        {view.kind === 'settings' ? (
          <span
            className={`save-state ${nav.settingsStatus === 'saving' ? 'saving' : nav.settingsStatus === 'failed' ? 'failed' : ''}`}
            role="status"
            aria-live="polite"
          >
            {nav.settingsStatus === 'saving' ? <Spinner /> : <Check size={14} aria-hidden="true" />}
            <span>
              {nav.settingsStatus === 'saving'
                ? t('toolbar.settingsSaving')
                : nav.settingsStatus === 'failed'
                  ? t('toolbar.settingsFailed')
                  : t('toolbar.settingsSaved')}
            </span>
          </span>
        ) : null}
      </div>
    </header>
  )
}

export function useWorkspaceFromSnapshot(workspaces: WorkspaceDetails[], workspaceId: string | null): WorkspaceDetails | null {
  if (!workspaceId) return null
  return workspaces.find((workspace) => workspace.id === workspaceId) ?? null
}
