import { Suspense, lazy, useCallback, useEffect, useMemo, useRef, useState } from 'react'
import { useQueryClient } from '@tanstack/react-query'
import { useTranslation } from 'react-i18next'
import type { MenuAction, PersistedView, WorkspaceDetails } from '@shared/types'
import type { PreferencesPatch } from '@shared/ipc'
import { useCore } from './state/coreContext'
import { diffOptionsFromView, useNavigation } from './state/navigation'
import { usePrefs } from './state/prefs'
import { useToast } from './state/toasts'
import { useSettingsQuery, useSnapshotQuery } from './state/queries'
import { callCore, copyToClipboard, errorParts } from './lib/api'
import { orderedWorkspaces } from './lib/grouping'
import { queryKeys } from './lib/queryFns'
import { isComposingEvent, isTextEntryTarget, trackComposition } from './lib/ime'
import { Sidebar } from './components/Sidebar'
import { Toolbar } from './components/Toolbar'
import { OverviewView } from './components/overview/OverviewView'
import { WorkspaceView } from './components/workspace/WorkspaceView'
import { DiffView } from './components/diff/DiffView'
import { DisconnectedView, BootView } from './components/DisconnectedView'
import { CommandPalette } from './components/CommandPalette'
import { QuitDialog } from './components/QuitDialog'

trackComposition()
const SettingsView = lazy(() => import('./components/SettingsView').then((module) => ({ default: module.SettingsView })))
const CreateWizard = lazy(() => import('./components/wizard/CreateWizard').then((module) => ({ default: module.CreateWizard })))
const RemoveDialog = lazy(() => import('./components/RemoveDialog').then((module) => ({ default: module.RemoveDialog })))
const AttachDialog = lazy(() => import('./components/AttachDialog').then((module) => ({ default: module.AttachDialog })))
const ShortcutsDialog = lazy(() => import('./components/ShortcutsDialog').then((module) => ({ default: module.ShortcutsDialog })))


