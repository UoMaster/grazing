import type { StatusOutput, Usage, WorkspaceDetails } from '@shared/types'

export type OverviewFilter = 'all' | 'dirty' | 'clean'
export type OverviewSort = 'default' | 'updated' | 'changes' | 'behind'

export interface StatusEntry {
  data?: StatusOutput
  isPending: boolean
  isFetching: boolean
  isError: boolean
  dataUpdatedAt: number
}

export function isWorkspaceDirty(workspace: WorkspaceDetails, status?: StatusOutput): boolean {
  if (status) {
    return status.summary.dirty > 0 || status.summary.conflicts > 0 || status.summary.unpushed > 0
  }
  return workspace.projects.some((project) => project.changes > 0)
}

export function filterWorkspaces(
  workspaces: WorkspaceDetails[],
  statuses: Map<string, StatusEntry>,
  filter: OverviewFilter
): WorkspaceDetails[] {
  if (filter === 'all') return workspaces
  return workspaces.filter((workspace) => {
    const dirty = isWorkspaceDirty(workspace, statuses.get(workspace.id)?.data)
    return filter === 'dirty' ? dirty : !dirty
  })
}

export function sortWorkspaces(
  workspaces: WorkspaceDetails[],
  statuses: Map<string, StatusEntry>,
  sort: OverviewSort
): WorkspaceDetails[] {
  if (sort === 'default') return workspaces
  const indexed = workspaces.map((workspace, index) => ({ workspace, index }))
  const metric = (workspace: WorkspaceDetails): number => {
    const status = statuses.get(workspace.id)?.data
    if (sort === 'updated') return workspace.updated_at
    if (sort === 'changes') {
      return status ? status.summary.dirty : workspace.projects.reduce((sum, project) => sum + project.changes, 0)
    }
    return status ? status.summary.behind : 0
  }
  indexed.sort((a, b) => {
    const diff = metric(b.workspace) - metric(a.workspace)
    if (diff !== 0) return diff
    return a.index - b.index
  })
  return indexed.map((entry) => entry.workspace)
}

export interface OverviewMetrics {
  workspaces: number
  projects: number
  changedFiles: number | null
  behind: number | null
  unpushed: number | null
  conflicts: number | null
  diskBytes: number | null
}

export function computeMetrics(
  workspaces: WorkspaceDetails[],
  statuses: Map<string, StatusEntry>,
  usage: Usage | undefined
): { metrics: OverviewMetrics; statusesComplete: boolean; anyPending: boolean; anyError: boolean } {
  let changedFiles: number | null = 0
  let behind: number | null = 0
  let unpushed: number | null = 0
  let conflicts: number | null = 0
  let anyPending = false
  let anyError = false
  let complete = true
  for (const workspace of workspaces) {
    const entry = statuses.get(workspace.id)
    if (!entry || entry.isPending) {
      anyPending = true
      complete = false
      changedFiles = null
      behind = null
      unpushed = null
      conflicts = null
      continue
    }
    if (entry.isError || !entry.data) {
      anyError = true
      complete = false
      changedFiles = null
      behind = null
      unpushed = null
      conflicts = null
      continue
    }
    if (changedFiles !== null) changedFiles += entry.data.summary.dirty
    if (behind !== null) behind += entry.data.summary.behind
    if (unpushed !== null) unpushed += entry.data.summary.unpushed
    if (conflicts !== null) conflicts += entry.data.summary.conflicts
  }
  return {
    metrics: {
      workspaces: workspaces.length,
      projects: workspaces.reduce((sum, workspace) => sum + workspace.projects.length, 0),
      changedFiles,
      behind,
      unpushed,
      conflicts,
      diskBytes: usage ? usage.disk.total : null
    },
    statusesComplete: complete,
    anyPending,
    anyError
  }
}

export function latestStatusUpdate(statuses: Map<string, StatusEntry>): number {
  let latest = 0
  for (const entry of statuses.values()) {
    if (entry.dataUpdatedAt > latest) latest = entry.dataUpdatedAt
  }
  return latest
}
