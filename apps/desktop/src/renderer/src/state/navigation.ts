import { create } from 'zustand'
import type { DiffMode, SettingsSection, WorkspaceTab } from '@shared/types'

export type AppView =
  | { kind: 'overview' }
  | { kind: 'workspace'; workspaceId: string; tab: WorkspaceTab; mode?: DiffMode; project?: string | null; path?: string | null }
  | { kind: 'diff'; workspaceId: string; mode: DiffMode; project: string | null; path: string | null }
  | { kind: 'settings'; section: SettingsSection }

export type WizardRequest = { mode: 'create' } | { mode: 'add'; workspaceId: string }

export function diffOptionsFromView(view: AppView): { mode: DiffMode; project: string | null; path: string | null } {
  if (view.kind === 'diff') return { mode: view.mode, project: view.project, path: view.path }
  if (view.kind === 'workspace' && view.tab === 'changes') return { mode: view.mode ?? 'working', project: view.project ?? null, path: view.path ?? null }
  return { mode: 'working', project: null, path: null }
}

interface NavigationState {
  view: AppView
  activeWorkspaceId: string | null
  sidebarVisibleInDiff: boolean
  paletteOpen: boolean
  shortcutsOpen: boolean
  createWizard: WizardRequest | null
  removeWorkspaceId: string | null
  attachWorkspaceId: string | null
  quitDialogOpen: boolean
  settingsStatus: 'saved' | 'saving' | 'failed'
  setSettingsStatus: (status: 'saved' | 'saving' | 'failed') => void
  navigateOverview: () => void
  selectWorkspace: (id: string | null) => void
  openWorkspace: (id: string, tab?: WorkspaceTab) => void
  openWorkspaceChanges: (workspaceId: string, options?: { mode?: DiffMode; project?: string | null; path?: string | null }) => void
  setWorkspaceTab: (tab: WorkspaceTab) => void
  openDiff: (workspaceId: string, options?: { mode?: DiffMode; project?: string | null; path?: string | null }) => void
  setDiffState: (patch: { mode?: DiffMode; project?: string | null; path?: string | null }) => void
  openSettings: (section?: SettingsSection) => void
  setSettingsSection: (section: SettingsSection) => void
  toggleDiffSidebar: () => void
  setSidebarVisibleInDiff: (visible: boolean) => void
  setPaletteOpen: (open: boolean) => void
  setShortcutsOpen: (open: boolean) => void
  openWizard: (request: WizardRequest) => void
  closeWizard: () => void
  setRemoveWorkspaceId: (id: string | null) => void
  setAttachWorkspaceId: (id: string | null) => void
  setQuitDialogOpen: (open: boolean) => void
  resetOverlays: () => void
}

export const useNavigation = create<NavigationState>((set, get) => ({
  view: { kind: 'overview' },
  activeWorkspaceId: null,
  sidebarVisibleInDiff: false,
  paletteOpen: false,
  shortcutsOpen: false,
  createWizard: null,
  removeWorkspaceId: null,
  attachWorkspaceId: null,
  quitDialogOpen: false,
  navigateOverview: () => set({ view: { kind: 'overview' } }),
  selectWorkspace: (id) => set({ activeWorkspaceId: id }),
  openWorkspace: (id, tab = 'overview') =>
    set({ view: { kind: 'workspace', workspaceId: id, tab }, activeWorkspaceId: id }),
  openWorkspaceChanges: (workspaceId, options) =>
    set({
      view: {
        kind: 'workspace',
        workspaceId,
        tab: 'changes',
        mode: options?.mode ?? 'working',
        project: options?.project ?? null,
        path: options?.path ?? null
      },
      activeWorkspaceId: workspaceId
    }),
  setWorkspaceTab: (tab) => {
    const view = get().view
    if (view.kind !== 'workspace') return
    set({ view: { ...view, tab } })
  },
  openDiff: (workspaceId, options) =>
    set({
      view: {
        kind: 'diff',
        workspaceId,
        mode: options?.mode ?? 'working',
        project: options?.project ?? null,
        path: options?.path ?? null
      },
      activeWorkspaceId: workspaceId,
      sidebarVisibleInDiff: false
    }),
  setDiffState: (patch) => {
    const view = get().view
    if (view.kind === 'diff') {
      set({ view: { ...view, ...patch } })
      return
    }
    if (view.kind === 'workspace' && view.tab === 'changes') {
      set({ view: { ...view, mode: view.mode ?? 'working', ...patch } })
    }
  },
  openSettings: (section = 'appearance') =>
    set({ view: { kind: 'settings', section }, paletteOpen: false, shortcutsOpen: false }),
  setSettingsSection: (section) => {
    const view = get().view
    if (view.kind !== 'settings') return
    set({ view: { ...view, section } })
  },
  toggleDiffSidebar: () => set((state) => ({ sidebarVisibleInDiff: !state.sidebarVisibleInDiff })),
  setSidebarVisibleInDiff: (visible) => set({ sidebarVisibleInDiff: visible }),
  setPaletteOpen: (open) => set({ paletteOpen: open, shortcutsOpen: open ? false : get().shortcutsOpen }),
  setShortcutsOpen: (open) => set({ shortcutsOpen: open, paletteOpen: open ? false : get().paletteOpen }),
  openWizard: (request) =>
    set({ createWizard: request, paletteOpen: false, shortcutsOpen: false, removeWorkspaceId: null, attachWorkspaceId: null }),
  closeWizard: () => set({ createWizard: null }),
  setRemoveWorkspaceId: (id) => set({ removeWorkspaceId: id, paletteOpen: false }),
  setAttachWorkspaceId: (id) => set({ attachWorkspaceId: id, paletteOpen: false }),
  setQuitDialogOpen: (open) => set({ quitDialogOpen: open }),
  settingsStatus: 'saved',
  setSettingsStatus: (status) => set({ settingsStatus: status }),
  resetOverlays: () => {
    const state = get()
    if (!state.paletteOpen && !state.shortcutsOpen && state.createWizard === null && state.removeWorkspaceId === null && state.attachWorkspaceId === null && !state.quitDialogOpen) return
    set({ paletteOpen: false, shortcutsOpen: false, createWizard: null, removeWorkspaceId: null, attachWorkspaceId: null, quitDialogOpen: false })
  }
}))
