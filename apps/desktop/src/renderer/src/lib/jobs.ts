import type { BuildPreviewRequest, JobRequest, RemovalPlan, WorkspaceDetails } from '@shared/types'
import type { RemovalOptions } from './blockers'

export function buildCreateArgs(directory: string, name: string, intent: string, projects: { name: string; base: string }[]): string[] {
  const args = ['create', name, '--dir', directory, '--yes', '--no-copy']
  const trimmed = intent.trim()
  if (trimmed.length > 0) args.push('--intent', trimmed)
  for (const project of projects) {
    args.push('--project', project.name, '--base', `${project.name}=${project.base}`)
  }
  return args
}

export function buildAddArgs(workspaceReference: string, directory: string, projects: { name: string; base: string }[]): string[] {
  const args = ['add', '--workspace', workspaceReference, '--dir', directory, '--yes']
  for (const project of projects) {
    args.push('--project', project.name, '--base', `${project.name}=${project.base}`)
  }
  return args
}

export function buildRemoveArgs(plan: RemovalPlan, options: RemovalOptions): string[] {
  const args = ['ws', 'rm', plan.workspace, '--yes']
  if (options.keepBranches) args.push('--keep-branches')
  if (options.force) args.push('--force')
  if (options.forceBranch && !options.keepBranches) args.push('--force-branch')
  return args
}

export function createJobRequest(workspaceReference: string, args: string[], clientId: number): JobRequest {
  return {
    workspace: workspaceReference,
    title: jobTitle(args, workspaceReference),
    client_id: clientId,
    args
  }
}

function jobTitle(args: string[], workspaceReference: string): string {
  const command = args[0]
  if (command === 'create') return `Create ${workspaceReference}`
  if (command === 'add') return `Add projects to ${workspaceReference}`
  if (command === 'ws' && args[1] === 'rm') return `Remove ${workspaceReference}`
  return args.join(' ')
}

export function buildPreviewRequestForCreate(
  directory: string,
  name: string,
  intent: string,
  projects: { name: string; base: string }[]
): BuildPreviewRequest {
  const trimmed = intent.trim()
  return {
    mode: 'create',
    directory,
    workspace: null,
    name,
    intent: trimmed.length > 0 ? trimmed : null,
    projects
  }
}

export function buildPreviewRequestForAdd(
  workspaceReference: string,
  directory: string,
  projects: { name: string; base: string }[]
): BuildPreviewRequest {
  return {
    mode: 'add',
    directory,
    workspace: workspaceReference,
    name: null,
    intent: null,
    projects
  }
}

export function createSummary(workspace: WorkspaceDetails | undefined, reference: string, intent: string | null): {
  name: string
  group: string
  reference: string
  intent: string | null
} {
  const [groupPart, ...rest] = reference.split('/')
  const name = workspace?.name ?? rest.join('/') ?? reference
  const group = workspace?.group ?? groupPart ?? ''
  return { name, group: group || '—', reference, intent: intent ?? workspace?.intent ?? null }
}

export function isValidBranchName(name: string): boolean {
  if (name.length === 0 || name.length > 200) return false
  if (name.startsWith('-') || name.startsWith('/') || name.endsWith('/') || name.endsWith('.')) return false
  if (name.startsWith('.') || name.endsWith('.lock')) return false
  if (name.includes('..') || name.includes('//') || name.includes('@{')) return false
  if (name === '@') return false
  if (/[\s~^:?*[\\\x00-\x1f\x7f]/.test(name)) return false
  if (name.split('/').some((part) => part.length === 0 || part.startsWith('.') || part.endsWith('.lock'))) return false
  return true
}
