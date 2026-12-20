import { useEffect, useState } from 'react'
import { createRoot } from 'react-dom/client'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import * as Tooltip from '@radix-ui/react-tooltip'
import type { BootstrapInfo, LanguageCode, Preferences } from '@shared/types'
import './styles/index.css'
import './i18n'
import { applyLanguage, detectInitialLanguage } from './i18n'
import { setHomeDir } from './lib/paths'
import { errorParts } from './lib/api'
import { PrefsProvider } from './state/prefs'
import { ToastProvider } from './state/toasts'
import { CoreProvider } from './state/core'
import { App } from './App'
import { Spinner } from './components/ui'

const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      retry: false,
      refetchOnWindowFocus: false,
      refetchOnReconnect: false,
      staleTime: 0
    },
    mutations: {
      retry: false
    }
  }
})

interface LoadedState {
  bootstrap: BootstrapInfo
  prefs: Preferences
  language: LanguageCode
}

function AppRoot(): React.JSX.Element {
  const [state, setState] = useState<LoadedState | null>(null)
  const [fatal, setFatal] = useState<string | null>(null)

  useEffect(() => {
    let cancelled = false
    const load = async (): Promise<void> => {
      try {
        const [bootstrap, prefs] = await Promise.all([window.grazing.getBootstrap(), window.grazing.getPrefs()])
        if (cancelled) return
        setHomeDir(bootstrap.homeDir)
        const language = prefs.lastLanguage ?? detectInitialLanguage()
        applyLanguage(language)
        setState({ bootstrap, prefs, language })
      } catch (error) {
        if (cancelled) return
        const parts = errorParts(error)
        setFatal(`${parts.code} · ${parts.message}`)
      }
    }
    void load()
    return () => {
      cancelled = true
    }
  }, [])

  if (fatal) {
    return (
      <div className="boot-screen" role="alert">
        <div className="boot-title">Grazing Desktop</div>
        <div className="boot-desc">{fatal}</div>
      </div>
    )
  }
  if (!state) {
    return (
      <div className="boot-screen" role="status">
        <Spinner large />
      </div>
    )
  }

  return (
    <PrefsProvider initialPrefs={state.prefs} bootstrap={state.bootstrap} initialLanguage={state.language}>
      <ToastProvider>
        <CoreProvider>
          <Tooltip.Provider delayDuration={350} skipDelayDuration={200}>
            <App />
          </Tooltip.Provider>
        </CoreProvider>
      </ToastProvider>
    </PrefsProvider>
  )
}

const container = document.getElementById('root')
if (container) {
  createRoot(container).render(
    <QueryClientProvider client={queryClient}>
      <AppRoot />
    </QueryClientProvider>
  )
}
