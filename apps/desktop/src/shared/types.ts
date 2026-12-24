export type DiffMode = 'working' | 'staged' | 'base'
export type JobStatus = 'queued' | 'running' | 'succeeded' | 'failed' | 'cancelled'
export type LanguageCode = 'en' | 'zh-CN'
export type ThemePreference = 'system' | 'light' | 'dark'
export type SettingsSection = 'appearance' | 'general' | 'language' | 'agents' | 'shortcuts' | 'about'
export type WorkspaceTab = 'overview' | 'changes' | 'activity'

export interface ProjectDetails {
  name: string
  source: string
  worktree: string
  base: string | null
  branch: string | null
  changes: number
  present: boolean
}

export interface WorkspaceDetails {
  id: string
  reference: string
  name: string
  group: string | null
  source: string
  path: string
  branch: string
  intent: string | null
  agents: boolean
  created_at: number
  updated_at: number
  projects: ProjectDetails[]
}

export interface SnapshotPayload {
  workspaces: WorkspaceDetails[]
  warnings: string[]
}

export interface CommitInfo {
  hash: string
  subject: string
  timestamp: number
}

export interface ProjectStatus {
  name: string
  source: string
  worktree: string
  branch: string | null
  base: string | null
  present: boolean
  dirty: number
  staged: number
  unstaged: number
  untracked: number
  conflicts: number
  ahead: number | null
  behind: number | null
  unpushed: number | null
  last_commit: CommitInfo | null
  error: string | null
  base_error: string | null
  resolved_base?: ResolvedBase | null
}

export interface StatusSummary {
  projects: number
  missing: number
  dirty: number
  conflicts: number
  ahead: number
  behind: number
  unpushed: number
}

export interface StatusOutput {
  workspace: string
  id: string
  branch: string
  intent: string | null
  source: string
  path: string
  summary: StatusSummary
  projects: ProjectStatus[]
}

export interface ResolvedBase {
  recorded: string
  ref_name: string | null
  ref_oid: string | null
  base_oid: string | null
  merge_base: string
  fallback: string | null
  warning: string | null
  candidates: string[]
}

export interface ProjectBaseInfo {
  project: string
  resolved: ResolvedBase
}

export type FileStatus = 'modified' | 'added' | 'deleted' | 'renamed' | 'type_changed' | 'unmerged' | 'untracked'

export interface FileEntry {
  project: string
  path: string
  old_path: string | null
  status: FileStatus
  additions: number
  deletions: number
  binary: boolean
  too_large: boolean
}

export interface DiffPayload {
  files: FileEntry[]
  errors: [string, string][]
  untracked: number
  staged: number
  bases: ProjectBaseInfo[]
}

export interface PatchPayload {
  text: string
  truncated: boolean
  escaped: boolean
  bytes: number
  limit: number
}

export interface ProcessUsage {
  pid: number
  rss: number
  virtual_size: number
  cpu_ms: number
  command: string
}

export interface RuntimeUsage {
  processes: ProcessUsage[]
  rss: number
  virtual_size: number
  cpu_ms: number
}

export interface MemoryUsage {
  total: number
  available: number
}

export interface WorkspaceUsage {
  id: string
  reference: string
  path: string
  projects: number
  present: boolean
  bytes: number
}

export interface DiskUsage {
  total: number
  registry: number
  volume_total: number
  volume_available: number
  workspaces: WorkspaceUsage[]
}

export interface Usage {
  runtime: RuntimeUsage
  memory: MemoryUsage
  disk: DiskUsage
  workspaces: number
  projects: number
}

export interface SettingsPayload {
  settings: { version: number; language: LanguageCode | null }
  effective_language: LanguageCode
  warnings: string[]
}

export interface AgentTool {
  id: string
  name: string
  description: string
  available: boolean
  reason: string | null
}

export interface AgentToolsPayload {
  tools: AgentTool[]
}

export interface AgentPreviewRequest {
  tool: string
  path: string
  name: string
}

export interface AgentPreview {
  tool: string
  path: string
  name: string
  action: 'create' | 'reuse' | string
  existing_id: string | null
  existing_name: string | null
}

export interface AgentAttachRequest {
  tool: string
  path: string
  name: string
}

export interface AgentAttachment {
  tool: string
  path: string
  name: string
  id: string | null
  detail: string | null
}

export interface AgentOpenRequest {
  tool: string
  path: string
}

export interface AgentActivation {
  tool: string
  path: string
  method: string
}

