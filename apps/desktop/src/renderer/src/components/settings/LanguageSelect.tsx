import { useState } from 'react'
import * as Select from '@radix-ui/react-select'
import { useQueryClient } from '@tanstack/react-query'
import { Check, ChevronDown } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import type { LanguageCode } from '@shared/types'
import { useConnected } from '../../state/coreContext'
import { useNavigation } from '../../state/navigation'
import { usePrefs } from '../../state/prefs'
import { callCore, errorParts } from '../../lib/api'
import { queryKeys } from '../../lib/queryFns'
import { Spinner } from '../ui'

export function LanguageSelect({ id }: { id?: string }): React.JSX.Element {
  const { t } = useTranslation()
  const connected = useConnected()
  const nav = useNavigation()
  const queryClient = useQueryClient()
  const { language, setLanguageUi, update } = usePrefs()
  const [saving, setSaving] = useState(false)
  const [error, setError] = useState<{ code: string; message: string } | null>(null)
  const [failedTarget, setFailedTarget] = useState<LanguageCode | null>(null)

  const save = async (target: LanguageCode): Promise<void> => {
    if (target === language || saving) return
    setSaving(true)
    setError(null)
    nav.setSettingsStatus('saving')
    try {
      const result = await callCore('updateSettings', { language: target })
      queryClient.setQueryData(queryKeys.settings, result)
      setLanguageUi(result.effective_language)
      setFailedTarget(null)
      try {
        await update({ lastLanguage: result.effective_language })
      } catch {
        void 0
      }
      nav.setSettingsStatus('saved')
    } catch (caught) {
      const parts = errorParts(caught)
      setError(parts)
      setFailedTarget(target)
      nav.setSettingsStatus('failed')
    } finally {
      setSaving(false)
    }
  }

  return (
    <div>
      <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
        <Select.Root value={language} onValueChange={(value) => void save(value as LanguageCode)} disabled={!connected || saving}>
          <Select.Trigger id={id} className="select-trigger select-inline" aria-label={t('settings.languageLabel')}>
            <Select.Value />
            <Select.Icon><ChevronDown size={12} aria-hidden="true" /></Select.Icon>
          </Select.Trigger>
          <Select.Portal>
            <Select.Content className="select-content" position="popper" sideOffset={4}>
              <Select.Viewport className="select-viewport">
                <Select.Item value="zh-CN" className="select-item">
                  <Select.ItemText><span className="select-item-text plain">{t('settings.languageZh')}</span></Select.ItemText>
                  <Select.ItemIndicator className="si-check"><Check size={12} aria-hidden="true" /></Select.ItemIndicator>
                </Select.Item>
                <Select.Item value="en" className="select-item">
                  <Select.ItemText><span className="select-item-text plain">{t('settings.languageEn')}</span></Select.ItemText>
                  <Select.ItemIndicator className="si-check"><Check size={12} aria-hidden="true" /></Select.ItemIndicator>
                </Select.Item>
              </Select.Viewport>
            </Select.Content>
          </Select.Portal>
        </Select.Root>
        {saving ? (
          <span className="settings-row-status" role="status"><Spinner /> {t('settings.languageSaving')}</span>
        ) : null}
      </div>
      {!connected ? <div className="field-hint" style={{ marginTop: 6 }}>{t('settings.languageDisabledOffline')}</div> : null}
      {error ? (
        <div className="inline-error lang-error" role="alert">
          <span className="grow">{t('settings.languageSaveError', { message: `${error.code} · ${error.message}` })}</span>
          <button type="button" className="link-btn" onClick={() => { if (failedTarget) void save(failedTarget) }} disabled={saving}>
            {t('settings.languageSaveRetry')}
          </button>
        </div>
      ) : null}
    </div>
  )
}
