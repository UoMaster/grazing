import { useCallback } from 'react'
import { useMutation, useQueries, useQuery, useQueryClient, type QueryClient } from '@tanstack/react-query'
import type { DiffMode, JobRequest, JobSnapshot } from '@shared/types'
import { callCore } from '../lib/api'
import { patchTooLargeMessage, queryKeys, statusQueryFn, loadParsedPatch, type PatchQueryResult } from '../lib/queryFns'
import { useConnected } from './coreContext'
import { useActivityStore } from './activity'

export function useSnapshotQuery() {
  const connected = useConnected()
  return useQuery({ queryKey: queryKeys.snapshot, queryFn: () => callCore('snapshot'), enabled: connected })
}

export function useUsageQuery() {
  const connected = useConnected()
  return useQuery({ queryKey: queryKeys.usage, queryFn: () => callCore('usage'), enabled: connected })
}

export function useSettingsQuery() {
  const connected = useConnected()
  return useQuery({ queryKey: queryKeys.settings, queryFn: () => callCore('settings'), enabled: connected })
}

export function useAgentToolsQuery() {
  const connected = useConnected()
  return useQuery({ queryKey: queryKeys.agentTools, queryFn: () => callCore('agentTools'), enabled: connected })
}

export function useJobsQuery() {
  const connected = useConnected()
  return useQuery({ queryKey: queryKeys.jobs, queryFn: () => callCore('jobs'), enabled: connected, staleTime: 0 })
}

export function useUpdateStatusQuery() {
  const connected = useConnected()
  return useQuery({ queryKey: queryKeys.updateStatus, queryFn: () => callCore('updateStatus'), enabled: connected, staleTime: 60000 })
}

export function useStatusQueries(ids: string[]) {
  const connected = useConnected()
  return useQueries({
    queries: ids.map((id) => ({
      queryKey: queryKeys.status(id),
      queryFn: statusQueryFn(id),
      enabled: connected
    }))
  })
}

export function useDiffFilesQuery(id: string, mode: DiffMode, enabled = true) {
  const connected = useConnected()
  return useQuery({
    queryKey: queryKeys.diffFiles(id, mode),
    queryFn: () => callCore('diffFiles', { id, mode }),
    enabled: connected && enabled
  })
}

export function usePatchQuery(
  params: { id: string; project: string; path: string; mode: DiffMode; oldPath?: string | null } | null,
  enabled = true
) {
  return useQuery<PatchQueryResult>({
    queryKey: params
      ? queryKeys.patch(params.id, params.project, params.path, params.mode, params.oldPath ?? null)
      : ['core', 'patch', 'idle'],
    queryFn: ({ signal }) =>
      loadParsedPatch(
        params as { id: string; project: string; path: string; mode: DiffMode; oldPath?: string | null },
        signal
      ),
    enabled: enabled && params !== null,
    gcTime: 20000,
    staleTime: 15000,
    retry: false
  })
}

export function useRemovalPlanQuery(id: string, enabled = true) {
  const connected = useConnected()
  return useQuery({
    queryKey: queryKeys.removalPlan(id),
    queryFn: () => callCore('removalPlan', { id }),
    enabled: connected && enabled,
    staleTime: 0,
    refetchOnWindowFocus: true
  })
}

export function useJobQuery(jobId: string | null, enabled = true) {
  const connected = useConnected()
  return useQuery({
    queryKey: jobId ? queryKeys.job(jobId) : ['core', 'job', 'idle'],
    queryFn: () => callCore('job', { id: jobId as string }),
    enabled: connected && enabled && jobId !== null,
    retry: false,
    refetchInterval: (query) => {
      const data = query.state.data as JobSnapshot | undefined
      return data && (data.status === 'queued' || data.status === 'running') ? 900 : false
    }
  })
}

export function useJobLogQuery(jobId: string | null, enabled: boolean, active: boolean) {
  const connected = useConnected()
  return useQuery({
    queryKey: jobId ? queryKeys.jobLog(jobId) : ['core', 'jobLog', 'idle'],
    queryFn: () => callCore('jobLog', { id: jobId as string }),
    enabled: connected && enabled && jobId !== null,
    retry: false,
    refetchInterval: active ? 800 : false
  })
}

export async function fetchFreshRemovalPlan(queryClient: QueryClient, id: string) {
  return queryClient.fetchQuery({
    queryKey: queryKeys.removalPlan(id),
    queryFn: () => callCore('removalPlan', { id }),
    staleTime: 0
  })
}

export function useFetchRemotes() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: (id: string) => callCore('workspaceStatus', { id, fetch: true }),
    onSuccess: (data, id) => {
      queryClient.setQueryData(queryKeys.status(id), data)
      void queryClient.invalidateQueries({ queryKey: ['core', 'snapshot'] })
      void queryClient.invalidateQueries({ queryKey: ['core', 'usage'] })
      void queryClient.invalidateQueries({ queryKey: ['core', 'diffFiles', id] })
      void queryClient.invalidateQueries({ queryKey: ['core', 'patch', id] })
    }
  })
}

export function useUpdateLanguage() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: (language: 'en' | 'zh-CN') => callCore('updateSettings', { language }),
    onSuccess: (data) => {
      queryClient.setQueryData(queryKeys.settings, data)
    }
  })
}

export function useCreateJob() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: (request: JobRequest) => callCore('createJob', request),
    onSuccess: (job) => {
      useActivityStore.getState().upsertJobs([job])
      void queryClient.invalidateQueries({ queryKey: ['core', 'jobs'] })
      void queryClient.invalidateQueries({ queryKey: jsonKey(['core', 'job', job.id]) })
    }
  })
}

function jsonKey(parts: unknown[]): string[] {
  return parts.map((part) => String(part))
}

export function useCancelJob() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: (id: string) => callCore('cancelJob', { id }),
    onSuccess: (job) => {
      useActivityStore.getState().upsertJobs([job])
      queryClient.setQueryData(queryKeys.job(job.id), job)
      void queryClient.invalidateQueries({ queryKey: ['core', 'jobs'] })
      void queryClient.invalidateQueries({ queryKey: ['core', 'jobLog', job.id] })
    }
  })
}

export function useWorkspaceRemovalCleanup() {
  const queryClient = useQueryClient()
  return useCallback(
    (workspaceId: string) => {
      queryClient.removeQueries({ queryKey: queryKeys.status(workspaceId) })
      queryClient.removeQueries({ queryKey: ['core', 'diffFiles', workspaceId] })
      queryClient.removeQueries({ queryKey: ['core', 'patch', workspaceId] })
      queryClient.removeQueries({ queryKey: queryKeys.removalPlan(workspaceId) })
      void queryClient.invalidateQueries({ queryKey: ['core', 'snapshot'] })
      void queryClient.invalidateQueries({ queryKey: ['core', 'usage'] })
      void queryClient.invalidateQueries({ queryKey: ['core', 'jobs'] })
    },
    [queryClient]
  )
}

export { patchTooLargeMessage }
