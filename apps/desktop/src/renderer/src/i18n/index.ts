import i18n from 'i18next'
import { initReactI18next } from 'react-i18next'
import type { LanguageCode } from '@shared/types'
import zh from './locales/zh'
import en from './locales/en'

export const resources = {
  'zh-CN': { translation: zh },
  en: { translation: en }
} as const

export function detectInitialLanguage(locale?: string): LanguageCode {
  const value = (locale ?? (typeof navigator !== 'undefined' ? navigator.language : 'zh-CN')).toLowerCase()
  return value.startsWith('zh') ? 'zh-CN' : 'en'
}

if (!i18n.isInitialized) {
  void i18n.use(initReactI18next).init({
    resources,
    lng: detectInitialLanguage(),
    fallbackLng: 'en',
    interpolation: { escapeValue: false },
    returnNull: false,
    react: { useSuspense: false }
  })
}

export function applyLanguage(language: LanguageCode): void {
  if (i18n.language !== language) void i18n.changeLanguage(language)
  if (typeof document !== 'undefined') document.documentElement.lang = language
}

export default i18n
