import { spawn, spawnSync } from 'node:child_process'
import { accessSync, constants, existsSync } from 'node:fs'
import { homedir } from 'node:os'
import { join } from 'node:path'
import type { EnsureCoreResult, QuitResult } from '@shared/types'
import { CoreClientError, fetchInfo, readRegistration, registrationPath, shutdownCore } from './core'

function isExecutable(path: string): boolean {
  try {
    if (!existsSync(path)) return false
    accessSync(path, constants.X_OK)
    return true
  } catch {
    return false
  }
}

function whichGrazing(): string | null {
  const pathVar = process.env.PATH ?? ''
  const dirs = pathVar.split(':').filter(Boolean)
  const extra = [join(homedir(), '.cargo', 'bin'), '/opt/homebrew/bin', '/usr/local/bin', '/usr/bin']
  const seen = new Set<string>()
  for (const dir of [...dirs, ...extra]) {
    const candidate = join(dir, 'grazing')
    if (seen.has(candidate)) continue
    seen.add(candidate)
    if (isExecutable(candidate)) return candidate
  }
  return null
}

export function locateGrazingBinary(): string | null {
  const explicit = process.env.GRAZING_BIN
  if (explicit !== undefined && explicit.length > 0) {
    return isExecutable(explicit) ? explicit : null
  }
  try {
    const registration = readRegistration()
    if (registration.executable && isExecutable(registration.executable)) return registration.executable
  } catch {
    void 0
  }
  return whichGrazing()
}

export function hasRegisteredCore(): boolean {
  try {
    readRegistration()
    return true
  } catch {
    return false
  }
}

function sleep(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms))
}

function safeError(error: unknown, fallbackCode: string): { code: string; message: string } {
  if (error instanceof CoreClientError) return { code: error.code, message: error.message }
  if (error instanceof Error) return { code: fallbackCode, message: error.message }
  return { code: fallbackCode, message: '未知错误' }
}

export async function ensureCoreService(): Promise<EnsureCoreResult> {
  try {
    await fetchInfo()
    return { ok: true, error: null }
  } catch (error) {
    if (error instanceof CoreClientError && (error.code === 'core_registration_invalid' || error.code === 'core_too_large')) {
      return { ok: false, error: { code: error.code, message: error.message } }
    }
  }
  const binary = locateGrazingBinary()
  if (!binary) {
    return {
      ok: false,
      error: { code: 'grazing_binary_not_found', message: '找不到 grazing 可执行文件；请先安装 grazing 或设置 GRAZING_BIN' }
    }
  }
  let spawnError: string | null = null
  let exitCode: number | null = null
  const child = spawn(binary, ['service', 'start'], {
    detached: true,
    stdio: 'ignore',
    env: { ...process.env, NO_COLOR: '1' }
  })
  child.on('error', (error: NodeJS.ErrnoException) => {
    spawnError = error.code === 'EACCES' ? '没有执行 grazing 的权限' : `无法启动 grazing：${error.code ?? '未知错误'}`
  })
  child.on('exit', (code) => {
    exitCode = code ?? 1
  })
  child.unref()
  const deadline = Date.now() + 25000
  while (Date.now() < deadline) {
    if (spawnError) return { ok: false, error: { code: 'core_start_failed', message: spawnError } }
    try {
      await fetchInfo()
      return { ok: true, error: null }
    } catch {
      void 0
    }
    if (exitCode !== null && exitCode !== 0) {
      return { ok: false, error: { code: 'core_start_failed', message: `grazing service start 退出（状态码 ${exitCode}）` } }
    }
    await sleep(180)
  }
  return { ok: false, error: { code: 'core_start_timeout', message: '等待 grazing Core 启动超时（25 秒）' } }
}

export async function quitAndStopCore(): Promise<QuitResult> {
  try {
    await shutdownCore()
    return { ok: true, error: null }
  } catch (error) {
    return { ok: false, error: safeError(error, 'core_stop_failed') }
  }
}

export function registrationFileExists(): boolean {
  return existsSync(registrationPath())
}

export function processStopFallback(): void {
  try {
    const registration = readRegistration()
    if (registration.pid) process.kill(registration.pid, 'SIGTERM')
  } catch {
    void 0
  }
}

export function runServiceStatus(): string | null {
  const binary = locateGrazingBinary()
  if (!binary) return null
  const result = spawnSync(binary, ['service', 'status', '--json'], { encoding: 'utf8', timeout: 5000 })
  return result.status === 0 ? result.stdout : null
}
