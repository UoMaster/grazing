import { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import { useQueryClient } from '@tanstack/react-query'
import { useTranslation } from 'react-i18next'
import type { BuildPreview, BuildPreviewRequest, ScanProject, WorkspaceDetails } from '@shared/types'
import type { WizardRequest } from '../../state/navigation'
import { useNavigation } from '../../state/navigation'
import { useAgentToolsQuery, useSnapshotQuery } from '../../state/queries'
import { useToast } from '../../state/toasts'
import { useActivityStore } from '../../state/activity'
import { callCore, errorParts } from '../../lib/api'
import { basename } from '../../lib/paths'
import {
  buildAddArgs,
  buildCreateArgs,
  buildPreviewRequestForAdd,
  buildPreviewRequestForCreate,
  createJobRequest,
  isValidBranchName
} from '../../lib/jobs'
import type { JobFailureInfo } from '../JobExecutionPanel'
import { Modal } from '../ui'
import { StepBases } from './StepBases'
import { StepIntent } from './StepIntent'
import { StepPreview } from './StepPreview'
import { StepProjects } from './StepProjects'
import { ADD_STEPS, CREATE_STEPS, type WizardError } from './wizardTypes'
import { WizardExecPanel } from './WizardExecPanel'
import { WizardFooter } from './WizardFooter'
import { WizardHead } from './WizardHead'
import { WizardRail } from './WizardRail'
import { wizardHintLabel, wizardPrimaryLabel, wizardPrimaryReason, wizardStepSubtitle } from './wizardText'
import { finalizeWizardJob } from './wizardCommit'
import { wizardNameError } from './wizardText'

export function CreateWizard({ request, onClose }: { request: WizardRequest; onClose: () => void }): React.JSX.Element {
  const { t } = useTranslation()
  const nav = useNavigation()
  const toast = useToast()
  const queryClient = useQueryClient()
  const snapshotQuery = useSnapshotQuery()
  const workspaces = snapshotQuery.data?.workspaces ?? []
  const toolsQuery = useAgentToolsQuery()
  const mode = request.mode
  const addWorkspaceId = request.mode === 'add' ? request.workspaceId : null
  const addWorkspace: WorkspaceDetails | null = addWorkspaceId ? workspaces.find((workspace) => workspace.id === addWorkspaceId) ?? null : null
  const steps = mode === 'create' ? CREATE_STEPS : ADD_STEPS
  const existingNames = useMemo(() => addWorkspace?.projects.map((project) => project.name) ?? [], [addWorkspace])

  const [stepIndex, setStepIndex] = useState(0)
  const stepId = steps[stepIndex].id
  const [directory, setDirectory] = useState(() => (addWorkspace ? addWorkspace.source : (workspaces[0]?.source ?? '')))
  const [scannedDirectory, setScannedDirectory] = useState<string | null>(null)
  const [scanProjects, setScanProjects] = useState<ScanProject[]>([])
  const [selected, setSelected] = useState<string[]>([])
  const [scanning, setScanning] = useState(false)
  const [scanError, setScanError] = useState<WizardError | null>(null)
  const [intent, setIntent] = useState('')
  const [name, setName] = useState('')
  const [suggestions, setSuggestions] = useState<string[]>([])
  const [suggesting, setSuggesting] = useState(false)
  const [suggestError, setSuggestError] = useState<WizardError | null>(null)
  const [branches, setBranches] = useState<Record<string, string[]> | undefined>(undefined)
  const [branchesLoading, setBranchesLoading] = useState(false)
  const [branchesError, setBranchesError] = useState<WizardError | null>(null)
  const [bases, setBases] = useState<Record<string, string>>({})
  const [preview, setPreview] = useState<BuildPreview | null>(null)
  const [previewRequest, setPreviewRequest] = useState<BuildPreviewRequest | null>(null)
  const [previewLoading, setPreviewLoading] = useState(false)
  const [previewError, setPreviewError] = useState<WizardError | null>(null)
  const [attachAfter, setAttachAfter] = useState(false)
  const [submitting, setSubmitting] = useState(false)
  const [submitError, setSubmitError] = useState<WizardError | null>(null)
  const [exec, setExec] = useState<{ jobId: string; preview: BuildPreview; attachAfter: boolean } | null>(null)

  const directoryRef = useRef<HTMLInputElement>(null)
  const intentRef = useRef<HTMLTextAreaElement>(null)
  const nameRef = useRef<HTMLInputElement>(null)
  const previewTokenRef = useRef(0)
  const branchesTokenRef = useRef(0)
  const branchesKeyRef = useRef<string | null>(null)
  const successRef = useRef(false)

  const trimmedDirectory = directory.trim()
  const staleDirectory = scannedDirectory !== null && trimmedDirectory !== scannedDirectory
  const selectedProjects = useMemo(
    () => selected.map((projectName) => scanProjects.find((project) => project.name === projectName)).filter((project): project is ScanProject => Boolean(project)),
    [selected, scanProjects]
  )
  const scanReady = scannedDirectory !== null && !staleDirectory && !scanning && selected.length > 0 && selectedProjects.length === selected.length && (mode !== 'add' || !selected.some((item) => existingNames.includes(item)))
  const trimmedName = name.trim()
  const predictedGroup = basename(trimmedDirectory)
  const nameTaken = workspaces.some((workspace) => workspace.name === trimmedName && (workspace.group ?? '') === predictedGroup)
  const nameError = wizardNameError(t, { trimmedName, valid: isValidBranchName(trimmedName), taken: nameTaken })

  const branchesKey = `${scannedDirectory ?? ''}|${selected.slice().sort().join(',')}`
  const missingBaseProject = selectedProjects.find((project) => !bases[project.name] || !(branches?.[project.name] ?? []).includes(bases[project.name]))
  const basesReady = !branchesLoading && !branchesError && selectedProjects.length > 0 && !missingBaseProject && branchesKeyRef.current === branchesKey
  const orcaTool = toolsQuery.data?.tools.find((tool) => tool.id === 'orca') ?? toolsQuery.data?.tools[0]
  const orcaAvailable = orcaTool?.available === true
  const toolsLoading = toolsQuery.isPending

  useEffect(() => {
    if (!orcaAvailable && attachAfter) setAttachAfter(false)
  }, [orcaAvailable, attachAfter])

  useEffect(() => {
    const timer = setTimeout(() => {
      directoryRef.current?.focus()
      directoryRef.current?.select()
    }, 0)
    return () => clearTimeout(timer)
  }, [])

  const resetPreview = (): void => {
    previewTokenRef.current += 1
    setPreview(null)
    setPreviewRequest(null)
    setPreviewError(null)
    setPreviewLoading(false)
    setSubmitError(null)
  }

  const invalidateBranches = (): void => {
    branchesTokenRef.current += 1
    branchesKeyRef.current = null
    setBranches(undefined)
    setBranchesError(null)
    setBranchesLoading(false)
  }

  const handleScan = useCallback(async () => {
    const dir = directory.trim()
    if (!dir) return
    setScanning(true)
    setScanError(null)
    try {
      const result = await callCore('scan', { directory: dir })
      setScanProjects(result.projects)
      setScannedDirectory(result.directory)
      setSelected((prev) => prev.filter((item) => result.projects.some((project) => project.name === item) && !existingNames.includes(item)))
      resetPreview()
      invalidateBranches()
    } catch (error) {
      setScanError(errorParts(error))
    } finally {
      setScanning(false)
    }
  }, [directory, existingNames])

  const loadBranches = useCallback(async () => {
    if (!scannedDirectory || selectedProjects.length === 0) return
    const token = branchesTokenRef.current + 1
    branchesTokenRef.current = token
    branchesKeyRef.current = `${scannedDirectory}|${selectedProjects.map((project) => project.name).sort().join(',')}`
    setBranchesLoading(true)
    setBranchesError(null)
    try {
      const result = await callCore('branches', { directory: scannedDirectory, projects: selectedProjects.map((project) => project.name) })
      if (branchesTokenRef.current !== token) return
      setBranches(result.branches)
      setBases((prev) => {
        const next = { ...prev }
        for (const project of selectedProjects) {
          const list = result.branches[project.name] ?? []
          const current = next[project.name]
          if (current && list.includes(current)) continue
          const preferred = project.branch && list.includes(project.branch) ? project.branch : (list[0] ?? '')
          next[project.name] = preferred
        }
        return next
      })
    } catch (error) {
      if (branchesTokenRef.current !== token) return
      setBranchesError(errorParts(error))
    } finally {
      if (branchesTokenRef.current === token) setBranchesLoading(false)
    }
  }, [scannedDirectory, selectedProjects])

  useEffect(() => {
    if (stepId !== 'bases') return
    if (branchesKeyRef.current === branchesKey) return
    void loadBranches()
  }, [stepId, branchesKey, loadBranches])

  const loadPreview = useCallback(async () => {
    if (!scannedDirectory) return
    const entries = selectedProjects.map((project) => ({ name: project.name, base: bases[project.name] ?? '' }))
    const requestBody =
      mode === 'create'
        ? buildPreviewRequestForCreate(scannedDirectory, trimmedName, intent, entries)
        : buildPreviewRequestForAdd(addWorkspace?.reference ?? '', scannedDirectory, entries)
    const token = previewTokenRef.current + 1
    previewTokenRef.current = token
    setPreviewRequest(requestBody)
    setPreviewLoading(true)
    setPreviewError(null)
    setPreview(null)
    setSubmitError(null)
    try {
      const result = await callCore('buildPreview', requestBody)
      if (previewTokenRef.current !== token) return
      setPreview(result)
    } catch (error) {
      if (previewTokenRef.current !== token) return
      setPreviewError(errorParts(error))
    } finally {
      if (previewTokenRef.current === token) setPreviewLoading(false)
    }
  }, [addWorkspace, bases, intent, mode, scannedDirectory, selectedProjects, trimmedName])

  const handleSuggest = async (): Promise<void> => {
    if (intent.trim().length === 0 || selected.length === 0) return
    setSuggesting(true)
    setSuggestError(null)
    try {
      const avoid = workspaces.map((workspace) => workspace.name)
      const result = await callCore('suggest', { description: intent.trim(), projects: selected, avoid })
      setSuggestions(result.names.slice(0, 3))
    } catch (error) {
      setSuggestError(errorParts(error))
    } finally {
      setSuggesting(false)
    }
  }

  const goNext = (): void => {
    if (stepId === 'projects') {
      if (!scanReady) return
      setStepIndex((index) => index + 1)
      return
    }
    if (stepId === 'intent') {
      if (nameError !== null) return
      setStepIndex((index) => index + 1)
      return
    }
    if (stepId === 'bases') {
      if (!basesReady) return
      setStepIndex((index) => index + 1)
      void loadPreview()
    }
  }

  const goBack = (): void => {
    if (stepIndex === 0) return
    setStepIndex((index) => index - 1)
  }

  const confirmCreate = async (): Promise<void> => {
    if (submitting || !previewRequest || previewLoading || !preview || preview.conflicts.length > 0) return
    setSubmitting(true)
    setSubmitError(null)
    try {
      const fresh = await callCore('buildPreview', previewRequest)
      setPreview(fresh)
      if (fresh.conflicts.length > 0) {
        setSubmitting(false)
        return
      }
      const entries = selectedProjects.map((project) => ({ name: project.name, base: bases[project.name] ?? '' }))
      const args = mode === 'create' ? buildCreateArgs(scannedDirectory ?? '', trimmedName, intent, entries) : buildAddArgs(fresh.workspace, scannedDirectory ?? '', entries)
      const job = await callCore('createJob', createJobRequest(fresh.workspace, args, Date.now()))
      useActivityStore.getState().upsertJobs([job])
      void queryClient.invalidateQueries({ queryKey: ['core', 'jobs'] })
      setExec({ jobId: job.id, preview: fresh, attachAfter })
    } catch (error) {
      setSubmitError(errorParts(error))
    } finally {
      setSubmitting(false)
    }
  }

  const handleSucceeded = useCallback(
    async (): Promise<void> => {
      if (successRef.current || !exec) return
      successRef.current = true
      await finalizeWizardJob({ exec, mode, nav, toast, queryClient, t })
    },
    [exec, mode, nav, queryClient, t, toast]
  )

  const handleFailure = (_info: JobFailureInfo): void => {
    void _info
  }

  const handleClose = (): void => {
    if (exec) toast.toast({ kind: 'info', title: t('wizard.queuedToast') })
    onClose()
  }

  const primaryDisabledReason = wizardPrimaryReason(t, {
    exec: Boolean(exec), stepId, mode, scanning, staleDirectory, scannedDirectory, selectedCount: selected.length, scanReady,
    nameError, branchesLoading, branchesError,
    missingBaseName: missingBaseProject?.name ?? null, basesReady, previewLoading, previewError, preview, submitting
  })

  const primaryDisabled = primaryDisabledReason !== null || submitting || previewLoading

  const triggerPrimary = (): void => {
    if (exec || primaryDisabled) return
    if (stepId === 'preview') void confirmCreate()
    else goNext()
  }

  useEffect(() => {
    const handler = (event: KeyboardEvent): void => {
      if (event.isComposing || event.keyCode === 229) return
      if ((event.metaKey || event.ctrlKey) && !event.altKey && event.key === 'Enter') {
        event.preventDefault()
        triggerPrimary()
      }
    }
    window.addEventListener('keydown', handler)
    return () => window.removeEventListener('keydown', handler)
  })

  const stepTitle = t(steps[stepIndex].titleKey)
  const previewGroup = preview?.workspace.split('/')[0] ?? predictedGroup
  const stepSubtitle = wizardStepSubtitle(t, {
    stepId,
    mode,
    addReference: addWorkspace?.reference ?? '',
    selectedCount: selected.length,
    previewGroup,
    previewReference: preview?.workspace ?? '',
    exec: Boolean(exec)
  })
  const primaryLabel = wizardPrimaryLabel(t, { stepId, mode, selectedCount: selected.length, exec: Boolean(exec) })
  const hintPrimaryLabel = wizardHintLabel(t, { stepId, mode })

  return (
    <Modal
      open
      onOpenChange={(open) => {
        if (!open) handleClose()
      }}
      srTitle={mode === 'create' ? t('wizard.createTitle') : t('wizard.addTitle')}
      className="sheet create-sheet panel-motion"
      onOpenAutoFocus={(event) => {
        event.preventDefault()
        directoryRef.current?.focus()
      }}
    >
      <WizardRail
        mode={mode}
        steps={steps}
        stepIndex={stepIndex}
        exec={Boolean(exec)}
        selectedCount={selected.length}
        trimmedName={trimmedName}
      />

      <div className="create-main">
        <WizardHead
          title={exec ? t(mode === 'create' ? 'wizard.execTitleCreate' : 'wizard.execTitleAdd') : stepTitle}
          subtitle={stepSubtitle}
          onClose={handleClose}
        />

        <div className="create-body">
          {exec ? (
            <WizardExecPanel
              jobId={exec.jobId}
              workspaceLabel={exec.preview.workspace}
              mode={mode}
              onSucceeded={() => void handleSucceeded()}
              onFailure={handleFailure}
              onBackToEdit={() => {
                setExec(null)
                setStepIndex(steps.length - 1)
                resetPreview()
                void loadPreview()
              }}
            />
          ) : stepId === 'projects' ? (
            <StepProjects
              mode={mode}
              workspaceReference={addWorkspace?.reference}
              directory={directory}
              onDirectoryChange={(value) => {
                setDirectory(value)
                resetPreview()
                if (scannedDirectory !== null && value.trim() !== scannedDirectory) invalidateBranches()
              }}
              onScan={() => void handleScan()}
              scanning={scanning}
              scanError={scanError}
              projects={scanProjects}
              scannedDirectory={scannedDirectory}
              selected={selected}
              onToggle={(projectName) => {
                setSelected((prev) => (prev.includes(projectName) ? prev.filter((item) => item !== projectName) : [...prev, projectName]))
                setSuggestions([])
                resetPreview()
                invalidateBranches()
              }}
              onSelectAll={() => {
                setSelected(scanProjects.filter((project) => !existingNames.includes(project.name)).map((project) => project.name))
                setSuggestions([])
                resetPreview()
                invalidateBranches()
              }}
              onClearAll={() => {
                setSelected([])
                setSuggestions([])
                resetPreview()
                invalidateBranches()
              }}
              existingProjects={existingNames}
              directoryRef={directoryRef}
            />
          ) : stepId === 'intent' ? (
            <StepIntent
              intent={intent}
              onIntentChange={(value) => {
                setIntent(value)
                setSuggestions([])
                setSuggestError(null)
                resetPreview()
              }}
              name={name}
              onNameChange={(value) => {
                setName(value)
                resetPreview()
              }}
              nameError={name.length > 0 ? nameError : null}
              nameHint={trimmedName && nameError === null ? t('wizard.nameHintName', { name: trimmedName }) : t('wizard.nameHint')}
              suggestions={suggestions}
              suggesting={suggesting}
              suggestError={suggestError}
              onSuggest={() => void handleSuggest()}
              canSuggest={intent.trim().length > 0 && selected.length > 0}
              intentRef={intentRef}
              nameRef={nameRef}
            />
          ) : stepId === 'bases' ? (
            <StepBases
              projects={selectedProjects}
              branches={branches}
              loading={branchesLoading}
              error={branchesError}
              onRetry={() => void loadBranches()}
              bases={bases}
              onBaseChange={(project, base) => {
                setBases((prev) => ({ ...prev, [project]: base }))
                resetPreview()
              }}
            />
          ) : (
            <StepPreview
              mode={mode}
              workspace={addWorkspace}
              directory={scannedDirectory ?? trimmedDirectory}
              intent={intent}
              preview={preview}
              loading={previewLoading}
              error={previewError}
              onRetry={() => void loadPreview()}
              attachAfter={attachAfter}
              onAttachAfterChange={setAttachAfter}
              orcaAvailable={orcaAvailable}
              orcaReason={orcaTool?.reason ?? null}
              toolsLoading={toolsLoading}
            />
          )}
          {submitError ? (
            <div className="inline-error" role="alert">
              {t('wizard.createFailed')} · {submitError.code} · {submitError.message}
            </div>
          ) : null}
        </div>

        <WizardFooter
          exec={Boolean(exec)}
          stepId={stepId}
          stepIndex={stepIndex}
          submitting={submitting}
          previewReady={Boolean(preview)}
          primaryDisabled={primaryDisabled}
          primaryDisabledReason={primaryDisabledReason}
          primaryLabel={primaryLabel}
          hintPrimaryLabel={hintPrimaryLabel}
          onClose={handleClose}
          onBack={goBack}
          onPrimary={triggerPrimary}
        />
      </div>
    </Modal>
  )
}
