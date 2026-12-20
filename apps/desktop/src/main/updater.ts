import { app } from 'electron'
import { sendCoreEvent } from './ipc'

export function initAutoUpdater(): void {
  if (!app.isPackaged) return
  if (process.env.GRAZING_DESKTOP_AUTO_UPDATE !== '1') return
  void import('electron-updater')
    .then(({ autoUpdater }) => {
      autoUpdater.autoDownload = false
      autoUpdater.autoInstallOnAppQuit = true
      autoUpdater.on('update-available', (info) => {
        sendCoreEvent({ type: 'update.available', data: { version: info.version } })
      })
      autoUpdater.checkForUpdates().catch(() => undefined)
    })
    .catch(() => undefined)
}
