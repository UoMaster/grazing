import type { WorkspaceDetails } from '@shared/types'

export interface WorkspaceGroup {
  key: string
  label: string | null
  items: WorkspaceDetails[]
}

export function groupWorkspaces(workspaces: WorkspaceDetails[]): WorkspaceGroup[] {
  const groups: WorkspaceGroup[] = []
  const index = new Map<string, WorkspaceGroup>()
  for (const workspace of workspaces) {
    const key = workspace.group ?? ''
    let group = index.get(key)
    if (!group) {
      group = { key, label: workspace.group, items: [] }
      index.set(key, group)
      groups.push(group)
    }
    group.items.push(workspace)
  }
  return groups
}

export function flattenGroups(groups: WorkspaceGroup[]): WorkspaceDetails[] {
  const list: WorkspaceDetails[] = []
  for (const group of groups) list.push(...group.items)
  return list
}

export function orderedWorkspaces(workspaces: WorkspaceDetails[]): WorkspaceDetails[] {
  return flattenGroups(groupWorkspaces(workspaces))
}

export function workspaceTitle(workspace: WorkspaceDetails): string {
  const intent = workspace.intent?.trim()
  return intent && intent.length > 0 ? intent : workspace.name
}

export function workspaceChangeTotal(changes: number): 'clean' | 'dirty' {
  return changes > 0 ? 'dirty' : 'clean'
}
