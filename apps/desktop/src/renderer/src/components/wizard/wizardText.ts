import type { TFunction } from 'i18next'
import type { BuildPreview } from '@shared/types'
import type { WizardError, WizardMode, WizardStepId } from './wizardTypes'

export function wizardStepSubtitle(
  t: TFunction,
  input: {
    stepId: WizardStepId
    mode: WizardMode
    addReference: string
    selectedCount: number
    previewGroup: string
    previewReference: string
    exec: boolean
  }
): string {
  const { stepId, mode, addReference, selectedCount, previewGroup, previewReference, exec } = input
  if (stepId === 'projects') return mode === 'create' ? t('wizard.scanDesc') : t('wizard.scanForAddDesc', { reference: addReference })
  if (stepId === 'intent') return t('wizard.intentDesc')
  if (stepId === 'bases') return t('wizard.basesDesc')
  if (exec) return t(mode === 'create' ? 'wizard.execTitleCreate' : 'wizard.execTitleAdd')
  if (mode === 'create') return t('wizard.previewDescCreate', { group: previewGroup, n: selectedCount })
  return t('wizard.previewDescAdd', { workspace: addReference || previewReference, n: selectedCount })
}

export function wizardRailSubtitle(
  t: TFunction,
  id: WizardStepId,
  input: { mode: WizardMode; selectedCount: number; trimmedName: string }
): string {
  if (id === 'projects') return t('wizard.stepProjectsSub', { n: input.selectedCount })
  if (id === 'intent') return input.trimmedName ? t('wizard.stepIntentSub', { name: input.trimmedName }) : t('wizard.stepIntentEmpty')
  if (id === 'bases') return t('wizard.stepBasesSub', { n: input.selectedCount })
  return t(input.mode === 'create' ? 'wizard.stepPreviewSub' : 'wizard.stepPreviewSubAdd')
}

export function wizardPrimaryLabel(t: TFunction, input: { stepId: WizardStepId; mode: WizardMode; selectedCount: number; exec: boolean }): string {
  if (input.stepId === 'preview' && !input.exec) {
    if (input.selectedCount === 1) return t(input.mode === 'create' ? 'wizard.createButtonOne' : 'wizard.addButtonOne')
    return t(input.mode === 'create' ? 'wizard.createButton' : 'wizard.addButton', { n: input.selectedCount })
  }
  return t('wizard.next')
}

export function wizardHintLabel(t: TFunction, input: { stepId: WizardStepId; mode: WizardMode }): string {
  return input.stepId === 'preview' ? t(input.mode === 'create' ? 'wizard.hintCreate' : 'wizard.hintAdd') : t('wizard.hintNext')
}

export function wizardPrimaryReason(
  t: TFunction,
  input: {
    exec: boolean
    stepId: WizardStepId
    mode: WizardMode
    scanning: boolean
    staleDirectory: boolean
    scannedDirectory: string | null
    selectedCount: number
    scanReady: boolean
    nameError: string | null
    branchesLoading: boolean
    branchesError: WizardError | null
    missingBaseName: string | null
    basesReady: boolean
    previewLoading: boolean
    previewError: WizardError | null
    preview: BuildPreview | null
    submitting: boolean
  }
): string | null {
  if (input.exec) return null
  if (input.stepId === 'projects') {
    if (input.scanning) return t('wizard.scanning')
    if (input.staleDirectory) return t('wizard.directoryChanged')
    if (input.scannedDirectory === null) return t('wizard.scanRequired')
    if (input.selectedCount === 0) return t('wizard.projectsRequired')
    return input.scanReady ? null : t('wizard.projectsRequired')
  }
  if (input.stepId === 'intent') return input.nameError
  if (input.stepId === 'bases') {
    if (input.branchesLoading) return t('wizard.basesLoading')
    if (input.branchesError) return `${input.branchesError.code} · ${input.branchesError.message}`
    if (input.missingBaseName) return t('wizard.baseMissing', { project: input.missingBaseName })
    return input.basesReady ? null : t('wizard.basesLoading')
  }
  if (input.previewLoading) return t('wizard.previewLoading')
  if (input.previewError) return `${input.previewError.code} · ${input.previewError.message}`
  if (!input.preview) return t('wizard.previewStaleReason')
  if (input.preview.conflicts.length > 0) return input.mode === 'create' ? t('wizard.createBlockedReason') : t('wizard.addBlockedReason')
  if (input.submitting) return t('wizard.revalidating')
  return null
}

export function wizardNameError(t: TFunction, input: { trimmedName: string; valid: boolean; taken: boolean }): string | null {
  if (input.trimmedName.length === 0) return t('wizard.nameRequired')
  if (!input.valid) return t('wizard.nameInvalid')
  if (input.taken) return t('wizard.nameTaken')
  return null
}
