import { app, clipboard, ipcMain, type BrowserWindow, type IpcMainInvokeEvent } from 'electron'
import { mkdirSync, writeFileSync } from 'node:fs'
import { homedir } from 'node:os'
import { join } from 'node:path'
import type { ApiResult, BootstrapInfo, CoreStreamEvent, Diagnostics, PerfMark, StreamStatus } from '@shared/types'
import type { CoreMethod, CoreMethodMap, GrazingBridge, PreferencesPatch } from '@shared/ipc'
import { IPC } from '@shared/ipc'
import {
  callEnvelopeSchema,
  copyTextSchema,
  parseMethodParams,
  perfMarkSchema,
  preferencesPatchSchema
} from '@shared/schemas'
import {
  CoreClientError,
  attachAgent,
  cancelJob,
  createJob,
  fetchAgentPreview,
  fetchAgentTools,
  fetchBranches,
  fetchBuildPreview,
  fetchDiffFiles,
  fetchDiffPatch,
  fetchInfo,
  fetchJob,
  fetchJobLog,
  fetchJobs,
  fetchRemovalPlan,
  fetchSettings,
  fetchSnapshot,
  fetchUpdateStatus,
  fetchUsage,
  fetchWorkspaceStatus,
  openAgent,
  registrationSummary,
  scanDirectory,
  suggestNames,
  telemetry,
  updateSettings,
  displayRegistrationPath
} from './core'
import { getPreferences, prefsLoadWarning, updatePreferences } from './prefs'
import { ensureCoreService, quitAndStopCore } from './service'
import { setMenuLanguage } from './menu'
import type { LanguageCode } from '@shared/types'
import packageJson from '../../package.json'

export const APP_VERSION = packageJson.version

export interface IpcContext {
  getWindow(): BrowserWindow | null
  processStartWall: number
  getWindowReadyWall(): number | null
  bench: boolean
  benchMode: string
  runDir: string | null
}

let context: IpcContext | null = null
let pendingPatch: { key: string; controller: AbortController } | null = null
const perfMarks: PerfMark[] = []
let streamStatus: StreamStatus = {
  state: 'connecting',
  attempt: 0,
  lastResponseAt: null,
  error: null
}

function errorFrom(error: unknown): { code: string; message: string } {
  if (error instanceof CoreClientError) return { code: error.code, message: error.message }
  if (error && typeof error === 'object' && 'code' in error && 'message' in error) {
    const record = error as { code?: unknown; message?: unknown }
    if (typeof record.code === 'string' && typeof record.message === 'string') {
      return { code: record.code, message: record.message }
    }
  }
  if (error instanceof Error) return { code: 'desktop_error', message: error.message }
  return { code: 'desktop_error', message: '未知错误' }
}

function requireContext(): IpcContext {
  if (!context) throw new Error('IPC context is not ready')
  return context
}

function assertSender(event: IpcMainInvokeEvent): IpcContext {
  const ctx = requireContext()
  const window = ctx.getWindow()
  if (!window || event.sender !== window.webContents) {
    throw new CoreClientError('forbidden', '未授权的 IPC 调用来源')
  }
  return ctx
}

function writeRunFile(ctx: IpcContext, name: string, value: unknown): void {
  if (!ctx.runDir) return
  mkdirSync(ctx.runDir, { recursive: true })
  writeFileSync(join(ctx.runDir, name), JSON.stringify(value, null, 2), 'utf8')
}

function startPatchCancellation(key: string): AbortController {
  if (pendingPatch) pendingPatch.controller.abort()
  const controller = new AbortController()
  pendingPatch = { key, controller }
  return controller
}

function finishPatchCancellation(controller: AbortController): void {
  if (pendingPatch && pendingPatch.controller === controller) pendingPatch = null
}

