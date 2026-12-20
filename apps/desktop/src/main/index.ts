import { app, BrowserWindow, powerSaveBlocker, nativeTheme } from 'electron'
import { APP_VERSION, registerIpcHandlers, sendCoreEvent, sendStreamStatus } from './ipc'
import { initAutoUpdater } from './updater'
import { applySessionSecurity, createMainWindow, loadRenderer, setTrafficLightsVisible } from './window'
import { installMenu } from './menu'
import { getPreferences, initPreferences } from './prefs'
import { CoreEventStream } from './events'

const processStartWall = Date.now() - process.uptime() * 1000
const bench = process.env.GRAZING_DESKTOP_BENCH === '1'
const benchMode = process.env.GRAZING_DESKTOP_BENCH_MODE || 'full'
const runDir = process.env.GRAZING_DESKTOP_RUN_DIR || null

const userDataOverride = process.env.GRAZING_DESKTOP_USER_DATA
if (userDataOverride && userDataOverride.length > 0) {
  app.setPath('userData', userDataOverride)
}

app.enableSandbox()
const gotLock = app.requestSingleInstanceLock()
if (!gotLock) {
  app.quit()
}

let mainWindow: BrowserWindow | null = null
let windowReadyWall: number | null = null
let powerBlocker: number | null = null
let stream: CoreEventStream | null = null

app.on('second-instance', () => {
  if (mainWindow) {
    if (mainWindow.isMinimized()) mainWindow.restore()
    mainWindow.focus()
  }
})

function openWindow(): BrowserWindow {
  const prefs = getPreferences()
  const window = createMainWindow(!app.isPackaged || bench, prefs)
  mainWindow = window
  window.once('ready-to-show', () => {
    windowReadyWall = Date.now()
    if (process.platform === 'darwin') setTrafficLightsVisible(window, !prefs.sidebarCollapsed)
    if (bench) {
      window.setAlwaysOnTop(true, 'screen-saver')
      window.setVisibleOnAllWorkspaces(true, { visibleOnFullScreen: true })
      window.moveTop()
      window.focus()
      app.focus({ steal: true })
      if (powerBlocker === null) powerBlocker = powerSaveBlocker.start('prevent-display-sleep')
    }
  })
  window.on('closed', () => {
    if (mainWindow === window) mainWindow = null
  })
  loadRenderer(window)
  return window
}

function startStream(): void {
  stream = new CoreEventStream({
    onEvent: (event) => sendCoreEvent(event),
    onStatus: (status) => sendStreamStatus(status)
  })
  stream.start()
}

app.whenReady().then(() => {
  initPreferences(app.getPath('userData'))
  app.setAboutPanelOptions({
    applicationName: 'Grazing Desktop',
    applicationVersion: APP_VERSION,
    copyright: 'Grazing Desktop · 本机只读工作区检视台'
  })
  applySessionSecurity()
  installMenu(getPreferences().lastLanguage ?? 'zh-CN')
  registerIpcHandlers({
    getWindow: () => mainWindow,
    processStartWall,
    getWindowReadyWall: () => windowReadyWall,
    bench,
    benchMode,
    runDir
  })
  openWindow()
  startStream()
  initAutoUpdater()
}).catch(() => {
  app.exit(1)
})

app.on('activate', () => {
  if (!mainWindow) {
    openWindow()
  }
})

app.on('window-all-closed', () => {
  if (process.platform !== 'darwin') app.quit()
})

app.on('before-quit', () => {
  stream?.stop()
  stream = null
  if (powerBlocker !== null && powerSaveBlocker.isStarted(powerBlocker)) {
    powerSaveBlocker.stop(powerBlocker)
  }
  powerBlocker = null
})

nativeTheme.on('updated', () => {
  if (mainWindow && !mainWindow.isDestroyed() && getPreferences().theme === 'system') {
    mainWindow.setBackgroundColor(nativeTheme.shouldUseDarkColors ? '#0b0e0d' : '#eef0ec')
  }
})

process.on('uncaughtException', () => {
  app.exit(1)
})

process.on('unhandledRejection', () => {
  void 0
})
