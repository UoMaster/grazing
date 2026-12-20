import type { TFunction } from 'i18next'

export interface PaletteMetaContext {
  workspaces: number
  diffHunkCount: number
  diffFiles: number
}

export function paletteGroupLabel(t: TFunction, group: string, currentWorkspaceTitle: string | null): string {
  if (group === 'workspaces') return t('palette.groupWorkspaces')
  if (group === 'current') return t('palette.groupCurrent', { name: currentWorkspaceTitle ?? '' })
  if (group === 'global') return t('palette.groupGlobal')
  if (group === 'hunks') return t('palette.groupHunks')
  if (group === 'files') return t('palette.groupFiles')
  return t('palette.groupFileActions')
}

export function paletteGroupMeta(t: TFunction, group: string, ctx: PaletteMetaContext): string {
  if (group === 'workspaces') return t('palette.groupWorkspacesMeta', { n: ctx.workspaces })
  if (group === 'current') return t('palette.groupCurrentMeta', { n: 6 })
  if (group === 'global') return t('palette.groupGlobalMeta', { n: 4 })
  if (group === 'hunks') return t('palette.groupHunksMeta', { n: ctx.diffHunkCount })
  if (group === 'files') return t('palette.groupFilesMeta', { n: ctx.diffFiles })
  return t('palette.groupFileActionsMeta', { n: 6 })
}
