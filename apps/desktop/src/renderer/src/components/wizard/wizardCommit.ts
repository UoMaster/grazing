import type { QueryClient } from '@tanstack/react-query'
import type { TFunction } from 'i18next'
import type { BuildPreview } from '@shared/types'
import { callCore, errorParts } from '../../lib/api'
import { queryKeys } from '../../lib/queryFns'
import type { WizardMode } from './wizardTypes'

interface WizardNav {
  closeWizard: () => void
  openWorkspace: (id: string, tab?: 'overview') => void
  navigateOverview: () => void
  setAttachWorkspaceId: (id: string | null) => void
}

interface WizardToast {
  toast: (input: { kind: 'success' | 'error'; title: string; description?: string }) => number
}

export async function finalizeWizardJob(input: {
  exec: { jobId: string; preview: BuildPreview; attachAfter: boolean }
  mode: WizardMode
  nav: WizardNav
  toast: WizardToast
  queryClient: QueryClient
  t: TFunction
}): Promise<void> {
  const { exec, mode: runMode, nav, toast, queryClient, t } = input
  const info = exec.preview
  const doAttach = exec.attachAfter
  try {
    const fresh = await callCore('snapshot')
    queryClient.setQueryData(queryKeys.snapshot, fresh)
    void queryClient.invalidateQueries({ queryKey: ['core', 'usage'] })
    void queryClient.invalidateQueries({ queryKey: ['core', 'status'] })
    void queryClient.invalidateQueries({ queryKey: ['core', 'jobs'] })
    const target = fresh.workspaces.find((workspace) => workspace.reference === info.workspace) ?? fresh.workspaces.find((workspace) => workspace.name === info.branch)
    toast.toast({
      kind: 'success',
      title:
        runMode === 'create'
          ? t('wizard.createSuccess', { reference: info.workspace })
          : t('wizard.addSuccess', { n: info.projects.length, reference: info.workspace })
    })
    nav.closeWizard()
    if (target) {
      nav.openWorkspace(target.id, 'overview')
      if (runMode === 'create' && doAttach) {
        window.setTimeout(() => nav.setAttachWorkspaceId(target.id), 120)
      }
    } else {
      nav.navigateOverview()
    }
  } catch (error) {
    const parts = errorParts(error)
    toast.toast({ kind: 'error', title: t('refreshFailed'), description: `${parts.code} · ${parts.message}` })
    nav.closeWizard()
    nav.navigateOverview()
  }
}
