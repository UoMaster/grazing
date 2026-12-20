import { _electron as electron, type ElectronApplication, type Page } from '@playwright/test'
import { mkdtempSync, mkdirSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { createMockCore } from '../../scripts/mock-core/server.mjs'

export interface MockInstance {
  url: string
  port: number
  token: string
  registrationPath: string
  control: (body: Record<string, unknown>) => Promise<unknown>
  requests: () => Promise<Array<{ method: string; path: string; body: unknown }>>
  state: () => unknown
  close: () => Promise<void>
  raw: ReturnType<typeof createMockCore>
}

export interface LaunchOptions {
  benchDiff?: boolean
  userDataDir?: string
  registrationPath?: string
  env?: Record<string, string>
  viewport?: { width: number; height: number; scale?: number }
  executablePath?: string
}

export interface LaunchedApp {
  app: ElectronApplication
  page: Page
  dir: string
  userDataDir: string
  mock: MockInstance | null
  errors: string[]
  close: () => Promise<void>
}

const fixturePath = join(process.cwd(), 'tests', 'fixtures', 'core-real.json')

export async function startMock(options: { benchDiff?: boolean; port?: number; registrationPath?: string; shortPath?: boolean } = {}): Promise<MockInstance> {
  const mock = createMockCore({ fixturePath, benchDiff: options.benchDiff === true })
  const info = await mock.listen(options.port ?? 0)
  const dir = mkdtempSync(join(tmpdir(), 'grazing-e2e-'))
  const registrationPath = options.registrationPath ?? join(options.shortPath ? '/tmp' : dir, options.shortPath ? `grazing-mock-${process.pid}` : 'service.json')
  if (options.shortPath) mkdirSync(registrationPath, { recursive: true })
  const registrationFile = options.shortPath ? join(registrationPath, 'service.json') : registrationPath
  mock.writeRegistration(registrationFile)
  const requests = async () => {
    const response = await fetch(`${info.url}/__mock/requests`)
    const data = (await response.json()) as { requests: Array<{ method: string; path: string; body: unknown }> }
    return data.requests
  }
  const control = async (body: Record<string, unknown>) => {
    const response = await fetch(`${info.url}/__mock/control`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(body)
    })
    return response.json()
  }
  const state = async () => {
    const response = await fetch(`${info.url}/__mock/state`)
    return response.json()
  }
  return {
    url: info.url,
    port: info.port,
    token: mock.token,
    registrationPath: registrationFile,
    control,
    requests,
    state,
    close: () => mock.close(),
    raw: mock
  }
}

export function writeRegistrationFile(path: string, port: number, options: { version?: string; pid?: number; token?: string } = {}): void {
  mkdirSync(join(path, '..'), { recursive: true })
  writeFileSync(
    path,
    JSON.stringify(
      {
        version: options.version ?? '0.11.1',
        url: `http://127.0.0.1:${port}`,
        pid: options.pid ?? process.pid,
        token: options.token ?? 'mock-token',
        started_at: Math.floor(Date.now() / 1000),
        executable: process.execPath
      },
      null,
      2
    )
  )
}

export async function launchApp(options: LaunchOptions = {}): Promise<LaunchedApp> {
  const dir = mkdtempSync(join(tmpdir(), 'grazing-app-'))
  const userDataDir = options.userDataDir ?? join(dir, 'userData')
  let mock: MockInstance | null = null
  let registrationPath = options.registrationPath
  if (!registrationPath) {
    mock = await startMock({ benchDiff: options.benchDiff })
    registrationPath = mock.registrationPath
  }
  const errors: string[] = []
  const executablePath = options.executablePath ?? process.env.GRAZING_E2E_EXECUTABLE
  const launchArgs = executablePath ? [] : [join(process.cwd(), 'out', 'main', 'index.js')]
  const app = await electron.launch({
    ...(executablePath ? { executablePath } : {}),
    args: launchArgs,
    env: {
      ...process.env,
      GRAZING_SERVICE_JSON: registrationPath,
      GRAZING_DESKTOP_USER_DATA: userDataDir,
      ...options.env
    }
  })
  const page = await app.firstWindow()
  page.on('pageerror', (error) => errors.push(`pageerror: ${error.message}`))
  page.on('console', (message) => {
    if (message.type() === 'error') errors.push(`console: ${message.text()}`)
  })
  const viewport = options.viewport ?? { width: 1512, height: 982 }
  await page.setViewportSize({ width: viewport.width, height: viewport.height })
  const close = async () => {
    try {
      await app.close()
    } catch {
      void 0
    }
    if (mock) await mock.close()
  }
  return { app, page, dir, userDataDir, mock, errors, close }
}

export async function waitForOverview(page: Page): Promise<void> {
  await page.locator('.t-row').first().waitFor({ state: 'visible', timeout: 15000 })
}

export async function openWorkspace(page: Page, index: number): Promise<void> {
  await page.locator('.ws-row').nth(index).click()
  await page.locator('.wd-title').waitFor({ state: 'visible' })
}

export async function openDiffFromDetail(page: Page): Promise<void> {
  await page.getByRole('button', { name: /打开改动/ }).first().click()
  await page.locator('.diff-body').waitFor({ state: 'visible' })
  await page.waitForTimeout(350)
}

export async function settle(page: Page, ms = 400): Promise<void> {
  await page.waitForTimeout(ms)
}
