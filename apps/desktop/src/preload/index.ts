import { contextBridge, ipcRenderer } from 'electron'
import type { GrazingBridge, CoreMethod, CoreMethodMap, PreferencesPatch } from '@shared/ipc'
import type {
  ApiResult,
  BootstrapInfo,
  CoreStreamEvent,
  MenuAction,
  PerfMark,
  Preferences,
  StreamStatus
} from '@shared/types'
import { IPC } from '@shared/ipc'

function subscribe<T>(channel: string, listener: (payload: T) => void): () => void {
  const wrapped = (_event: unknown, payload: T): void => listener(payload)
  ipcRenderer.on(channel, wrapped)
  return () => {
    ipcRenderer.removeListener(channel, wrapped)
  }
}

const api: GrazingBridge = {
  call<M extends CoreMethod>(method: M, params?: CoreMethodMap[M]['params']): Promise<ApiResult<CoreMethodMap[M]['result']>> {
    return ipcRenderer.invoke(IPC.call, { method, params })
  },
  getPrefs(): Promise<Preferences> {
    return ipcRenderer.invoke(IPC.prefsGet).then((result: ApiResult<Preferences>) => {
      if (result.ok) return result.data
      throw new Error(result.error.message)
    })
  },
  updatePrefs(patch: PreferencesPatch): Promise<ApiResult<Preferences>> {
    return ipcRenderer.invoke(IPC.prefsUpdate, patch)
  },
  copyText(text: string): Promise<ApiResult<true>> {
    return ipcRenderer.invoke(IPC.copyText, text)
  },
  setSidebarCollapsed(collapsed: boolean): Promise<void> {
    return ipcRenderer.invoke(IPC.sidebarCollapsed, collapsed)
  },
  getBootstrap(): Promise<BootstrapInfo> {
    return ipcRenderer.invoke(IPC.bootstrap)
  },
  quitAndStopCore() {
    return ipcRenderer.invoke(IPC.quitAndStop)
  },
  perfMark(mark: PerfMark): Promise<void> {
    return ipcRenderer.invoke(IPC.perfMark, mark)
  },
  onCoreEvent(listener: (event: CoreStreamEvent) => void): () => void {
    return subscribe(IPC.coreEvent, listener)
  },
  onStreamStatus(listener: (status: StreamStatus) => void): () => void {
    return subscribe(IPC.streamStatus, listener)
  },
  onMenuAction(listener: (action: MenuAction) => void): () => void {
    return subscribe(IPC.menuAction, listener)
  },
  setMenuLanguage(language: 'en' | 'zh-CN'): Promise<void> {
    return ipcRenderer.invoke(IPC.setMenuLanguage, language)
  },
  onPrefsChanged(listener: (prefs: Preferences) => void): () => void {
    return subscribe(IPC.prefsChanged, listener)
  },
  platform: process.platform
}

contextBridge.exposeInMainWorld('grazing', api)