export function App(): React.JSX.Element {
  const { t } = useTranslation()
  const { prefs, update, bootstrap, language, setLanguageUi } = usePrefs()
  const core = useCore()
  const nav = useNavigation()
  const toast = useToast()
  const queryClient = useQueryClient()
  const connected = core.status === 'connected'
  const snapshotQuery = useSnapshotQuery()
  const settingsQuery = useSettingsQuery()
  const workspaces = useMemo(() => snapshotQuery.data?.workspaces ?? [], [snapshotQuery.data])
  const ordered = useMemo(() => orderedWorkspaces(workspaces), [workspaces])
  const view = nav.view
  const [refreshing, setRefreshing] = useState(false)
  const sidebarFilterRef = useRef<HTMLInputElement>(null)
  const restoredRef = useRef(false)
  const warnedRef = useRef(false)
  const restartEpochRef = useRef<number | null>(null)
  const updateShownRef = useRef<string | null>(null)

  const workspaceFromView = (stateView = view, list: WorkspaceDetails[] = workspaces): WorkspaceDetails | null => {
    if (stateView.kind !== 'workspace' && stateView.kind !== 'diff') return null
    return list.find((workspace) => workspace.id === stateView.workspaceId) ?? null
  }
  const currentWorkspace = workspaceFromView()
  const currentWorkspaceId =
    view.kind === 'workspace' || view.kind === 'diff' ? view.workspaceId : nav.activeWorkspaceId
  const activeWorkspace = workspaces.find((workspace) => workspace.id === currentWorkspaceId) ?? currentWorkspace

  useEffect(() => {
    const lang = settingsQuery.data?.effective_language
    if (!lang) return
    if (lang !== language) setLanguageUi(lang)
    if (prefs.lastLanguage !== lang) {
      void update({ lastLanguage: lang }).catch(() => undefined)
    }
  }, [settingsQuery.data?.effective_language, language, prefs.lastLanguage, setLanguageUi, update])

  useEffect(() => {
    if (warnedRef.current || !bootstrap.prefsWarning) return
    warnedRef.current = true
    toast.toast({ kind: 'info', title: t('prefsWarningTitle'), description: bootstrap.prefsWarning })
  }, [bootstrap.prefsWarning, t, toast])

  useEffect(() => {
    if (!core.restart) return
    if (restartEpochRef.current === core.restart.epoch) return
    restartEpochRef.current = core.restart.epoch
    toast.toast({
      kind: 'info',
      title: t('restartTitle'),
      description: t('restartDesc', {
        pid: core.restart.to.pid,
        version: core.restart.to.version,
        n: core.restart.interrupted
      })
    })
  }, [core.restart, t, toast])

  useEffect(() => {
    if (!core.updateAvailable || updateShownRef.current === core.updateAvailable) return
    updateShownRef.current = core.updateAvailable
    toast.toast({
      kind: 'info',
      title: t('updateAvailableTitle', { version: core.updateAvailable }),
      description: t('updateAvailableDesc')
    })
  }, [core.updateAvailable, t, toast])

  useEffect(() => {
    if (core.status !== 'disconnected') return
    nav.resetOverlays()
  }, [core.status, nav])

  useEffect(() => {
    if (!connected || !snapshotQuery.data || restoredRef.current) return
    restoredRef.current = true
    const ids = new Set(workspaces.map((workspace) => workspace.id))
    const saved = prefs.restoreWindow ? prefs.lastView : { kind: 'overview' as const }
    const state = useNavigation.getState()
    if (saved.kind === 'workspace' && ids.has(saved.workspaceId)) {
      nav.openWorkspace(saved.workspaceId, saved.tab)
    } else if (saved.kind === 'diff' && ids.has(saved.workspaceId)) {
      nav.openDiff(saved.workspaceId, { mode: saved.mode })
    } else if (saved.kind === 'settings') {
      nav.openSettings(saved.section)
    }
    if (saved.kind === 'overview' || saved.kind === 'settings') {
      if (prefs.restoreWindow && prefs.lastWorkspaceId && ids.has(prefs.lastWorkspaceId)) nav.selectWorkspace(prefs.lastWorkspaceId)
      else if (!state.activeWorkspaceId && ordered[0]) nav.selectWorkspace(ordered[0].id)
    }
  }, [connected, snapshotQuery.data, workspaces, ordered, prefs, nav])

  useEffect(() => {
    if (!connected) return
    const state = useNavigation.getState()
    if (workspaces.length === 0) {
      if (state.activeWorkspaceId) nav.selectWorkspace(null)
      if (state.view.kind === 'workspace' || state.view.kind === 'diff') nav.navigateOverview()
      return
    }
    const ids = new Set(workspaces.map((workspace) => workspace.id))
    if (!state.activeWorkspaceId || !ids.has(state.activeWorkspaceId)) {
      nav.selectWorkspace(ordered[0]?.id ?? null)
    }
    if ((state.view.kind === 'workspace' || state.view.kind === 'diff') && !ids.has(state.view.workspaceId)) {
      nav.navigateOverview()
    }
  }, [connected, workspaces, ordered, nav, snapshotQuery.dataUpdatedAt])

  useEffect(() => {
    if (!connected) return
    const timer = setTimeout(() => {
      const persisted: PersistedView =
        view.kind === 'overview'
          ? { kind: 'overview' }
          : view.kind === 'workspace'
            ? { kind: 'workspace', workspaceId: view.workspaceId, tab: view.tab }
            : view.kind === 'diff'
              ? { kind: 'diff', workspaceId: view.workspaceId, mode: view.mode }
              : { kind: 'settings', section: view.section }
      const patch: PreferencesPatch = {}
      if (JSON.stringify(persisted) !== JSON.stringify(prefs.lastView)) patch.lastView = persisted
      if (nav.activeWorkspaceId !== prefs.lastWorkspaceId) patch.lastWorkspaceId = nav.activeWorkspaceId
      if (Object.keys(patch).length > 0) void update(patch).catch(() => undefined)
    }, 350)
    return () => clearTimeout(timer)
  }, [connected, view, nav.activeWorkspaceId, prefs.lastView, prefs.lastWorkspaceId, update])

  const sidebarVisible = connected ? (view.kind === 'diff' ? nav.sidebarVisibleInDiff : !prefs.sidebarCollapsed) : true

  useEffect(() => {
    void window.grazing.setSidebarCollapsed(!sidebarVisible)
  }, [sidebarVisible])

  const copyPath = useCallback(
    async (path: string): Promise<void> => {
      try {
        await copyToClipboard(path)
        toast.toast({ kind: 'success', title: t('copiedPath') })
      } catch (error) {
        const parts = errorParts(error)
        toast.toast({ kind: 'error', title: t('copyFailed'), description: `${parts.code} · ${parts.message}` })
      }
    },
    [t, toast]
  )

  const blockingModalOpen =
    nav.createWizard !== null || nav.removeWorkspaceId !== null || nav.attachWorkspaceId !== null || nav.quitDialogOpen || nav.shortcutsOpen

  const refreshNow = useCallback(async (): Promise<void> => {
    if (!connected) return
    setRefreshing(true)
    try {
      await core.refreshAll()
      toast.toast({ kind: 'success', title: t('refreshDone') })
    } catch (error) {
      const parts = errorParts(error)
      toast.toast({ kind: 'error', title: t('refreshFailed'), description: `${parts.code} · ${parts.message}` })
    } finally {
      setRefreshing(false)
    }
  }, [connected, core, t, toast])

  const fetchNow = useCallback(async (): Promise<void> => {
    if (!connected) return
    const target = activeWorkspace
    if (!target) return
    try {
      const data = await callCore('workspaceStatus', { id: target.id, fetch: true })
      queryClient.setQueryData(queryKeys.status(target.id), data)
      void queryClient.invalidateQueries({ queryKey: ['core', 'snapshot'] })
      void queryClient.invalidateQueries({ queryKey: ['core', 'usage'] })
      void queryClient.invalidateQueries({ queryKey: ['core', 'diffFiles', target.id] })
      void queryClient.invalidateQueries({ queryKey: ['core', 'patch', target.id] })
      const failed = data.projects.find((project) => project.error)
      if (failed?.error) toast.toast({ kind: 'error', title: t('workspace.railFetchError', { message: failed.error }) })
      else toast.toast({ kind: 'success', title: t('workspace.railFetchDone') })
    } catch (error) {
      const parts = errorParts(error)
      toast.toast({ kind: 'error', title: t('workspace.railFetchError', { message: `${parts.code} · ${parts.message}` }) })
    }
  }, [activeWorkspace, connected, queryClient, t, toast])

  const openPalette = useCallback((): void => {
    if (nav.paletteOpen) {
      nav.setPaletteOpen(false)
      return
    }
    if (!connected || blockingModalOpen) return
    nav.setPaletteOpen(true)
  }, [blockingModalOpen, connected, nav])

  const openNewWorkspace = useCallback((): void => {
    if (!connected || blockingModalOpen || nav.paletteOpen) return
    nav.openWizard({ mode: 'create' })
  }, [blockingModalOpen, connected, nav])

  const openDiffForActive = useCallback((): void => {
    if (!connected || blockingModalOpen || nav.paletteOpen) return
    if (activeWorkspace) nav.openWorkspaceChanges(activeWorkspace.id, diffOptionsFromView(useNavigation.getState().view))
  }, [activeWorkspace, blockingModalOpen, connected, nav])

  const openFocusForActive = useCallback((): void => {
    if (!connected || blockingModalOpen || nav.paletteOpen) return
    if (activeWorkspace) nav.openDiff(activeWorkspace.id, diffOptionsFromView(useNavigation.getState().view))
  }, [activeWorkspace, blockingModalOpen, connected, nav])

  const openSettingsFromAnywhere = useCallback((): void => {
    if (blockingModalOpen || nav.paletteOpen) return
    nav.openSettings('appearance')
  }, [blockingModalOpen, nav])

  const toggleSidebar = useCallback((): void => {
    if (blockingModalOpen || nav.paletteOpen) return
    if (view.kind === 'diff') nav.toggleDiffSidebar()
    else void update({ sidebarCollapsed: !prefs.sidebarCollapsed }).catch(() => undefined)
  }, [blockingModalOpen, nav, nav.paletteOpen, prefs.sidebarCollapsed, update, view.kind])

  const openAddProject = useCallback((): void => {
    if (!connected || blockingModalOpen || nav.paletteOpen || !activeWorkspace) return
    nav.openWizard({ mode: 'add', workspaceId: activeWorkspace.id })
  }, [activeWorkspace, blockingModalOpen, connected, nav])

  const openRemove = useCallback((): void => {
    if (!connected || blockingModalOpen || nav.paletteOpen || !activeWorkspace) return
    nav.setRemoveWorkspaceId(activeWorkspace.id)
  }, [activeWorkspace, blockingModalOpen, connected, nav])

  const openAttach = useCallback((): void => {
    if (!connected || blockingModalOpen || nav.paletteOpen || !activeWorkspace) return
    nav.setAttachWorkspaceId(activeWorkspace.id)
  }, [activeWorkspace, blockingModalOpen, connected, nav])

  const handleMenuAction = useCallback(
    (action: MenuAction): void => {
      switch (action) {
        case 'palette.toggle':
          openPalette()
          break
        case 'workspace.new':
          openNewWorkspace()
          break
        case 'view.refresh':
          if (connected && !blockingModalOpen && !nav.paletteOpen) void refreshNow()
          break
        case 'workspace.fetch':
          if (connected && !blockingModalOpen && !nav.paletteOpen) void fetchNow()
          break
        case 'nav.overview':
          nav.navigateOverview()
          break
        case 'workspace.openDetail':
          if (activeWorkspace) nav.openWorkspace(activeWorkspace.id, 'overview')
          break
        case 'diff.open':
          openDiffForActive()
          break
        case 'settings.open':
          openSettingsFromAnywhere()
          break
        case 'sidebar.toggle':
          toggleSidebar()
          break
        case 'shortcuts.open':
          if (!blockingModalOpen && !nav.paletteOpen) nav.setShortcutsOpen(true)
          break
        case 'workspace.addProject':
          openAddProject()
          break
        case 'workspace.remove':
          openRemove()
          break
        case 'workspace.attach':
          openAttach()
          break
        case 'app.quitAndStopCore':
          nav.setQuitDialogOpen(true)
          break
        default:
          break
      }
    },
    [
      activeWorkspace,
      blockingModalOpen,
      connected,
      fetchNow,
      nav,
      openAddProject,
      openAttach,
      openDiffForActive,
      openFocusForActive,
      openNewWorkspace,
      openPalette,
      openRemove,
      openSettingsFromAnywhere,
      refreshNow,
      toggleSidebar
    ]
  )
  const menuHandlerRef = useRef(handleMenuAction)
  menuHandlerRef.current = handleMenuAction
  useEffect(() => window.grazing.onMenuAction((action) => menuHandlerRef.current(action)), [])

  const handleKeyDown = useCallback(
    (event: KeyboardEvent): void => {
      if (isComposingEvent(event)) return
      const mod = event.metaKey || event.ctrlKey
      const target = event.target
      const textEntry = isTextEntryTarget(target)
      const paletteOpen = nav.paletteOpen
      if (mod && !event.altKey && event.code === 'KeyK') {
        event.preventDefault()
        openPalette()
        return
      }
      if (blockingModalOpen) return
      if (paletteOpen) {
        if (mod && !event.shiftKey && !event.altKey && /^Digit[1-9]$/.test(event.code)) {
          event.preventDefault()
          const index = Number(event.code.slice(5)) - 1
          const targetWorkspace = ordered[index]
          nav.setPaletteOpen(false)
          if (targetWorkspace) nav.openWorkspace(targetWorkspace.id)
        }
        return
      }
      if (mod && !event.altKey && event.code === 'KeyN') {
        if (!event.shiftKey) {
          event.preventDefault()
          openNewWorkspace()
          return
        }
      }
      if (mod && event.code === 'KeyR') {
        event.preventDefault()
        if (event.shiftKey) void fetchNow()
        else void refreshNow()
        return
      }
      if (mod && !event.altKey && event.shiftKey && event.code === 'KeyD') {
        event.preventDefault()
        openFocusForActive()
        return
      }
      if (mod && !event.altKey && !event.shiftKey && event.code === 'KeyD') {
        event.preventDefault()
        openDiffForActive()
        return
      }
      if (mod && event.code === 'Comma') {
        event.preventDefault()
        openSettingsFromAnywhere()
        return
      }
      if (mod && event.code === 'Backslash') {
        event.preventDefault()
        toggleSidebar()
        return
      }
      if (mod && !event.shiftKey && !event.altKey && /^Digit[1-9]$/.test(event.code)) {
        event.preventDefault()
        const index = Number(event.code.slice(5)) - 1
        const targetWorkspace = ordered[index]
        if (targetWorkspace) nav.openWorkspace(targetWorkspace.id)
        return
      }
      if (!mod && !event.altKey && !textEntry && (event.key === '?' || (event.shiftKey && event.code === 'Slash'))) {
        event.preventDefault()
        nav.setShortcutsOpen(true)
        return
      }
      if (!mod && !event.altKey && !textEntry && event.code === 'Slash') {
        event.preventDefault()
        if (view.kind === 'diff') {
          const input = document.querySelector<HTMLInputElement>('.ft-search input')
          input?.focus()
          input?.select()
        } else {
          sidebarFilterRef.current?.focus()
          sidebarFilterRef.current?.select()
        }
      }
    },
    [
      blockingModalOpen,
      fetchNow,
      nav,
      openDiffForActive,
      openFocusForActive,
      openNewWorkspace,
      openPalette,
      openSettingsFromAnywhere,
      ordered,
      refreshNow,
      toggleSidebar,
      view.kind
    ]
  )
  const keyHandlerRef = useRef(handleKeyDown)
  keyHandlerRef.current = handleKeyDown
  useEffect(() => {
    const listener = (event: KeyboardEvent): void => keyHandlerRef.current(event)
    window.addEventListener('keydown', listener)
    return () => window.removeEventListener('keydown', listener)
  }, [])

  if (core.status === 'booting') return <BootView />
  if (connected && snapshotQuery.data === undefined) return <BootView />

  const settingsOffline = !connected && view.kind === 'settings'
  const toolbarWorkspace = connected && (view.kind === 'workspace' || view.kind === 'diff') ? currentWorkspace : null

  return (
    <>
      <div className={`app-shell ${sidebarVisible ? '' : 'sidebar-hidden'}`}>
        {sidebarVisible ? <Sidebar filterRef={sidebarFilterRef} /> : null}
        <div className="main">
          <Toolbar
            workspace={toolbarWorkspace}
            sidebarVisible={sidebarVisible}
            refreshing={refreshing}
            disconnected={!connected}
            onToggleSidebar={toggleSidebar}
            onOpenPalette={openPalette}
            onRefresh={() => void refreshNow()}
            onNewWorkspace={openNewWorkspace}
            onAddProject={(id) => {
              if (connected) nav.openWizard({ mode: 'add', workspaceId: id })
            }}
            onAttach={(id) => nav.setAttachWorkspaceId(id)}
            onRemove={(id) => nav.setRemoveWorkspaceId(id)}
            onCopyPath={(path) => void copyPath(path)}
          />
          {connected ? (
            view.kind === 'overview' ? (
              <OverviewView />
            ) : view.kind === 'workspace' ? (
              <WorkspaceView workspaceId={view.workspaceId} />
            ) : view.kind === 'diff' ? (
              <DiffView workspaceId={view.workspaceId} />
            ) : (
              <Suspense fallback={null}>
                <SettingsView />
              </Suspense>
            )
          ) : settingsOffline ? (
            <Suspense fallback={null}>
              <SettingsView />
            </Suspense>
          ) : (
            <DisconnectedView />
          )}
        </div>
      </div>
      <Suspense fallback={null}>
        {nav.paletteOpen ? <CommandPalette /> : null}
        {nav.createWizard ? <CreateWizard request={nav.createWizard} onClose={() => nav.closeWizard()} /> : null}
        {nav.removeWorkspaceId ? <RemoveDialog workspaceId={nav.removeWorkspaceId} onClose={() => nav.setRemoveWorkspaceId(null)} /> : null}
        {nav.attachWorkspaceId ? <AttachDialog workspaceId={nav.attachWorkspaceId} onClose={() => nav.setAttachWorkspaceId(null)} /> : null}
        {nav.shortcutsOpen ? <ShortcutsDialog onClose={() => nav.setShortcutsOpen(false)} /> : null}
        {nav.quitDialogOpen ? <QuitDialog onClose={() => nav.setQuitDialogOpen(false)} /> : null}
      </Suspense>
    </>
  )
}
