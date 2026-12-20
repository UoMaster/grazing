import * as Select from '@radix-ui/react-select'
import { Check, ChevronDown } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import type { ScanProject } from '@shared/types'
import type { WizardError } from './wizardTypes'
import { Button, Spinner } from '../ui'

interface StepBasesProps {
  projects: ScanProject[]
  branches: Record<string, string[]> | undefined
  loading: boolean
  error: WizardError | null
  onRetry: () => void
  bases: Record<string, string>
  onBaseChange: (project: string, base: string) => void
}

export function StepBases(props: StepBasesProps): React.JSX.Element {
  const { t } = useTranslation()
  const { projects, branches, bases } = props

  if (props.loading) {
    return (
      <div className="wiz-section">
        <div className="bases-list" aria-label={t('wizard.basesLoading')}>
          {projects.map((project) => (
            <div key={project.name} className="base-row">
              <span className="base-project">{project.name}</span>
              <span className="skeleton skeleton-line" style={{ width: 160 }} />
              <span className="skeleton skeleton-line" style={{ width: 132, height: 28, marginLeft: 'auto' }} />
            </div>
          ))}
        </div>
        <div className="wiz-note" role="status" style={{ display: 'flex', alignItems: 'center', gap: 6 }}>
          <Spinner /> {t('wizard.basesLoading')}
        </div>
      </div>
    )
  }
  if (props.error) {
    return (
      <div className="wiz-section">
        <div className="error-box" role="alert">
          <div className="msg">
            <span className="code">{props.error.code}</span> · {props.error.message}
          </div>
          <Button size="sm" variant="secondary" onClick={props.onRetry}>{t('wizard.basesRetry')}</Button>
        </div>
      </div>
    )
  }

  return (
    <div className="wiz-section">
      <div className="bases-list" role="list">
        {projects.map((project) => {
          const list = branches?.[project.name] ?? []
          const value = list.includes(bases[project.name] ?? '') ? bases[project.name] : ''
          return (
            <div key={project.name} className="base-row" role="listitem">
              <div>
                <div className="base-project">{project.name}</div>
                <div className="base-current">{project.branch ? t('wizard.projectBranch', { branch: project.branch }) : t('wizard.projectBranchNone')}</div>
              </div>
              <div className="base-current">
                {project.changes > 0 ? t('wizard.projectChanges', { count: project.changes }) : t('overview.clean')}
              </div>
              <Select.Root value={value} onValueChange={(next) => props.onBaseChange(project.name, next)} disabled={list.length === 0}>
                <Select.Trigger className="select-trigger" aria-label={t('wizard.baseSelectLabel', { project: project.name })}>
                  <Select.Value placeholder={t('wizard.basePlaceholder')} />
                  <Select.Icon><ChevronDown size={12} aria-hidden="true" /></Select.Icon>
                </Select.Trigger>
                <Select.Portal>
                  <Select.Content className="select-content" position="popper" sideOffset={4}>
                    <Select.Viewport className="select-viewport">
                      {list.map((branch) => (
                        <Select.Item key={branch} value={branch} className="select-item">
                          <Select.ItemText>{branch}</Select.ItemText>
                          <Select.ItemIndicator className="si-check"><Check size={12} aria-hidden="true" /></Select.ItemIndicator>
                        </Select.Item>
                      ))}
                    </Select.Viewport>
                  </Select.Content>
                </Select.Portal>
              </Select.Root>
            </div>
          )
        })}
      </div>
      {projects.some((project) => (branches?.[project.name] ?? []).length === 0) ? (
        <div className="field-error" role="status">{t('wizard.basesNoBranches')}</div>
      ) : null}
    </div>
  )
}
