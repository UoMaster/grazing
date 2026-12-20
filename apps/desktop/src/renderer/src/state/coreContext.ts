import { createContext, useContext } from 'react'
import type { CoreInfo, Diagnostics, StreamStatus } from '@shared/types'

export type ConnectionStatus = 'booting' | 'connected' | 'disconnected'

export interface RestartNotice {
  epoch: number
  from: { pid: number; version: string }
  to: { pid: number; version: string }
  at: number
  interrupted: number
}

export interface CoreContextValue {
  status: ConnectionStatus
  info: CoreInfo | null
  stream: StreamStatus
  diagnostics: Diagnostics | null
  lastError: { code: string; message: string } | null
  localAttempt: number
  lastResponseAt: number | null
  restart: RestartNotice | null
  updateAvailable: string | null
  busyAction: boolean
  ensureError: { code: string; message: string } | null
  refreshAll: () => Promise<void>
  retryNow: () => Promise<void>
  ensureCoreAndRetry: () => Promise<void>
}

export const CoreContext = createContext<CoreContextValue | null>(null)

export function useCore(): CoreContextValue {
  const value = useContext(CoreContext)
  if (!value) throw new Error('useCore must be used within CoreProvider')
  return value
}

export function useConnected(): boolean {
  return useCore().status === 'connected'
}
