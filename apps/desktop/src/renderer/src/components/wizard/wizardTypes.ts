import type { ScanProject } from '@shared/types'

export type WizardMode = 'create' | 'add'
export type WizardStepId = 'projects' | 'intent' | 'bases' | 'preview'

export interface WizardStepDef {
  id: WizardStepId
  titleKey: string
}

export interface WizardError {
  code: string
  message: string
}

export type SelectedProject = ScanProject

export const CREATE_STEPS: WizardStepDef[] = [
  { id: 'projects', titleKey: 'wizard.stepProjects' },
  { id: 'intent', titleKey: 'wizard.stepIntent' },
  { id: 'bases', titleKey: 'wizard.stepBases' },
  { id: 'preview', titleKey: 'wizard.stepPreview' }
]

export const ADD_STEPS: WizardStepDef[] = [
  { id: 'projects', titleKey: 'wizard.stepProjects' },
  { id: 'bases', titleKey: 'wizard.stepBases' },
  { id: 'preview', titleKey: 'wizard.stepPreview' }
]
