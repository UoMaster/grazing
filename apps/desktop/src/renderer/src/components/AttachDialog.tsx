import { useCallback, useEffect, useRef, useState } from 'react'
import { AlertTriangle, Check, Link2, Plus } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { useToast } from '../state/toasts'
import { useActivityStore } from '../state/activity'
import { useAgentToolsQuery, useSnapshotQuery } from '../state/queries'
import { callCore, copyToClipboard, errorParts } from '../lib/api'
import { displayPath } from '../lib/paths'
import { useDebouncedValue } from '../lib/hooks'
import type { AgentAttachment, AgentPreview } from '@shared/types'
import { Button, ErrorBanner, IconButton, Modal, Spinner } from './ui'

export function AttachDialog({ workspaceId, onClose }: { workspaceId: string; onClose: () => void }): React.JSX.Element {
  const { t } = useTranslation()
  const toast = useToast()
  const snapshotQuery = useSnapshotQuery()
  const toolsQuery = useAgentToolsQuery()
  const workspace = snapshotQuery.data?.workspaces.find((item) => item.id === workspaceId) ?? null
  const tool = toolsQuery.data?.tools.find((item) => item.id === 'orca') ?? toolsQuery.data?.tools[0] ?? null
  const [name, setName] = useState(() => workspace?.intent?.trim() || workspace?.name || '')
  const debouncedName = useDebouncedValue(name, 320)
  const trimmedName = name.trim()
  const debouncedTrimmed = debouncedName.trim()
  const [preview, setPreview] = useState<AgentPreview | null>(null)
  const [previewLoading, setPreviewLoading] = useState(false)
  const [previewError, setPreviewError] = useState<{ code: string; message: string } | null>(null)
  const [previewRetryTick, setPreviewRetryTick] = useState(0)
  const [attaching, setAttaching] = useState(false)
  const [attachError, setAttachError] = useState<{ code: string; message: string } | null>(null)
  const nameRef = useRef<HTMLInputElement>(null)
  const previewTokenRef = useRef(0)

  const nameError = trimmedName.length === 0 ? t('attach.nameRequired') : trimmedName.length > 200 ? t('attach.nameTooLong') : null

  useEffect(() => {
    if (!workspace) return
    if (debouncedTrimmed.length === 0) {
      previewTokenRef.current += 1
      setPreview(null)
      setPreviewError(null)
      setPreviewLoading(false)
      return
    }
    const token = previewTokenRef.current + 1
    previewTokenRef.current = token
    setPreviewLoading(true)
    setPreviewError(null)
    callCore('agentPreview', { tool: 'orca', path: workspace.path, name: debouncedTrimmed })
      .then((result) => {
        if (previewTokenRef.current !== token) return
        setPreview(result)
      })
      .catch((error) => {
        if (previewTokenRef.current !== token) return
        setPreview(null)
        setPreviewError(errorParts(error))
      })
      .finally(() => {
        if (previewTokenRef.current === token) setPreviewLoading(false)
      })
  }, [workspace, debouncedTrimmed, previewRetryTick])

  const previewFresh = Boolean(preview && preview.name === trimmedName && trimmedName === debouncedTrimmed && !previewLoading && !previewError)
  const toolReady = Boolean(tool?.available)
  const confirmDisabledReason = !workspace
    ? t('attach.toolError')
    : nameError
      ? nameError
      : trimmedName !== debouncedTrimmed || previewLoading
        ? t('attach.previewUpdating')
        : previewError
          ? t('attach.previewError')
          : !previewFresh
            ? t('attach.previewStale')
            : !toolReady
              ? tool?.reason ?? t('attach.toolUnavailableGeneric')
              : null
  const confirmDisabled = confirmDisabledReason !== null || attaching

  const runSwitch = useCallback(
    async (path: string): Promise<void> => {
      try {
        await callCore('agentOpen', { tool: 'orca', path })
        toast.toast({ kind: 'success', title: t('attach.switchedToast') })
      } catch (error) {
        const parts = errorParts(error)
        toast.toast({ kind: 'error', title: t('attach.switchError', { message: `${parts.code} · ${parts.message}` }) })
      }
    },
    [t, toast]
  )

  const finishSuccess = (attachment: AgentAttachment): void => {
    if (workspace) {
      useActivityStore.getState().addAttach({
        workspaceRef: workspace.reference,
        workspaceId: workspace.id,
        path: workspace.path,
        tool: 'orca',
        name: attachment.name,
        attachmentId: attachment.id,
        at: Date.now()
      })
    }
    onClose()
    toast.toast({
      kind: 'success',
      title: t('attach.successToast'),
      description: t('attach.successDesc', { name: attachment.name }),
      testId: 'toast-attach-success',
      actions: [
        {
          label: t('attach.switchTo'),
          onClick: () => {
            void runSwitch(attachment.path)
          }
        },
        {
          label: t('attach.copyPath'),
          onClick: async () => {
            try {
              await copyToClipboard(attachment.path)
              toast.toast({ kind: 'success', title: t('attach.copiedPath') })
            } catch (error) {
              const parts = errorParts(error)
              toast.toast({ kind: 'error', title: t('copyFailed'), description: `${parts.code} · ${parts.message}` })
            }
          }
        }
      ]
    })
  }

  const confirmAttach = async (): Promise<void> => {
    if (confirmDisabled || !workspace) return
    setAttaching(true)
    setAttachError(null)
    try {
      const attachment = await callCore('agentAttach', { tool: 'orca', path: workspace.path, name: trimmedName })
      finishSuccess(attachment)
    } catch (error) {
      setAttachError(errorParts(error))
    } finally {
      setAttaching(false)
    }
  }

  useEffect(() => {
    const handler = (event: KeyboardEvent): void => {
      if (event.isComposing || event.keyCode === 229) return
      if ((event.metaKey || event.ctrlKey) && !event.altKey && event.key === 'Enter') {
        if (confirmDisabled) return
        event.preventDefault()
        void confirmAttach()
      }
    }
    window.addEventListener('keydown', handler)
    return () => window.removeEventListener('keydown', handler)
  })

  if (!workspace) {
    return (
      <Modal open onOpenChange={(open) => { if (!open) onClose() }} srTitle={t('attach.title')} className="sheet attach-sheet panel-motion">
        <div className="dialog-head">
          <div className="dh-text">
            <div className="dialog-title">{t('attach.title')}</div>
          </div>
          <IconButton label={t('attach.close')} onClick={onClose}><span aria-hidden="true">×</span></IconButton>
        </div>
        <div className="attach-body">
          <div className="notice amber"><AlertTriangle size={14} className="notice-ico" aria-hidden="true" /><span>{t('workspace.notFoundDesc')}</span></div>
        </div>
        <div className="dialog-foot attach-foot">
          <Button variant="secondary" onClick={onClose}>{t('attach.close')}</Button>
        </div>
      </Modal>
    )
  }

  return (
    <Modal
      open
      onOpenChange={(open) => {
        if (!open) onClose()
      }}
      srTitle={t('attach.title')}
      srDescription={t('attach.desc')}
      className="sheet attach-sheet panel-motion"
      onOpenAutoFocus={(event) => {
        event.preventDefault()
        nameRef.current?.focus()
        nameRef.current?.select()
      }}
    >
      <div className="dialog-head">
        <div className="rm-ico" style={{ background: 'var(--accent-soft)', borderColor: 'var(--accent-line)', color: 'var(--accent)' }}>
          <Link2 size={15} aria-hidden="true" />
        </div>
        <div className="dh-text">
          <div className="dialog-title">{t('attach.title')}</div>
          <div className="dialog-sub">{t('attach.desc')}</div>
        </div>
        <IconButton label={t('attach.close')} onClick={onClose}><span aria-hidden="true">×</span></IconButton>
      </div>

      <div className="attach-body">
        <div className="attach-tool">
          <span className="name">{t('attach.workspace')}</span>
          <span className="mo" style={{ fontFamily: 'var(--font-mono)', fontSize: 10.5, color: 'var(--text-3)', overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap', flex: 1 }} title={workspace.reference}>
            {workspace.reference}
          </span>
        </div>

        {toolsQuery.isPending ? (
          <div className="attach-tool"><Spinner /> <span>{t('attach.toolLoading')}</span></div>
        ) : toolsQuery.isError ? (
          <ErrorBanner
            code={errorParts(toolsQuery.error).code}
            message={errorParts(toolsQuery.error).message}
            onRetry={() => void toolsQuery.refetch()}
            retryLabel={t('retry')}
          />
        ) : (
          <div className="attach-tool">
            <span className={`dot ${toolReady ? 'green' : 'amber'}`} aria-hidden="true" />
            <span className="name">{tool?.name ?? 'Orca'}</span>
            <span className="status" style={toolReady ? undefined : { color: 'var(--amber)' }}>{toolReady ? t('attach.toolAvailable') : t('attach.toolUnavailable')}</span>
          </div>
        )}
        {!toolsQuery.isPending && !toolsQuery.isError && !toolReady ? (
          <div className="notice amber" role="status">
            <AlertTriangle size={14} className="notice-ico" aria-hidden="true" />
            <span>{t('attach.toolUnavailableReason', { reason: tool?.reason ?? t('attach.toolUnavailableGeneric') })}</span>
          </div>
        ) : null}

        <div>
          <label className="field-label" htmlFor="attach-name">{t('attach.nameLabel')}</label>
          <input
            id="attach-name"
            ref={nameRef}
            className="input"
            value={name}
            onChange={(event) => {
              setName(event.target.value)
              setAttachError(null)
            }}
            placeholder={t('attach.namePlaceholder')}
            aria-invalid={Boolean(nameError)}
            aria-describedby="attach-name-help"
            spellCheck={false}
          />
          <div id="attach-name-help">
            {nameError ? <div className="field-error" role="alert">{nameError}</div> : <div className="field-hint">{t('attach.nameHint')}</div>}
          </div>
        </div>

        <div className="attach-preview" aria-live="polite">
          <div className="sec-label">{t('attach.previewTitle')}</div>
          {previewLoading || trimmedName !== debouncedTrimmed ? (
            <div className="attach-action-row" style={{ color: 'var(--text-3)', fontWeight: 400 }}>
              <Spinner /> {trimmedName !== debouncedTrimmed ? t('attach.previewUpdating') : t('attach.previewLoading')}
            </div>
          ) : previewError ? (
            <div className="inline-error" role="alert">
              <AlertTriangle size={13} aria-hidden="true" />
              <span className="grow">{previewError.code} · {previewError.message}</span>
              <button type="button" className="link-btn" onClick={() => setPreviewRetryTick((value) => value + 1)}>{t('attach.retryPreview')}</button>
            </div>
          ) : preview ? (
            <>
              <div className="attach-action-row">
                {preview.action === 'reuse' ? <Check size={14} aria-hidden="true" /> : <Plus size={14} aria-hidden="true" />}
                <span>
                  {preview.action === 'reuse'
                    ? t('attach.actionReuse', { name: preview.existing_name ? t('attach.actionReuseName', { name: preview.existing_name }) : '' })
                    : preview.action === 'create'
                      ? t('attach.actionCreate')
                      : t('attach.actionUnknown')}
                </span>
              </div>
              <div className="attach-path">{displayPath(preview.path)}</div>
            </>
          ) : (
            <div className="attach-note">{nameError ?? t('attach.previewStale')}</div>
          )}
        </div>

        {attachError ? (
          <div className="error-box" role="alert">
            <AlertTriangle size={14} className="notice-ico" aria-hidden="true" />
            <div className="msg">
              <span className="code">{attachError.code}</span> · {attachError.message}
              <div style={{ marginTop: 6 }}>
                <Button size="sm" variant="secondary" onClick={() => void confirmAttach()} disabled={attaching}>{t('retry')}</Button>
              </div>
            </div>
          </div>
        ) : null}

        <div className="attach-note">{t('attach.boundaryNote')}</div>
      </div>

      <div className="dialog-foot attach-foot">
        {confirmDisabledReason && !attaching ? (
          <span className="foot-reason" style={{ marginRight: 'auto', fontSize: 11, color: 'var(--amber)' }} role="status">{confirmDisabledReason}</span>
        ) : null}
        <Button variant="secondary" onClick={onClose} disabled={attaching}>{t('attach.cancel')}</Button>
        <Button variant="primary" onClick={() => void confirmAttach()} disabled={confirmDisabled} loading={attaching}>
          {attaching ? t('attach.attaching') : t('attach.confirm')}
        </Button>
      </div>
    </Modal>
  )
}
