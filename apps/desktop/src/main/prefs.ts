import { existsSync, mkdirSync, readFileSync, renameSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import type { Preferences } from '@shared/types'
import type { PreferencesPatch } from '@shared/ipc'
import { preferencesSchema } from '@shared/schemas'

export const DEFAULT_PREFERENCES: Preferences = {
  version: 1,
  theme: 'dark',
  reduceMotion: true,
  restoreWindow: true,
  sidebarWidth: 248,
  sidebarCollapsed: false,
  windowBounds: null,
  lastView: { kind: 'overview' },
  lastWorkspaceId: null,
  recentCommands: [],
  lastLanguage: null
}

let baseDir = ''
let cache: Preferences = { ...DEFAULT_PREFERENCES }
let loadWarning: string | null = null

export function prefsPath(): string {
  return join(baseDir, 'preferences.json')
}

export function initPreferences(userDataDir: string): void {
  baseDir = userDataDir
  cache = { ...DEFAULT_PREFERENCES }
  loadWarning = null
  const path = prefsPath()
  if (!existsSync(path)) return
  try {
    const raw: unknown = JSON.parse(readFileSync(path, 'utf8'))
    const parsed = preferencesSchema.safeParse(raw)
    if (parsed.success) {
      cache = parsed.data
      return
    }
    const record = typeof raw === 'object' && raw !== null ? (raw as Record<string, unknown>) : {}
    cache = {
      ...DEFAULT_PREFERENCES,
      theme: record.theme === 'light' || record.theme === 'dark' || record.theme === 'system' ? record.theme : DEFAULT_PREFERENCES.theme,
      reduceMotion: typeof record.reduceMotion === 'boolean' ? record.reduceMotion : DEFAULT_PREFERENCES.reduceMotion,
      restoreWindow: typeof record.restoreWindow === 'boolean' ? record.restoreWindow : DEFAULT_PREFERENCES.restoreWindow,
      sidebarWidth:
        typeof record.sidebarWidth === 'number' && record.sidebarWidth >= 200 && record.sidebarWidth <= 320
          ? record.sidebarWidth
          : DEFAULT_PREFERENCES.sidebarWidth,
      sidebarCollapsed:
        typeof record.sidebarCollapsed === 'boolean' ? record.sidebarCollapsed : DEFAULT_PREFERENCES.sidebarCollapsed,
      recentCommands: Array.isArray(record.recentCommands)
        ? record.recentCommands.filter((item): item is string => typeof item === 'string').slice(0, 12)
        : [],
      lastWorkspaceId: typeof record.lastWorkspaceId === 'string' ? record.lastWorkspaceId : null,
      lastLanguage: record.lastLanguage === 'en' || record.lastLanguage === 'zh-CN' ? record.lastLanguage : null
    }
    loadWarning = '本地偏好文件格式无效，已使用默认值'
  } catch {
    cache = { ...DEFAULT_PREFERENCES }
    loadWarning = '本地偏好文件无法读取，已使用默认值'
  }
}

export function prefsLoadWarning(): string | null {
  return loadWarning
}

export function getPreferences(): Preferences {
  return cache
}

function persist(): void {
  const path = prefsPath()
  mkdirSync(dirname(path), { recursive: true })
  const temp = `${path}.${process.pid}.tmp`
  writeFileSync(temp, JSON.stringify(cache, null, 2), 'utf8')
  renameSync(temp, path)
}

export function updatePreferences(patch: PreferencesPatch): Preferences {
  const merged: Preferences = {
    ...cache,
    ...patch,
    version: 1
  }
  const parsed = preferencesSchema.safeParse(merged)
  if (!parsed.success) {
    throw Object.assign(new Error('偏好设置无效'), { code: 'invalid_preferences' })
  }
  cache = parsed.data
  persist()
  return cache
}

export function setWindowBounds(bounds: Preferences['windowBounds']): void {
  cache = { ...cache, windowBounds: bounds }
  try {
    persist()
  } catch {
    void 0
  }
}
