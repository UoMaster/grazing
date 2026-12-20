import { Check, Search } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import type { ScanProject } from '@shared/types'
import type { WizardError } from './wizardTypes'
import { Button, ErrorBanner, Spinner } from '../ui'

interface StepProjectsProps {
  mode: 'create' | 'add'
  workspaceReference?: string
  directory: string
  onDirectoryChange: (value: string) => void
  onScan: () => void
  scanning: boolean
  scanError: WizardError | null
  projects: ScanProject[]
  scannedDirectory: string | null
  selected: string[]
  onToggle: (name: string) => void
  onSelectAll: () => void
  onClearAll: () => void
  existingProjects: string[]
  directoryRef?: React.RefObject<HTMLInputElement | null>
}

export function StepProjects(props: StepProjectsProps): React.JSX.Element {
  const { t } = useTranslation()
  const { directory, scannedDirectory, projects, selected, existingProjects } = props
  const scanned = scannedDirectory !== null && projects.length > 0
  const stale = scannedDirectory !== null && directory.trim() !== scannedDirectory
  const availableNew = projects.filter((project) => !existingProjects.includes(project.name))

  return (
    <div className="wiz-section">
      {props.mode === 'add' && props.workspaceReference ? (
        <div className="wiz-note">{t('wizard.addWorkspaceContext', { reference: props.workspaceReference })}</div>
      ) : null}
      <label className="field-label" htmlFor="wizard-directory">{t('wizard.directoryLabel')}</label>
      <div className="wiz-row">
        <input
          id="wizard-directory"
          ref={props.directoryRef}
          className="input mono"
          value={directory}
          onChange={(event) => props.onDirectoryChange(event.target.value)}
          onKeyDown={(event) => {
            if (event.nativeEvent.isComposing) return
            if (event.key === 'Enter') {
              event.preventDefault()
              if (!props.scanning && directory.trim().length > 0) props.onScan()
            }
          }}
          placeholder={t('wizard.directoryPlaceholder')}
          aria-invalid={stale || Boolean(props.scanError)}
          spellCheck={false}
        />
        <Button variant="secondary" icon={props.scanning ? undefined : <Search size={14} aria-hidden="true" />} loading={props.scanning} disabled={directory.trim().length === 0} onClick={props.onScan}>
          {props.scanning ? t('wizard.scanning') : t('wizard.scanButton')}
        </Button>
      </div>
      <div className="scan-hint">{props.mode === 'add' ? t('wizard.scanForAddDesc', { reference: props.workspaceReference ?? '' }) : t('wizard.scanDesc')}</div>
      {stale ? <div className="field-error" role="status">{t('wizard.directoryChanged')}</div> : null}
      {props.scanError ? <ErrorBanner code={props.scanError.code} message={props.scanError.message} onRetry={props.onScan} retryLabel={t('wizard.scanButton')} /> : null}

      {scanned && !stale ? (
        <>
          <div className="wiz-toolbar" style={{ marginTop: 4 }}>
            <span className="wiz-label">{t('wizard.selectedCount', { n: selected.length })}</span>
            <div className="suggestion-row">
              <button type="button" className="link-btn" onClick={props.onSelectAll} disabled={availableNew.every((project) => selected.includes(project.name))}>
                {t('wizard.selectAll')}
              </button>
              <button type="button" className="link-btn" onClick={props.onClearAll} disabled={selected.length === 0}>
                {t('wizard.clearAll')}
              </button>
            </div>
          </div>
          {availableNew.length === 0 && props.mode === 'add' ? (
            <div className="notice amber">{t('wizard.addNoProjects')}</div>
          ) : (
            <div className="project-list" role="group" aria-label={t('wizard.projectListLabel')}>
              {projects.map((project) => {
                const existing = existingProjects.includes(project.name)
                const checked = selected.includes(project.name) && !existing
                const metaParts = [
                  project.branch ? t('wizard.projectBranch', { branch: project.branch }) : t('wizard.projectBranchNone'),
                  project.changes > 0 ? t('wizard.projectChanges', { count: project.changes }) : null
                ].filter(Boolean)
                return (
                  <button
                    key={project.name}
                    type="button"
                    role="checkbox"
                    aria-checked={checked}
                    aria-label={t('wizard.projectSelectLabel', { name: project.name })}
                    disabled={existing}
                    className="project-row"
                    onClick={() => props.onToggle(project.name)}
                  >
                    <span className="project-check" aria-hidden="true">{checked ? <Check size={11} strokeWidth={3} /> : null}</span>
                    <span className="project-info">
                      <span className="project-name" style={{ display: 'block' }}>{project.name}</span>
                      <span className="project-meta" style={{ display: 'block' }} title={project.path}>{metaParts.join(' · ')} · {project.path}</span>
                    </span>
                    {existing ? (
                      <span className="project-tail">{t('wizard.projectAlreadyIn')}</span>
                    ) : !project.has_commits ? (
                      <span className="project-tail amber">{t('wizard.projectNoCommits')}</span>
                    ) : project.changes > 0 ? (
                      <span className="project-tail amber">{t('wizard.projectChanges', { count: project.changes })}</span>
                    ) : null}
                  </button>
                )
              })}
            </div>
          )}
        </>
      ) : scannedDirectory !== null && !props.scanning && !props.scanError && !stale && projects.length === 0 ? (
        <div className="panel">
          <div className="empty-state" style={{ padding: '30px 20px' }}>
            <div className="es-title">{t('wizard.scanEmpty')}</div>
            <div className="es-desc">{t('wizard.scanEmptyDesc')}</div>
          </div>
        </div>
      ) : null}
      {props.scanning ? (
        <div className="wiz-note" role="status" style={{ display: 'flex', alignItems: 'center', gap: 6 }}>
          <Spinner /> {t('wizard.scanning')}
        </div>
      ) : null}
    </div>
  )
}