export interface RemovalProject {
  name: string
  source: string
  worktree: string
  branch: string | null
  base: string | null
  branch_exists: boolean
  delete_branch: string | null
  changes: number
  unpushed: number
  unmerged: number | null
  present: boolean
  branch_in_use: string | null
  source_missing: boolean
}

export interface RemovalPlan {
  workspace: string
  id: string
  branch: string
  path: string
  present: boolean
  projects: RemovalProject[]
}

export interface ScanProject {
  name: string
  path: string
  branch: string | null
  changes: number
  has_commits: boolean
}

export interface ScanPayload {
  directory: string
  projects: ScanProject[]
}

export interface BranchesPayload {
  branches: Record<string, string[]>
}

export interface SuggestPayload {
  names: string[]
}

export interface BuildConflict {
  code: string
  project: string | null
  branch: string | null
  path: string | null
  message: string
}

export interface BuildPreviewProject {
  name: string
  base: string
  branch: string
  worktree: string
  branch_exists: boolean
}

export interface BuildPreview {
  workspace: string
  id: string
  path: string
  branch: string
  intent: string | null
  agents: string | null
  projects: BuildPreviewProject[]
  conflicts: BuildConflict[]
}

export interface BuildPreviewRequest {
  mode: 'create' | 'add'
  directory: string
  workspace?: string | null
  name?: string | null
  intent?: string | null
  projects: { name: string; base: string }[]
}

export interface LogLine {
  stream: string
  text: string
}

export interface JobSnapshot {
  id: string
  client_id: number | null
  workspace: string | null
  title: string
  status: JobStatus
  pid: number | null
  started_at: number
  finished_at: number | null
  exit_code: number | null
  error: string | null
}

export interface JobRequest {
  workspace: string | null
  title: string
  client_id: number
  args: string[]
}

export interface JobsPayload {
  jobs: JobSnapshot[]
}

export interface JobLogPayload {
  job: string
  lines: LogLine[]
}

export interface CoreInfo {
  version: string
  pid: number
  uptime_ms: number
}

export interface UpdateStatus {
  current: string
  latest: string | null
  available: boolean
  url: string | null
}

export interface WindowBounds {
  x?: number
  y?: number
  width: number
  height: number
  maximized?: boolean
}

export type PersistedView =
  | { kind: 'overview' }
  | { kind: 'workspace'; workspaceId: string; tab: WorkspaceTab }
  | { kind: 'diff'; workspaceId: string; mode: DiffMode }
  | { kind: 'settings'; section: SettingsSection }

export interface Preferences {
  version: 1
  theme: ThemePreference
  reduceMotion: boolean
  restoreWindow: boolean
  sidebarWidth: number
  sidebarCollapsed: boolean
  windowBounds: WindowBounds | null
  lastView: PersistedView
  lastWorkspaceId: string | null
  recentCommands: string[]
  lastLanguage: LanguageCode | null
}

export interface BootstrapInfo {
  appVersion: string
  electron: string
  chrome: string
  node: string
  platform: string
  homeDir: string
  isPackaged: boolean
  processStartWall: number
  windowReadyWall: number | null
  bench: boolean
  benchMode: string
  prefsWarning: string | null
}

export interface CoreStreamEvent {
  type: string
  data: unknown
}

export interface StreamStatus {
  state: 'connected' | 'connecting' | 'disconnected'
  attempt: number
  lastResponseAt: number | null
  error: { code: string; message: string } | null
}

export interface StreamJobOutput {
  job: string
  client_id: number | null
  stream: string
  line: string
}

export interface Diagnostics {
  registrationPath: string
  registration: { exists: boolean; pid?: number; version?: string; url?: string } | null
  request: string
  lastError: { code: string; message: string } | null
  lastResponseAt: number | null
  lastAttemptAt: number | null
  retryAttempt: number
  appVersion: string
  electron: string
  chrome: string
  node: string
}

export interface EnsureCoreResult {
  ok: boolean
  error: { code: string; message: string } | null
}

export interface QuitResult {
  ok: boolean
  error: { code: string; message: string } | null
}

export type MenuAction =
  | 'palette.toggle'
  | 'workspace.new'
  | 'view.refresh'
  | 'workspace.fetch'
  | 'nav.overview'
  | 'workspace.openDetail'
  | 'diff.open'
  | 'settings.open'
  | 'sidebar.toggle'
  | 'shortcuts.open'
  | 'workspace.addProject'
  | 'workspace.remove'
  | 'workspace.attach'
  | 'app.quitAndStopCore'

export interface PerfMark {
  name: string
  data?: Record<string, unknown>
}

export type ApiResult<T> =
  | { ok: true; data: T }
  | { ok: false; error: { code: string; message: string } }
