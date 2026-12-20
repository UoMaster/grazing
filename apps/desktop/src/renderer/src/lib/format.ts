import type { TFunction } from 'i18next'

export type TranslateFn = TFunction

export function formatBytes(bytes: number, fractionDigits = 1): string {
  if (!Number.isFinite(bytes) || bytes < 0) return '—'
  if (bytes < 1024) return `${Math.round(bytes)} B`
  const units = ['KB', 'MB', 'GB', 'TB']
  let value = bytes / 1024
  let unitIndex = 0
  while (value >= 1024 && unitIndex < units.length - 1) {
    value /= 1024
    unitIndex += 1
  }
  const digits = unitIndex === 0 ? 0 : fractionDigits
  return `${value.toFixed(digits)} ${units[unitIndex]}`
}

export function formatListBranches(bases: string[]): string {
  const counts = new Map<string, number>()
  for (const base of bases) counts.set(base, (counts.get(base) ?? 0) + 1)
  return [...counts.entries()].map(([name, count]) => `${name} ×${count}`).join(' · ')
}

export function formatClock(ms: number, lang: string): string {
  try {
    return new Intl.DateTimeFormat(lang, { hour: '2-digit', minute: '2-digit', hour12: false }).format(new Date(ms))
  } catch {
    return ''
  }
}

export function formatDateTime(seconds: number, lang: string): string {
  if (!seconds) return '—'
  try {
    return new Intl.DateTimeFormat(lang, {
      month: 'short',
      day: 'numeric',
      hour: '2-digit',
      minute: '2-digit',
      hour12: false
    }).format(new Date(seconds * 1000))
  } catch {
    return '—'
  }
}

export function formatShortDate(seconds: number, lang: string): string {
  if (!seconds) return '—'
  try {
    return new Intl.DateTimeFormat(lang, { month: 'short', day: 'numeric' }).format(new Date(seconds * 1000))
  } catch {
    return '—'
  }
}

export function formatRelative(seconds: number, nowMs: number, lang: string, t: TranslateFn): string {
  if (!seconds) return '—'
  const diffSeconds = Math.max(0, Math.floor(nowMs / 1000 - seconds))
  if (diffSeconds < 45) return t('time.justNow')
  const rtf = new Intl.RelativeTimeFormat(lang, { numeric: 'auto' })
  if (diffSeconds < 3600) {
    const minutes = Math.max(1, Math.round(diffSeconds / 60))
    return localizeRelative(rtf.format(-minutes, 'minute'), lang)
  }
  if (diffSeconds < 86400) {
    const hours = Math.max(1, Math.round(diffSeconds / 3600))
    return localizeRelative(rtf.format(-hours, 'hour'), lang)
  }
  if (diffSeconds < 86400 * 30) {
    const days = Math.max(1, Math.round(diffSeconds / 86400))
    return localizeRelative(rtf.format(-days, 'day'), lang)
  }
  return formatShortDate(seconds, lang)
}

function localizeRelative(value: string, lang: string): string {
  if (lang.startsWith('zh')) return value.replace(/^(\d+)\s*/, '$1 ')
  return value
}

export function formatDateTimeWithRelative(seconds: number, nowMs: number, lang: string, t: TranslateFn): string {
  return `${formatDateTime(seconds, lang)} · ${formatRelative(seconds, nowMs, lang, t)}`
}

export function pluralProjects(count: number, t: TranslateFn): string {
  return t('count.project', { count })
}

export function formatLineRange(start: number, count: number): string {
  if (count <= 0) return `${start}`
  return `${start}-${start + count - 1}`
}

export function shortHash(hash: string | null | undefined): string {
  if (!hash) return ''
  return hash.slice(0, 10)
}
