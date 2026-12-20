import { useCallback, useEffect, useMemo, useRef, useState, type ReactNode } from 'react'
import { useQueryClient } from '@tanstack/react-query'
import type { CoreInfo, CoreStreamEvent, Diagnostics, JobSnapshot, StreamStatus } from '@shared/types'
import { callCore, errorParts } from '../lib/api'
import { queryKeys } from '../lib/queryFns'
import { useActivityStore } from './activity'
import { CoreContext, type ConnectionStatus, type CoreContextValue, type RestartNotice } from './coreContext'

function retryDelay(attempt: number): number {
  if (attempt <= 1) return 2000
  if (attempt === 2) return 4000
  if (attempt === 3) return 8000
  return 15000
}

export function CoreProvider({ children }: { children: ReactNode }): React.JSX.Element {
  const queryClient = useQueryClient()
  const [status, setStatus] = useState<ConnectionStatus>('booting')
  const statusRef = useRef<ConnectionStatus>('booting')
  const [info, setInfo] = useState<CoreInfo | null>(null)
  const [stream, setStream] = useState<StreamStatus>({ state: 'connecting', attempt: 0, lastResponseAt: null, error: null })
  const [diagnostics, setDiagnostics] = useState<Diagnostics | null>(null)
  const [lastError, setLastError] = useState<{ code: string; message: string } | null>(null)
  const [localAttempt, setLocalAttempt] = useState(0)
  const [lastResponseAt, setLastResponseAt] = useState<number | null>(null)
  const [restart, setRestart] = useState<RestartNotice | null>(null)
  const [updateAvailable, setUpdateAvailable] = useState<string | null>(null)
  const [busyAction, setBusyAction] = useState(false)
  const [ensureError, setEnsureError] = useState<{ code: string; message: string } | null>(null)
  const identityRef = useRef<{ pid: number; version: string } | null>(null)
  const lastBootAtRef = useRef(0)
  const bootPromiseRef = useRef<Promise<void> | null>(null)
  const bootQueuedRef = useRef(false)
  const bootRef = useRef<() => Promise<void>>(async () => undefined)

  const setStatusBoth = useCallback((next: ConnectionStatus) => {
    statusRef.current = next
    setStatus(next)
  }, [])

  const refreshDiagnostics = useCallback(async (fallbackError?: unknown) => {
    try {
      const diag = await callCore('diagnostics')
      setDiagnostics(diag)
      if (diag.lastError) setLastError(diag.lastError)
      else if (fallbackError) setLastError(errorParts(fallbackError))
      if (diag.lastResponseAt !== null) setLastResponseAt(diag.lastResponseAt)
    } catch (error) {
      if (fallbackError) setLastError(errorParts(fallbackError))
      else setLastError(errorParts(error))
    }
  }, [])

  const handleRestart = useCallback(
    (previous: { pid: number; version: string }, next: CoreInfo) => {
      const interrupted = useActivityStore.getState().markInterrupted(Date.now()).length
      queryClient.removeQueries({ queryKey: ['core', 'job'] })
      queryClient.removeQueries({ queryKey: ['core', 'jobLog'] })
      queryClient.removeQueries({ queryKey: ['core', 'jobs'] })
      for (const key of ['status', 'diffFiles', 'patch', 'removalPlan', 'agentTools', 'usage', 'updateStatus']) {
        void queryClient.invalidateQueries({ queryKey: ['core', key] })
      }
      setRestart({
        epoch: Date.now(),
        from: previous,
        to: { pid: next.pid, version: next.version },
        at: Date.now(),
        interrupted
      })
    },
    [queryClient]
  )

  const boot = useCallback((): Promise<void> => {
    if (bootPromiseRef.current) {
      bootQueuedRef.current = true
      return bootPromiseRef.current
    }
    const task = (async () => {
      try {
        const nextInfo = await callCore('info')
        const previous = identityRef.current
        const changed = previous !== null && (previous.pid !== nextInfo.pid || previous.version !== nextInfo.version)
        identityRef.current = { pid: nextInfo.pid, version: nextInfo.version }
        const snapshot = await callCore('snapshot')
        queryClient.setQueryData(queryKeys.snapshot, snapshot)
        setInfo(nextInfo)
        lastBootAtRef.current = Date.now()
        setStatusBoth('connected')
        setDiagnostics(null)
        setLastError(null)
        setEnsureError(null)
        setLocalAttempt(0)
        setLastResponseAt(Date.now())
        if (changed && previous) handleRestart(previous, nextInfo)
        for (const key of ['status', 'usage', 'settings', 'agentTools', 'jobs']) {
          void queryClient.invalidateQueries({ queryKey: ['core', key] })
        }
      } catch (error) {
        setInfo(null)
        setStatusBoth('disconnected')
        setLocalAttempt((value) => value + 1)
        queryClient.removeQueries({ queryKey: ['core'] })
        await refreshDiagnostics(error)
      } finally {
        bootPromiseRef.current = null
        if (bootQueuedRef.current) {
          bootQueuedRef.current = false
          queueMicrotask(() => {
            void bootRef.current()
          })
        }
      }
    })()
    bootPromiseRef.current = task
    return task
  }, [handleRestart, queryClient, refreshDiagnostics, setStatusBoth])

  useEffect(() => {
    bootRef.current = boot
  }, [boot])

  useEffect(() => {
    void bootRef.current()
  }, [])

  useEffect(() => {
    if (status !== 'disconnected') return
    const attempt = Math.max(1, localAttempt)
    const timer = setTimeout(() => {
      void bootRef.current()
    }, retryDelay(attempt))
    return () => clearTimeout(timer)
  }, [status, localAttempt])

  const handleCoreEvent = useCallback(
    (event: CoreStreamEvent) => {
      if (event.type === 'server.connected') {
        if (bootPromiseRef.current) return
        if (statusRef.current === 'disconnected') {
          void bootRef.current()
          return
        }
        if (statusRef.current === 'connected' && Date.now() - lastBootAtRef.current > 900) {
          void bootRef.current()
        }
        return
      }
      if (statusRef.current !== 'connected') return
      if (event.type === 'workspace.updated') {
        const data = event.data as { id?: unknown } | null
        const id = data && typeof data.id === 'string' ? data.id : null
        void queryClient.invalidateQueries({ queryKey: ['core', 'snapshot'] })
        void queryClient.invalidateQueries({ queryKey: ['core', 'usage'] })
        if (id) {
          void queryClient.invalidateQueries({ queryKey: ['core', 'status', id] })
          void queryClient.invalidateQueries({ queryKey: ['core', 'diffFiles', id] })
          void queryClient.invalidateQueries({ queryKey: ['core', 'patch', id] })
          void queryClient.invalidateQueries({ queryKey: ['core', 'removalPlan', id] })
        } else {
          for (const key of ['status', 'diffFiles', 'patch', 'removalPlan']) {
            void queryClient.invalidateQueries({ queryKey: ['core', key] })
          }
        }
        return
      }
      if (event.type.startsWith('job.')) {
        if (event.type === 'job.output') return
        const job = event.data as JobSnapshot | null
        if (!job || typeof job.id !== 'string') return
        useActivityStore.getState().upsertJobs([job])
        void queryClient.invalidateQueries({ queryKey: ['core', 'jobs'] })
        void queryClient.invalidateQueries({ queryKey: ['core', 'job', job.id] })
        void queryClient.invalidateQueries({ queryKey: ['core', 'jobLog', job.id] })
        if (event.type === 'job.finished') {
          for (const key of ['snapshot', 'usage', 'status', 'diffFiles', 'patch', 'removalPlan']) {
            void queryClient.invalidateQueries({ queryKey: ['core', key] })
          }
        }
        return
      }
      if (event.type === 'update.available') {
        const data = event.data as { version?: unknown } | null
        if (data && typeof data.version === 'string') setUpdateAvailable(data.version)
      }
    },
    [queryClient]
  )

  const handleCoreEventRef = useRef(handleCoreEvent)
  useEffect(() => {
    handleCoreEventRef.current = handleCoreEvent
  }, [handleCoreEvent])

  useEffect(() => {
    const unsubscribeStatus = window.grazing.onStreamStatus((next) => {
      setStream(next)
      if (next.state === 'connected') {
        if (statusRef.current === 'disconnected' && !bootPromiseRef.current) {
          void bootRef.current()
        } else if (
          statusRef.current === 'connected' &&
          Date.now() - lastBootAtRef.current > 900 &&
          !bootPromiseRef.current
        ) {
          void bootRef.current()
        }
      } else if (next.state === 'disconnected') {
        if (statusRef.current === 'connected') {
          statusRef.current = 'disconnected'
          setStatus('disconnected')
          setInfo(null)
          queryClient.removeQueries({ queryKey: ['core'] })
        }
        void refreshDiagnostics(next.error)
      }
    })
    const unsubscribeEvents = window.grazing.onCoreEvent((event) => handleCoreEventRef.current(event))
    void window.grazing.call('streamStatus').then((result) => {
      if (result.ok) setStream(result.data)
    })
    return () => {
      unsubscribeStatus()
      unsubscribeEvents()
    }
  }, [queryClient, refreshDiagnostics])

  const refreshAll = useCallback(async () => {
    if (statusRef.current !== 'connected') return
    await queryClient.invalidateQueries({ queryKey: ['core'] })
  }, [queryClient])

  const retryNow = useCallback(async () => {
    setBusyAction(true)
    setEnsureError(null)
    try {
      await bootRef.current()
    } finally {
      setBusyAction(false)
    }
  }, [])

  const ensureCoreAndRetry = useCallback(async () => {
    setBusyAction(true)
    setEnsureError(null)
    try {
      const result = await callCore('ensureCore')
      if (result.ok) {
        await bootRef.current()
      } else {
        setEnsureError(result.error)
        await refreshDiagnostics(result.error)
      }
    } catch (error) {
      setEnsureError(errorParts(error))
      await refreshDiagnostics(error)
    } finally {
      setBusyAction(false)
    }
  }, [refreshDiagnostics])

  const value = useMemo<CoreContextValue>(
    () => ({
      status,
      info,
      stream,
      diagnostics,
      lastError,
      localAttempt,
      lastResponseAt,
      restart,
      updateAvailable,
      busyAction,
      ensureError,
      refreshAll,
      retryNow,
      ensureCoreAndRetry
    }),
    [
      status,
      info,
      stream,
      diagnostics,
      lastError,
      localAttempt,
      lastResponseAt,
      restart,
      updateAvailable,
      busyAction,
      ensureError,
      refreshAll,
      retryNow,
      ensureCoreAndRetry
    ]
  )

  return <CoreContext.Provider value={value}>{children}</CoreContext.Provider>
}