async function dispatch<M extends CoreMethod>(method: M, params: CoreMethodMap[M]['params']): Promise<CoreMethodMap[M]['result']> {
  switch (method) {
    case 'info':
      return (await fetchInfo()) as CoreMethodMap[M]['result']
    case 'snapshot':
      return (await fetchSnapshot()) as CoreMethodMap[M]['result']
    case 'usage':
      return (await fetchUsage()) as CoreMethodMap[M]['result']
    case 'settings':
      return (await fetchSettings()) as CoreMethodMap[M]['result']
    case 'updateSettings': {
      const value = params as CoreMethodMap['updateSettings']['params']
      return (await updateSettings(value.language)) as CoreMethodMap[M]['result']
    }
    case 'workspaceStatus': {
      const value = params as CoreMethodMap['workspaceStatus']['params']
      return (await fetchWorkspaceStatus(value.id, value.fetch === true)) as CoreMethodMap[M]['result']
    }
    case 'diffFiles': {
      const value = params as CoreMethodMap['diffFiles']['params']
      return (await fetchDiffFiles(value.id, value.mode)) as CoreMethodMap[M]['result']
    }
    case 'diffPatch': {
      const value = params as CoreMethodMap['diffPatch']['params']
      const controller = startPatchCancellation(JSON.stringify(value))
      try {
        return (await fetchDiffPatch(value.id, value.project, value.path, value.mode, value.oldPath ?? null, controller.signal)) as CoreMethodMap[M]['result']
      } finally {
        finishPatchCancellation(controller)
      }
    }
    case 'removalPlan': {
      const value = params as CoreMethodMap['removalPlan']['params']
      return (await fetchRemovalPlan(value.id)) as CoreMethodMap[M]['result']
    }
    case 'scan': {
      const value = params as CoreMethodMap['scan']['params']
      return (await scanDirectory(value.directory)) as CoreMethodMap[M]['result']
    }
    case 'branches': {
      const value = params as CoreMethodMap['branches']['params']
      return (await fetchBranches(value.directory, value.projects)) as CoreMethodMap[M]['result']
    }
    case 'suggest': {
      const value = params as CoreMethodMap['suggest']['params']
      return (await suggestNames(value.description, value.projects, value.avoid)) as CoreMethodMap[M]['result']
    }
    case 'buildPreview': {
      const value = params as CoreMethodMap['buildPreview']['params']
      return (await fetchBuildPreview(value)) as CoreMethodMap[M]['result']
    }
    case 'agentTools':
      return (await fetchAgentTools()) as CoreMethodMap[M]['result']
    case 'agentPreview': {
      const value = params as CoreMethodMap['agentPreview']['params']
      return (await fetchAgentPreview(value)) as CoreMethodMap[M]['result']
    }
    case 'agentAttach': {
      const value = params as CoreMethodMap['agentAttach']['params']
      return (await attachAgent(value)) as CoreMethodMap[M]['result']
    }
    case 'agentOpen': {
      const value = params as CoreMethodMap['agentOpen']['params']
      return (await openAgent(value)) as CoreMethodMap[M]['result']
    }
    case 'createJob': {
      const value = params as CoreMethodMap['createJob']['params']
      return (await createJob(value)) as CoreMethodMap[M]['result']
    }
    case 'jobs':
      return (await fetchJobs()) as CoreMethodMap[M]['result']
    case 'job': {
      const value = params as CoreMethodMap['job']['params']
      return (await fetchJob(value.id)) as CoreMethodMap[M]['result']
    }
    case 'jobLog': {
      const value = params as CoreMethodMap['jobLog']['params']
      return (await fetchJobLog(value.id)) as CoreMethodMap[M]['result']
    }
    case 'cancelJob': {
      const value = params as CoreMethodMap['cancelJob']['params']
      return (await cancelJob(value.id)) as CoreMethodMap[M]['result']
    }
    case 'updateStatus':
      return (await fetchUpdateStatus()) as CoreMethodMap[M]['result']
    case 'ensureCore':
      return (await ensureCoreService()) as CoreMethodMap[M]['result']
    case 'diagnostics': {
      const registration = registrationSummary()
      const result: Diagnostics = {
        registrationPath: displayRegistrationPath(),
        registration: registration.exists
          ? { exists: true, pid: registration.pid, version: registration.version, url: registration.url }
          : { exists: false },
        request: telemetry.lastRequest,
        lastError: telemetry.lastError,
        lastResponseAt: telemetry.lastResponseAt,
        lastAttemptAt: telemetry.lastAttemptAt,
        retryAttempt: telemetry.retryAttempt,
        appVersion: APP_VERSION,
        electron: process.versions.electron ?? '',
        chrome: process.versions.chrome ?? '',
        node: process.versions.node ?? ''
      }
      return result as CoreMethodMap[M]['result']
    }
    case 'streamStatus':
      return { ...streamStatus } as CoreMethodMap[M]['result']
    default:
      throw new CoreClientError('unknown_method', `未知方法 ${String(method)}`)
  }
}

