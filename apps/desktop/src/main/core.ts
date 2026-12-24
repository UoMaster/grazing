import type {
  AgentActivation,
  AgentAttachRequest,
  AgentAttachment,
  AgentOpenRequest,
  AgentPreview,
  AgentPreviewRequest,
  AgentToolsPayload,
  BranchesPayload,
  BuildPreview,
  BuildPreviewRequest,
  CoreInfo,
  DiffMode,
  DiffPayload,
  JobLogPayload,
  JobRequest,
  JobSnapshot,
  JobsPayload,
  PatchPayload,
  RemovalPlan,
  ScanPayload,
  SettingsPayload,
  SnapshotPayload,
  StatusOutput,
  SuggestPayload,
  UpdateStatus,
  Usage
} from '@shared/types'
import { CoreClientError, coreRequest, readRegistration, requestRaw } from './transport'

export { CoreClientError, coreRequest }
export { readRegistration, telemetry, registrationPath, displayRegistrationPath, registrationSummary } from './transport'
export type { CoreTelemetry } from './transport'

function ensureRecord(value: unknown, message: string): Record<string, unknown> {
  if (typeof value !== 'object' || value === null || Array.isArray(value)) {
    throw new CoreClientError('core_invalid_response', message)
  }
  return value as Record<string, unknown>
}

function ensureArray(value: unknown, message: string): unknown[] {
  if (!Array.isArray(value)) throw new CoreClientError('core_invalid_response', message)
  return value
}

function workspacePath(id: string, suffix = ''): string {
  return `/api/workspaces/${encodeURIComponent(id)}${suffix}`
}

export async function fetchInfo(): Promise<CoreInfo> {
  const value = ensureRecord(await coreRequest<unknown>('GET', '/api/info', { timeoutMs: 5000 }), 'Core 版本信息格式不符合协议')
  if (typeof value.version !== 'string' || typeof value.pid !== 'number') {
    throw new CoreClientError('core_invalid_response', 'Core 版本信息格式不符合协议')
  }
  return { version: value.version, pid: value.pid, uptime_ms: typeof value.uptime_ms === 'number' ? value.uptime_ms : 0 }
}

export async function fetchSnapshot(): Promise<SnapshotPayload> {
  const value = ensureRecord(await coreRequest<unknown>('GET', '/api/snapshot', { timeoutMs: 30000 }), '工作区快照格式不符合协议')
  ensureArray(value.workspaces, '工作区快照格式不符合协议')
  return {
    workspaces: value.workspaces as SnapshotPayload['workspaces'],
    warnings: Array.isArray(value.warnings) ? (value.warnings as string[]) : []
  }
}

export async function fetchUsage(): Promise<Usage> {
  const value = ensureRecord(await coreRequest<unknown>('GET', '/api/usage', { timeoutMs: 30000 }), '用量数据格式不符合协议')
  ensureRecord(value.runtime, '用量数据格式不符合协议')
  ensureRecord(value.disk, '用量数据格式不符合协议')
  ensureArray((value.disk as Record<string, unknown>).workspaces, '用量数据格式不符合协议')
  return value as unknown as Usage
}

export async function fetchSettings(): Promise<SettingsPayload> {
  const value = ensureRecord(await coreRequest<unknown>('GET', '/api/settings', { timeoutMs: 8000 }), '设置数据格式不符合协议')
  ensureRecord(value.settings, '设置数据格式不符合协议')
  if (value.effective_language !== 'en' && value.effective_language !== 'zh-CN') {
    throw new CoreClientError('core_invalid_response', '设置数据格式不符合协议')
  }
  return {
    settings: value.settings as SettingsPayload['settings'],
    effective_language: value.effective_language,
    warnings: Array.isArray(value.warnings) ? (value.warnings as string[]) : []
  }
}

export async function updateSettings(language: 'en' | 'zh-CN'): Promise<SettingsPayload> {
  const value = ensureRecord(
    await coreRequest<unknown>('PUT', '/api/settings', { body: { language }, timeoutMs: 8000 }),
    '设置数据格式不符合协议'
  )
  ensureRecord(value.settings, '设置数据格式不符合协议')
  if (value.effective_language !== 'en' && value.effective_language !== 'zh-CN') {
    throw new CoreClientError('core_invalid_response', '设置数据格式不符合协议')
  }
  return {
    settings: value.settings as SettingsPayload['settings'],
    effective_language: value.effective_language,
    warnings: Array.isArray(value.warnings) ? (value.warnings as string[]) : []
  }
}

