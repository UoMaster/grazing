import type {
  AgentActivation,
  AgentAttachRequest,
  AgentAttachment,
  AgentOpenRequest,
  AgentPreview,
  AgentPreviewRequest,
  AgentToolsPayload,
  ApiResult,
  BootstrapInfo,
  BranchesPayload,
  BuildPreview,
  BuildPreviewRequest,
  CoreInfo,
  CoreStreamEvent,
  Diagnostics,
  DiffMode,
  DiffPayload,
  EnsureCoreResult,
  JobLogPayload,
  JobRequest,
  JobSnapshot,
  JobsPayload,
  MenuAction,
  PatchPayload,
  PerfMark,
  Preferences,
  QuitResult,
  RemovalPlan,
  ScanPayload,
  SettingsPayload,
  SnapshotPayload,
  StatusOutput,
  StreamStatus,
  SuggestPayload,
  UpdateStatus,
  Usage
} from './types'

export interface CoreMethodMap {
  info: { params: undefined; result: CoreInfo }
  snapshot: { params: undefined; result: SnapshotPayload }
  usage: { params: undefined; result: Usage }
  settings: { params: undefined; result: SettingsPayload }
  updateSettings: { params: { language: 'en' | 'zh-CN' }; result: SettingsPayload }
  workspaceStatus: { params: { id: string; fetch?: boolean }; result: StatusOutput }
  diffFiles: { params: { id: string; mode: DiffMode }; result: DiffPayload }
  diffPatch: { params: { id: string; project: string; path: string; mode: DiffMode; oldPath?: string | null }; result: PatchPayload }
  removalPlan: { params: { id: string }; result: RemovalPlan }
  scan: { params: { directory: string }; result: ScanPayload }
  branches: { params: { directory: string; projects: string[] }; result: BranchesPayload }
  suggest: { params: { description: string; projects: string[]; avoid: string[] }; result: SuggestPayload }
  buildPreview: { params: BuildPreviewRequest; result: BuildPreview }
  agentTools: { params: undefined; result: AgentToolsPayload }
  agentPreview: { params: AgentPreviewRequest; result: AgentPreview }
  agentAttach: { params: AgentAttachRequest; result: AgentAttachment }
  agentOpen: { params: AgentOpenRequest; result: AgentActivation }
  createJob: { params: JobRequest; result: JobSnapshot }
  jobs: { params: undefined; result: JobsPayload }
  job: { params: { id: string }; result: JobSnapshot }
  jobLog: { params: { id: string }; result: JobLogPayload }
  cancelJob: { params: { id: string }; result: JobSnapshot }
  updateStatus: { params: undefined; result: UpdateStatus }
  ensureCore: { params: undefined; result: EnsureCoreResult }
  diagnostics: { params: undefined; result: Diagnostics }
  streamStatus: { params: undefined; result: StreamStatus }
}

export type CoreMethod = keyof CoreMethodMap

export interface PreferencesPatch {
  theme?: Preferences['theme']
  reduceMotion?: boolean
  restoreWindow?: boolean
  sidebarWidth?: number
  sidebarCollapsed?: boolean
  lastView?: Preferences['lastView']
  lastWorkspaceId?: string | null
  recentCommands?: string[]
  lastLanguage?: Preferences['lastLanguage']
}

export interface GrazingBridge {
  call<M extends CoreMethod>(
    method: M,
    params?: CoreMethodMap[M]['params']
  ): Promise<ApiResult<CoreMethodMap[M]['result']>>
  getPrefs(): Promise<Preferences>
  updatePrefs(patch: PreferencesPatch): Promise<ApiResult<Preferences>>
  copyText(text: string): Promise<ApiResult<true>>
  setSidebarCollapsed(collapsed: boolean): Promise<void>
  getBootstrap(): Promise<BootstrapInfo>
  quitAndStopCore(): Promise<QuitResult>
  perfMark(mark: PerfMark): Promise<void>
  onCoreEvent(listener: (event: CoreStreamEvent) => void): () => void
  onStreamStatus(listener: (status: StreamStatus) => void): () => void
  onMenuAction(listener: (action: MenuAction) => void): () => void
  setMenuLanguage(language: 'en' | 'zh-CN'): Promise<void>
  onPrefsChanged(listener: (prefs: Preferences) => void): () => void
  platform: string
}

export const IPC = {
  call: 'grazing:call',
  prefsGet: 'grazing:prefs-get',
  prefsUpdate: 'grazing:prefs-update',
  copyText: 'grazing:copy-text',
  sidebarCollapsed: 'grazing:sidebar-collapsed',
  bootstrap: 'grazing:bootstrap',
  quitAndStop: 'grazing:quit-and-stop',
  perfMark: 'grazing:perf-mark',
  coreEvent: 'grazing:core-event',
  streamStatus: 'grazing:stream-status',
  menuAction: 'grazing:menu-action',
  setMenuLanguage: 'grazing:menu-language',
  prefsChanged: 'grazing:prefs-changed'
} as const