export function registerIpcHandlers(ctx: IpcContext): void {
  context = ctx

  ipcMain.handle(IPC.call, async (event, payload: unknown): Promise<ApiResult<unknown>> => {
    try {
      assertSender(event)
      const envelope = callEnvelopeSchema.safeParse(payload)
      if (!envelope.success) {
        return { ok: false, error: { code: 'invalid_argument', message: 'IPC 请求格式无效' } }
      }
      const { method, params } = envelope.data
      const parsed = parseMethodParams(method, params)
      const data = await dispatch(method, parsed as never)
      return { ok: true, data }
    } catch (error) {
      return { ok: false, error: errorFrom(error) }
    }
  })

  ipcMain.handle(IPC.prefsGet, async (event): Promise<ApiResult<ReturnType<typeof getPreferences>>> => {
    try {
      assertSender(event)
      return { ok: true, data: getPreferences() }
    } catch (error) {
      return { ok: false, error: errorFrom(error) }
    }
  })

  ipcMain.handle(IPC.prefsUpdate, async (event, patch: unknown): Promise<ApiResult<ReturnType<typeof getPreferences>>> => {
    try {
      assertSender(event)
      const parsed = preferencesPatchSchema.safeParse(patch)
      if (!parsed.success) {
        return { ok: false, error: { code: 'invalid_argument', message: '偏好设置参数无效' } }
      }
      const next = updatePreferences(parsed.data as PreferencesPatch)
      return { ok: true, data: next }
    } catch (error) {
      return { ok: false, error: errorFrom(error) }
    }
  })

  ipcMain.handle(IPC.copyText, async (event, text: unknown): Promise<ApiResult<true>> => {
    try {
      assertSender(event)
      const parsed = copyTextSchema.safeParse(text)
      if (!parsed.success) return { ok: false, error: { code: 'invalid_argument', message: '复制内容无效' } }
      clipboard.writeText(parsed.data)
      return { ok: true, data: true }
    } catch (error) {
      return { ok: false, error: errorFrom(error) }
    }
  })

  ipcMain.handle(IPC.sidebarCollapsed, async (event, collapsed: unknown): Promise<void> => {
    try {
      assertSender(event)
      const window = requireContext().getWindow()
      if (window && process.platform === 'darwin' && typeof collapsed === 'boolean') {
        window.setWindowButtonVisibility(!collapsed)
      }
    } catch {
      void 0
    }
  })

  ipcMain.handle(IPC.setMenuLanguage, async (event, language: unknown): Promise<void> => {
    try {
      assertSender(event)
      if (language === 'en' || language === 'zh-CN') setMenuLanguage(language as LanguageCode)
    } catch {
      void 0
    }
  })

  ipcMain.handle(IPC.bootstrap, async (event): Promise<BootstrapInfo> => {
    assertSender(event)
    const active = requireContext()
    return {
      appVersion: APP_VERSION,
      electron: process.versions.electron ?? '',
      chrome: process.versions.chrome ?? '',
      node: process.versions.node ?? '',
      platform: process.platform,
      homeDir: homedir(),
      isPackaged: app.isPackaged,
      processStartWall: active.processStartWall,
      windowReadyWall: active.getWindowReadyWall(),
      bench: active.bench,
      benchMode: active.benchMode,
      prefsWarning: prefsLoadWarning()
    }
  })

  ipcMain.handle(IPC.quitAndStop, async (event): Promise<ReturnType<typeof quitAndStopCore> extends Promise<infer R> ? R : never> => {
    try {
      assertSender(event)
      const result = await quitAndStopCore()
      if (result.ok) {
        setTimeout(() => app.quit(), 160)
      }
      return result
    } catch (error) {
      return { ok: false, error: errorFrom(error) }
    }
  })

  ipcMain.handle(IPC.perfMark, async (event, mark: unknown): Promise<void> => {
    try {
      assertSender(event)
      const active = requireContext()
      if (!active.bench || !active.runDir) return
      const parsed = perfMarkSchema.safeParse(mark)
      if (!parsed.success) return
      const entry: PerfMark = { name: parsed.data.name, data: parsed.data.data }
      perfMarks.push(entry)
      writeRunFile(active, 'progress.json', {
        phase: entry.name,
        data: entry.data ?? null,
        wall: Date.now(),
        pid: process.pid,
        processStartWall: active.processStartWall,
        windowReadyWall: active.getWindowReadyWall()
      })
      writeRunFile(active, 'marks.json', perfMarks)
      if (entry.name === 'result') {
        writeRunFile(active, 'result.json', entry.data ?? {})
      }
      if (entry.name === 'done') {
        setTimeout(() => app.quit(), 250)
      }
    } catch {
      void 0
    }
  })
}

export function sendToWindow(channel: string, payload: unknown): void {
  if (!context) return
  const window = context.getWindow()
  if (!window || window.isDestroyed()) return
  window.webContents.send(channel, payload)
}

export function sendCoreEvent(event: CoreStreamEvent): void {
  sendToWindow(IPC.coreEvent, event)
}

export function sendStreamStatus(status: StreamStatus): void {
  streamStatus = status
  sendToWindow(IPC.streamStatus, status)
}

export function currentStreamStatus(): StreamStatus {
  return { ...streamStatus }
}

export function sendMenuAction(action: string): void {
  sendToWindow(IPC.menuAction, action)
}

export type BridgeApi = GrazingBridge