export async function fetchWorkspaceStatus(id: string, fetch = false): Promise<StatusOutput> {
  const query = fetch ? '?fetch=true' : ''
  const value = ensureRecord(
    await coreRequest<unknown>('GET', workspacePath(id, `/status${query}`), { timeoutMs: fetch ? 60000 : 12000 }),
    '工作区状态格式不符合协议'
  )
  ensureArray(value.projects, '工作区状态格式不符合协议')
  ensureRecord(value.summary, '工作区状态格式不符合协议')
  return value as unknown as StatusOutput
}

export async function fetchDiffFiles(id: string, mode: DiffMode): Promise<DiffPayload> {
  const value = ensureRecord(
    await coreRequest<unknown>('GET', workspacePath(id, `/diff?mode=${encodeURIComponent(mode)}`), { timeoutMs: 30000 }),
    'Diff 文件列表格式不符合协议'
  )
  const rawFiles = ensureArray(value.files, 'Diff 文件列表格式不符合协议')
  const files = rawFiles.map((item) => {
    const file = ensureRecord(item, 'Diff 文件列表格式不符合协议')
    const status = typeof file.status === 'string' ? (file.status as DiffPayload['files'][number]['status']) : 'modified'
    return {
      project: typeof file.project === 'string' ? file.project : '',
      path: typeof file.path === 'string' ? file.path : '',
      old_path: typeof file.old_path === 'string' ? file.old_path : null,
      status,
      additions: typeof file.additions === 'number' ? file.additions : 0,
      deletions: typeof file.deletions === 'number' ? file.deletions : 0,
      binary: file.binary === true,
      too_large: file.too_large === true
    }
  })
  return {
    files,
    errors: Array.isArray(value.errors) ? (value.errors as [string, string][]) : [],
    untracked: typeof value.untracked === 'number' ? value.untracked : 0,
    staged: typeof value.staged === 'number' ? value.staged : 0,
    bases: Array.isArray(value.bases) ? (value.bases as DiffPayload['bases']) : []
  }
}

export async function fetchDiffPatch(
  id: string,
  project: string,
  path: string,
  mode: DiffMode,
  oldPath: string | null,
  signal?: AbortSignal
): Promise<PatchPayload> {
  const query = new URLSearchParams({ mode, project, path })
  if (oldPath) query.set('old_path', oldPath)
  const value = ensureRecord(
    await coreRequest<unknown>('GET', workspacePath(id, `/diff/patch?${query.toString()}`), {
      timeoutMs: 45000,
      signal
    }),
    'Diff 补丁格式不符合协议'
  )
  if (typeof value.text !== 'string') throw new CoreClientError('core_invalid_response', 'Diff 补丁格式不符合协议')
  return {
    text: value.text,
    truncated: value.truncated === true,
    escaped: value.escaped === true,
    bytes: typeof value.bytes === 'number' ? value.bytes : value.text.length,
    limit: typeof value.limit === 'number' ? value.limit : 2 * 1024 * 1024
  }
}

export async function fetchRemovalPlan(id: string): Promise<RemovalPlan> {
  const value = ensureRecord(
    await coreRequest<unknown>('GET', workspacePath(id, '/removal-plan'), { timeoutMs: 30000 }),
    '移除计划格式不符合协议'
  )
  ensureArray(value.projects, '移除计划格式不符合协议')
  return value as unknown as RemovalPlan
}

export async function scanDirectory(directory: string): Promise<ScanPayload> {
  const value = ensureRecord(
    await coreRequest<unknown>('POST', '/api/scan', { body: { directory }, timeoutMs: 30000 }),
    '扫描结果格式不符合协议'
  )
  ensureArray(value.projects, '扫描结果格式不符合协议')
  return { directory: typeof value.directory === 'string' ? value.directory : directory, projects: value.projects as ScanPayload['projects'] }
}

export async function fetchBranches(directory: string, projects: string[]): Promise<BranchesPayload> {
  const value = ensureRecord(
    await coreRequest<unknown>('POST', '/api/branches', { body: { directory, projects }, timeoutMs: 30000 }),
    '分支列表格式不符合协议'
  )
  ensureRecord(value.branches, '分支列表格式不符合协议')
  return value as unknown as BranchesPayload
}

export async function suggestNames(description: string, projects: string[], avoid: string[]): Promise<SuggestPayload> {
  const value = ensureRecord(
    await coreRequest<unknown>('POST', '/api/suggest', {
      body: { description, projects, avoid },
      timeoutMs: 60000
    }),
    '分支建议格式不符合协议'
  )
  ensureArray(value.names, '分支建议格式不符合协议')
  return { names: value.names as string[] }
}

