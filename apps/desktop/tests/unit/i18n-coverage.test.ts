import { describe, expect, it } from 'vitest'
import { readFileSync, readdirSync } from 'node:fs'
import { join } from 'node:path'
import { resources } from '../../src/renderer/src/i18n'

function flatten(value: unknown, prefix = '', out: Record<string, string> = {}): Record<string, string> {
  if (value && typeof value === 'object') {
    for (const [key, child] of Object.entries(value as Record<string, unknown>)) {
      flatten(child, prefix ? `${prefix}.${key}` : key, out)
    }
  } else {
    out[prefix] = String(value)
  }
  return out
}

const zh = flatten(resources['zh-CN'].translation)
const en = flatten(resources.en.translation)

function exists(keys: Record<string, string>, key: string): boolean {
  if (key in keys) return true
  return `${key}_one` in keys && `${key}_other` in keys
}

function walk(dir: string, files: string[] = []): string[] {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const path = join(dir, entry.name)
    if (entry.isDirectory()) walk(path, files)
    else if (/\.(ts|tsx)$/.test(entry.name)) files.push(path)
  }
  return files
}

describe('i18n coverage', () => {
  it('has identical key sets in zh-CN and English', () => {
    expect(Object.keys(zh).sort()).toEqual(Object.keys(en).sort())
    expect(Object.keys(zh).length).toBeGreaterThan(900)
  })

  it('defines every statically referenced translation key in both languages', () => {
    const root = join(process.cwd(), 'src/renderer/src')
    const files = walk(root).filter((file) => !file.includes('/i18n/'))
    const used = new Set<string>()
    for (const file of files) {
      const text = readFileSync(file, 'utf8')
      for (const match of text.matchAll(/\bt\(\s*'([^'\\]+)'/g)) used.add(match[1])
    }
    const dynamicKeys = [
      'workspace.activityStatusQueued',
      'workspace.activityStatusRunning',
      'workspace.activityStatusSucceeded',
      'workspace.activityStatusFailed',
      'workspace.activityStatusCancelled',
      'workspace.activityStatusInterrupted',
      'wizard.execStatusQueued',
      'wizard.execStatusRunning',
      'wizard.execStatusSucceeded',
      'wizard.execStatusFailed',
      'wizard.execStatusCancelled',
      'wizard.execStatusInterrupted',
      'shortcuts.groupGlobal',
      'shortcuts.groupLists',
      'shortcuts.groupDiff',
      'shortcuts.groupDialogs',
      'shortcuts.palette',
      'shortcuts.newWorkspace',
      'shortcuts.refresh',
      'shortcuts.fetch',
      'shortcuts.openChanges',
      'shortcuts.settings',
      'shortcuts.toggleSidebar',
      'shortcuts.switchWorkspace',
      'shortcuts.help',
      'shortcuts.closeWindow',
      'shortcuts.quit',
      'shortcuts.esc',
      'shortcuts.move',
      'shortcuts.moveVim',
      'shortcuts.homeEnd',
      'shortcuts.open',
      'shortcuts.focusFilter',
      'shortcuts.modeWorking',
      'shortcuts.modeStaged',
      'shortcuts.modeBase',
      'shortcuts.prevHunk',
      'shortcuts.nextHunk',
      'shortcuts.find',
      'shortcuts.wrap',
      'shortcuts.copy',
      'shortcuts.wizardNext',
      'shortcuts.wizardCancel'
    ]
    const missingZh = [...used, ...dynamicKeys].filter((key) => !exists(zh, key))
    const missingEn = [...used, ...dynamicKeys].filter((key) => !exists(en, key))
    expect(missingZh).toEqual([])
    expect(missingEn).toEqual([])
  })
})
