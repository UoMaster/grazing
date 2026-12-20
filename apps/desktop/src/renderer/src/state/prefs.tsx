import { createContext, useCallback, useContext, useEffect, useMemo, useState, type ReactNode } from 'react'
import type { BootstrapInfo, LanguageCode, Preferences } from '@shared/types'
import type { PreferencesPatch } from '@shared/ipc'
import { applyLanguage } from '../i18n'
import { unwrap } from '../lib/api'

type ResolvedTheme = 'light' | 'dark'

interface PrefsContextValue {
  prefs: Preferences
  bootstrap: BootstrapInfo
  themeResolved: ResolvedTheme
  reduceMotion: boolean
  language: LanguageCode
  update: (patch: PreferencesPatch) => Promise<Preferences>
  setLanguageUi: (language: LanguageCode) => void
}

const PrefsContext = createContext<PrefsContextValue | null>(null)

export function usePrefs(): PrefsContextValue {
  const value = useContext(PrefsContext)
  if (!value) throw new Error('usePrefs must be used within PrefsProvider')
  return value
}

function useMediaQuery(query: string): boolean {
  const [matches, setMatches] = useState(() => (typeof window !== 'undefined' ? window.matchMedia(query).matches : false))
  useEffect(() => {
    const media = window.matchMedia(query)
    const listener = (): void => setMatches(media.matches)
    listener()
    media.addEventListener('change', listener)
    return () => media.removeEventListener('change', listener)
  }, [query])
  return matches
}

export function PrefsProvider({
  initialPrefs,
  bootstrap,
  initialLanguage,
  children
}: {
  initialPrefs: Preferences
  bootstrap: BootstrapInfo
  initialLanguage: LanguageCode
  children: ReactNode
}): React.JSX.Element {
  const [prefs, setPrefs] = useState<Preferences>(initialPrefs)
  const [language, setLanguage] = useState<LanguageCode>(initialLanguage)
  const systemDark = useMediaQuery('(prefers-color-scheme: dark)')
  const systemReduce = useMediaQuery('(prefers-reduced-motion: reduce)')
  const themeResolved: ResolvedTheme = prefs.theme === 'system' ? (systemDark ? 'dark' : 'light') : prefs.theme
  const reduceMotion = prefs.reduceMotion || systemReduce

  useEffect(() => {
    const root = document.documentElement
    root.classList.toggle('theme-light', themeResolved === 'light')
    root.dataset.theme = themeResolved
    root.style.colorScheme = themeResolved
  }, [themeResolved])

  useEffect(() => {
    document.documentElement.dataset.reduceMotion = reduceMotion ? 'true' : 'false'
  }, [reduceMotion])

  useEffect(() => {
    applyLanguage(language)
    void window.grazing.setMenuLanguage(language)
  }, [language])

  const update = useCallback(async (patch: PreferencesPatch): Promise<Preferences> => {
    const result = await window.grazing.updatePrefs(patch)
    const next = unwrap(result)
    setPrefs(next)
    return next
  }, [])

  const value = useMemo<PrefsContextValue>(
    () => ({
      prefs,
      bootstrap,
      themeResolved,
      reduceMotion,
      language,
      update,
      setLanguageUi: setLanguage
    }),
    [prefs, bootstrap, themeResolved, reduceMotion, language, update]
  )

  return <PrefsContext.Provider value={value}>{children}</PrefsContext.Provider>
}
