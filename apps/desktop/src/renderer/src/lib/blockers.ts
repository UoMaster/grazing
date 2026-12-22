import type { RemovalPlan, RemovalProject } from '@shared/types'
import type { TFunction } from 'i18next'
import type { TranslateFn } from './format'

export interface RemovalOptions {
  keepBranches: boolean
  force: boolean
  forceBranch: boolean
}

export interface Blocker {
  code: 'uncommitted' | 'source_missing' | 'branch_in_use' | 'unpushed' | 'unmerged' | 'unmerged_unknown'
  project: string
  message: string
}

function projectBlockers(plan: RemovalPlan, project: RemovalProject, options: RemovalOptions, t: TranslateFn): Blocker[] {
  const blockers: Blocker[] = []
  if (project.present && project.changes > 0 && !options.force) {
    blockers.push({
      code: 'uncommitted',
      project: project.name,
      message: t('remove.blocker.uncommitted', { project: project.name, count: project.changes })
    })
  }
  if (options.keepBranches) return blockers
  if (project.source_missing) {
    blockers.push({
      code: 'source_missing',
      project: project.name,
      message: t('remove.blocker.sourceMissing', { branch: plan.branch, project: project.name, source: project.source })
    })
    return blockers
  }
  if (project.branch_in_use) {
    blockers.push({
      code: 'branch_in_use',
      project: project.name,
      message: t('remove.blocker.branchInUse', { branch: plan.branch, path: project.branch_in_use })
    })
  }
  if (!project.delete_branch || options.forceBranch) return blockers
  if (project.unpushed > 0) {
    blockers.push({
      code: 'unpushed',
      project: project.name,
      message: t('remove.blocker.unpushed', { project: project.name, count: project.unpushed, branch: plan.branch })
    })
  }
  if (project.unmerged === null || project.unmerged === undefined) {
    blockers.push({
      code: 'unmerged_unknown',
      project: project.name,
      message: t('remove.blocker.unmergedUnknown', { project: project.name, branch: plan.branch })
    })
  } else if (project.unmerged > 0) {
    blockers.push({
      code: 'unmerged',
      project: project.name,
      message: t('remove.blocker.unmerged', {
        project: project.name,
        count: project.unmerged,
        base: project.base ?? '—'
      })
    })
  }
  return blockers
}

export function computeBlockers(plan: RemovalPlan, options: RemovalOptions, t: TranslateFn): Blocker[] {
  const blockers: Blocker[] = []
  for (const project of plan.projects) {
    blockers.push(...projectBlockers(plan, project, options, t))
  }
  return blockers
}

export function dirtyProjects(plan: RemovalPlan): RemovalProject[] {
  return plan.projects.filter((project) => project.present && project.changes > 0)
}

export function projectsNeedingForceBranch(plan: RemovalPlan): RemovalProject[] {
  return plan.projects.filter(
    (project) => project.delete_branch !== null && (project.unpushed > 0 || project.unmerged !== 0)
  )
}

export function deletedBranchCount(plan: RemovalPlan, options: RemovalOptions): number {
  if (options.keepBranches) return 0
  return plan.projects.filter((project) => project.delete_branch !== null).length
}

export function presentWorktreeCount(plan: RemovalPlan): number {
  return plan.projects.filter((project) => project.present).length
}

export function defaultKeepBranches(plan: RemovalPlan | null | undefined): boolean {
  return Boolean(plan && !plan.present)
}

export function resolveKeepBranches(plan: RemovalPlan | null | undefined, choice: boolean | null): boolean {
  return choice ?? defaultKeepBranches(plan)
}

export function blockerCodesKey(plan: RemovalPlan, options: RemovalOptions): string {
  return computeBlockers(plan, options, ((key: string) => key) as unknown as TFunction)
    .map((blocker) => `${blocker.code}:${blocker.project}`)
    .join('|')
}