export async function fetchBuildPreview(request: BuildPreviewRequest): Promise<BuildPreview> {
  const value = ensureRecord(
    await coreRequest<unknown>('POST', '/api/build/preview', { body: request, timeoutMs: 30000 }),
    '构建预览格式不符合协议'
  )
  ensureArray(value.projects, '构建预览格式不符合协议')
  ensureArray(value.conflicts, '构建预览格式不符合协议')
  return value as unknown as BuildPreview
}

export async function fetchAgentTools(): Promise<AgentToolsPayload> {
  const value = ensureRecord(await coreRequest<unknown>('GET', '/api/agent-tools', { timeoutMs: 8000 }), '代理工具格式不符合协议')
  ensureArray(value.tools, '代理工具格式不符合协议')
  return { tools: value.tools as AgentToolsPayload['tools'] }
}

export async function fetchAgentPreview(request: AgentPreviewRequest): Promise<AgentPreview> {
  const value = ensureRecord(
    await coreRequest<unknown>('POST', '/api/agent-tools/preview', { body: request, timeoutMs: 15000 }),
    '代理预览格式不符合协议'
  )
  return value as unknown as AgentPreview
}

export async function attachAgent(request: AgentAttachRequest): Promise<AgentAttachment> {
  const value = ensureRecord(
    await coreRequest<unknown>('POST', '/api/agent-tools/attach', { body: request, timeoutMs: 30000 }),
    '附加结果格式不符合协议'
  )
  return value as unknown as AgentAttachment
}

export async function openAgent(request: AgentOpenRequest): Promise<AgentActivation> {
  const value = ensureRecord(
    await coreRequest<unknown>('POST', '/api/agent-tools/open', { body: request, timeoutMs: 30000 }),
    '切换结果格式不符合协议'
  )
  return value as unknown as AgentActivation
}

export async function createJob(request: JobRequest): Promise<JobSnapshot> {
  const value = ensureRecord(
    await coreRequest<unknown>('POST', '/api/jobs', { body: request, timeoutMs: 10000 }),
    '任务格式不符合协议'
  )
  if (typeof value.id !== 'string') throw new CoreClientError('core_invalid_response', '任务格式不符合协议')
  return value as unknown as JobSnapshot
}

export async function fetchJobs(): Promise<JobsPayload> {
  const value = ensureRecord(await coreRequest<unknown>('GET', '/api/jobs', { timeoutMs: 8000 }), '任务列表格式不符合协议')
  ensureArray(value.jobs, '任务列表格式不符合协议')
  return { jobs: value.jobs as JobSnapshot[] }
}

export async function fetchJob(id: string): Promise<JobSnapshot> {
  const value = ensureRecord(
    await coreRequest<unknown>('GET', `/api/jobs/${encodeURIComponent(id)}`, { timeoutMs: 8000 }),
    '任务格式不符合协议'
  )
  return value as unknown as JobSnapshot
}

export async function fetchJobLog(id: string): Promise<JobLogPayload> {
  const value = ensureRecord(
    await coreRequest<unknown>('GET', `/api/jobs/${encodeURIComponent(id)}/log`, { timeoutMs: 8000 }),
    '任务日志格式不符合协议'
  )
  ensureArray(value.lines, '任务日志格式不符合协议')
  return { job: typeof value.job === 'string' ? value.job : id, lines: value.lines as JobLogPayload['lines'] }
}

export async function cancelJob(id: string): Promise<JobSnapshot> {
  const value = ensureRecord(
    await coreRequest<unknown>('POST', `/api/jobs/${encodeURIComponent(id)}/cancel`, { timeoutMs: 8000 }),
    '任务格式不符合协议'
  )
  return value as unknown as JobSnapshot
}

export async function fetchUpdateStatus(): Promise<UpdateStatus> {
  const value = ensureRecord(await coreRequest<unknown>('GET', '/api/update', { timeoutMs: 8000 }), '更新状态格式不符合协议')
  return {
    current: typeof value.current === 'string' ? value.current : '',
    latest: typeof value.latest === 'string' ? value.latest : null,
    available: value.available === true,
    url: typeof value.url === 'string' ? value.url : null
  }
}

export async function shutdownCore(): Promise<void> {
  const registration = readRegistration()
  const url = new URL('/api/shutdown', `${registration.url}/`)
  const response = await requestRaw(url, registration.token, { method: 'POST', timeoutMs: 5000 })
  if (response.status >= 400) throw new CoreClientError('core_http_error', `Core 返回 HTTP ${response.status}`, response.status)
}
