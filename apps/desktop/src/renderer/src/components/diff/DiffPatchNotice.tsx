import { AlertTriangle } from 'lucide-react'
import { useTranslation } from 'react-i18next'

interface DiffPatchNoticeProps {
  truncated: boolean
  escaped: boolean
  bytes: number
  limit: number
}

export function DiffPatchNotice({ truncated, escaped, bytes, limit }: DiffPatchNoticeProps): React.JSX.Element | null {
  const { t } = useTranslation()
  if (!truncated && !escaped) return null
  return (
    <div className="df-patch-notice" role="status">
      <AlertTriangle size={13} aria-hidden="true" />
      <span>
        {truncated ? t('diff.patchTruncatedNotice', { bytes: bytes.toLocaleString(), limit: limit.toLocaleString() }) : ''}
        {truncated && escaped ? ' · ' : ''}
        {escaped ? t('diff.patchEscapedNotice') : ''}
      </span>
    </div>
  )
}
