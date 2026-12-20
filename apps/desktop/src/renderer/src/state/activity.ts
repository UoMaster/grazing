import { create } from 'zustand'
import type { JobSnapshot, JobStatus, WorkspaceDetails } from '@shared/types'

export type ActivityJobStatus = JobStatus | 'interrupted'

export interface ActivityJob extends Omit<JobSnapshot, 'status'> {
  status: ActivityJobStatus
  interrupted_at?: number
}

export interface AttachRecord {
  id: string
  workspaceRef: string
  workspaceId: string | null
  path: string
  tool: string
  name: string
  attachmentId: string | null
  at: number
}

interface ActivityState {
  jobs: Record<string, ActivityJob>
  attaches: AttachRecord[]
  upsertJobs: (jobs: JobSnapshot[]) => void
  markInterrupted: (at: number) => string[]
  addAttach: (record: Omit<AttachRecord, 'id'>) => AttachRecord
}

let attachSequence = 1

export const useActivityStore = create<ActivityState>((set) => ({
  jobs: {},
  attaches: [],
  upsertJobs: (incoming) => {
    if (incoming.length === 0) return
    set((state) => {
      const next = { ...state.jobs }
      for (const job of incoming) {
        const previous = next[job.id]
        next[job.id] = {
          ...job,
          ...(previous?.status === 'interrupted' && (job.status === 'queued' || job.status === 'running')
            ? { status: 'interrupted' as const, interrupted_at: previous.interrupted_at }
            : {})
        }
      }
      return { jobs: next }
    })
  },
  markInterrupted: (at) => {
    const affected: string[] = []
    set((state) => {
      const next = { ...state.jobs }
      for (const [id, job] of Object.entries(next)) {
        if (job.status === 'queued' || job.status === 'running') {
          next[id] = {
            ...job,
            status: 'interrupted',
            interrupted_at: at,
            finished_at: at,
            error: 'core_restarted'
          }
          affected.push(id)
        }
      }
      return { jobs: next }
    })
    return affected
  },
  addAttach: (record) => {
    const entry: AttachRecord = { ...record, id: `attach-${record.at}-${attachSequence++}` }
    set((state) => ({ attaches: [entry, ...state.attaches].slice(0, 100) }))
    return entry
  }
}))

export function jobsForWorkspace(workspace: WorkspaceDetails): ActivityJob[] {
  const jobs = useActivityStore.getState().jobs
  const matches = Object.values(jobs).filter(
    (job) =>
      job.workspace !== null &&
      (job.workspace === workspace.reference ||
        job.workspace === workspace.id ||
        job.workspace === workspace.name ||
        job.workspace === workspace.path)
  )
  return matches.sort((a, b) => b.started_at - a.started_at)
}

export function attachesForWorkspace(workspace: WorkspaceDetails): AttachRecord[] {
  return useActivityStore
    .getState()
    .attaches.filter(
      (record) =>
        record.workspaceRef === workspace.reference ||
        record.workspaceId === workspace.id ||
        record.path === workspace.path
    )
    .sort((a, b) => b.at - a.at)
}

export function useWorkspaceActivity(workspace: WorkspaceDetails): { jobs: ActivityJob[]; attaches: AttachRecord[] } {
  const jobsMap = useActivityStore((state) => state.jobs)
  const attaches = useActivityStore((state) => state.attaches)
  const jobs = Object.values(jobsMap)
    .filter(
      (job) =>
        job.workspace !== null &&
        (job.workspace === workspace.reference ||
          job.workspace === workspace.id ||
          job.workspace === workspace.name ||
          job.workspace === workspace.path)
    )
    .sort((a, b) => b.started_at - a.started_at)
  const matchingAttaches = attaches
    .filter(
      (record) =>
        record.workspaceRef === workspace.reference ||
        record.workspaceId === workspace.id ||
        record.path === workspace.path
    )
    .sort((a, b) => b.at - a.at)
  return { jobs, attaches: matchingAttaches }
}
