import { BrowserWindow, app, nativeTheme, screen, session, type Rectangle } from 'electron'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'
import type { Preferences } from '@shared/types'
import { setWindowBounds } from './prefs'

export function devServerUrl(): string | null {
  const value = process.env.ELECTRON_RENDERER_URL
  return value && value.length > 0 ? value : null
}

function rendererFileUrl(): string {
  return pathToFileURL(join(__dirname, '../renderer/index.html')).toString()
}

export function isAllowedRendererUrl(url: string): boolean {
  const dev = devServerUrl()
  if (dev && (url === dev || url.startsWith(`${dev.replace(/\/$/, '')}/`) || url.startsWith(`${dev.replace(/\/$/, '')}#`))) {
    return true
  }
  const fileUrl = rendererFileUrl()
  return url === fileUrl || url.startsWith(`${fileUrl}#`) || url.startsWith(`${fileUrl}?`)
}

function isAllowedRequestUrl(url: string): boolean {
  if (url.startsWith('file:') || url.startsWith('blob:') || url.startsWith('data:') || url.startsWith('devtools:')) return true
  const dev = devServerUrl()
  if (dev) {
    const base = new URL(dev)
    try {
      const target = new URL(url)
      if (target.host !== base.host) return false
      const wsProtocol = base.protocol === 'https:' ? 'wss:' : 'ws:'
      return target.protocol === base.protocol || target.protocol === wsProtocol
    } catch {
      return false
    }
  }
  return false
}

export function applySessionSecurity(): void {
  const ses = session.defaultSession
  ses.setPermissionRequestHandler((_webContents, _permission, callback) => callback(false))
  ses.setPermissionCheckHandler(() => false)
  ses.setDisplayMediaRequestHandler((_request, callback) => callback({}))
  ses.webRequest.onBeforeRequest((details, callback) => {
    callback({ cancel: !isAllowedRequestUrl(details.url) })
  })
  ses.setSpellCheckerEnabled(false)
}

function backgroundColor(theme: Preferences['theme']): string {
  const dark = theme === 'dark' || (theme === 'system' && nativeTheme.shouldUseDarkColors)
  return dark ? '#0b0e0d' : '#eef0ec'
}

function clamp(value: number, min: number, max: number): number {
  if (max < min) return min
  return Math.min(Math.max(value, min), max)
}

function workingBounds(): Rectangle {
  const primary = screen.getPrimaryDisplay()
  return primary.workArea
}

export function initialBounds(prefs: Preferences): { bounds: Rectangle; maximized: boolean } {
  const work = workingBounds()
  const fallbackWidth = Math.min(1512, work.width)
  const fallbackHeight = Math.min(982, work.height)
  const fallback: Rectangle = {
    x: Math.round(work.x + (work.width - fallbackWidth) / 2),
    y: Math.round(work.y + (work.height - fallbackHeight) / 2),
    width: fallbackWidth,
    height: fallbackHeight
  }
  if (!prefs.restoreWindow || !prefs.windowBounds) return { bounds: fallback, maximized: false }
  const saved = prefs.windowBounds
  const width = clamp(Math.round(saved.width), 1180, Math.max(1180, work.width))
  const height = clamp(Math.round(saved.height), 760, Math.max(760, work.height))
  const x = saved.x === undefined ? fallback.x : Math.round(saved.x)
  const y = saved.y === undefined ? fallback.y : Math.round(saved.y)
  const visible =
    screen.getAllDisplays().some((display) => {
      const area = display.workArea
      const overlapX = Math.max(0, Math.min(x + width, area.x + area.width) - Math.max(x, area.x))
      const overlapY = Math.max(0, Math.min(y + height, area.y + area.height) - Math.max(y, area.y))
      return overlapX >= 240 && overlapY >= 160
    })
  if (!visible) return { bounds: fallback, maximized: false }
  return { bounds: { x, y, width, height }, maximized: saved.maximized === true }
}

export function createMainWindow(enableDevTools: boolean, prefs: Preferences): BrowserWindow {
  const { bounds, maximized } = initialBounds(prefs)
  const window = new BrowserWindow({
    ...bounds,
    minWidth: 1180,
    minHeight: 760,
    show: false,
    backgroundColor: backgroundColor(prefs.theme),
    title: 'Grazing Desktop',
    titleBarStyle: 'hiddenInset',
    trafficLightPosition: { x: 18, y: 19 },
    webPreferences: {
      preload: join(__dirname, '../preload/index.js'),
      contextIsolation: true,
      nodeIntegration: false,
      nodeIntegrationInWorker: false,
      sandbox: true,
      webSecurity: true,
      allowRunningInsecureContent: false,
      webviewTag: false,
      spellcheck: false,
      devTools: enableDevTools,
      backgroundThrottling: true
    }
  })
  window.webContents.setWindowOpenHandler(() => ({ action: 'deny' }))
  window.webContents.on('will-navigate', (event, url) => {
    if (!isAllowedRendererUrl(url)) event.preventDefault()
  })
  window.webContents.on('will-redirect', (event, url) => {
    if (!isAllowedRendererUrl(url)) event.preventDefault()
  })
  window.webContents.on('will-attach-webview', (event) => event.preventDefault())
  window.webContents.session.setPermissionRequestHandler((_wc, _permission, callback) => callback(false))
  window.once('ready-to-show', () => {
    if (maximized) window.maximize()
    window.show()
  })
  let saveTimer: NodeJS.Timeout | null = null
  const persistBounds = (): void => {
    if (window.isDestroyed()) return
    const normal = window.getNormalBounds()
    setWindowBounds({
      x: normal.x,
      y: normal.y,
      width: normal.width,
      height: normal.height,
      maximized: window.isMaximized()
    })
  }
  const schedulePersist = (): void => {
    if (saveTimer) clearTimeout(saveTimer)
    saveTimer = setTimeout(() => {
      saveTimer = null
      if (prefs.restoreWindow) persistBounds()
    }, 350)
  }
  window.on('resize', schedulePersist)
  window.on('move', schedulePersist)
  window.on('maximize', schedulePersist)
  window.on('unmaximize', schedulePersist)
  window.on('close', () => {
    if (saveTimer) clearTimeout(saveTimer)
    if (prefs.restoreWindow) persistBounds()
  })
  return window
}

export function loadRenderer(window: BrowserWindow): void {
  const dev = devServerUrl()
  if (dev) {
    void window.loadURL(dev)
    return
  }
  void window.loadFile(join(__dirname, '../renderer/index.html'))
}

export function setTrafficLightsVisible(window: BrowserWindow, visible: boolean): void {
  if (process.platform !== 'darwin') return
  try {
    window.setWindowButtonVisibility(visible)
  } catch {
    void 0
  }
}

export function appReadyTitle(): string {
  return app.name
}
