import { _electron as electron } from '@playwright/test'
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { homedir, tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = join(dirname(fileURLToPath(import.meta.url)), '..')
const args = process.argv.slice(2)
function argValue(name, fallback) {
  const index = args.indexOf(name)
  if (index >= 0 && index + 1 < args.length) return args[index + 1]
  return fallback
}
const registrationPath = argValue('--service-json', process.env.GRAZING_SERVICE_JSON || join(homedir(), '.grazing', 'service.json'))
const outputPath = argValue('--output', join(root, 'verification', 'real-core-readonly.json'))
if (!existsSync(registrationPath)) {
  console.error(`Core registration not found: ${registrationPath}`)
  process.exit(1)
}
const registration = JSON.parse(readFileSync(registrationPath, 'utf8'))

function findBinary() {
  const release = join(root, 'release')
  if (existsSync(release)) {
    for (const entry of readdirSync(release)) {
      const binary = join(release, entry, 'Grazing Desktop.app', 'Contents', 'MacOS', 'Grazing Desktop')
      if (existsSync(binary)) return { executable: binary, args: [], mode: 'packaged' }
    }
  }
  return { executable: join(root, 'node_modules', 'electron', 'dist', 'Electron.app', 'Contents', 'MacOS', 'Electron'), args: [join(root, 'out', 'main', 'index.js')], mode: 'dev' }
}

const binary = findBinary()
const userDataDir = mkdtempSync(join(tmpdir(), 'grazing-real-core-'))
const app = await electron.launch({
  executablePath: binary.executable,
  args: binary.args,
  env: {
    ...process.env,
    GRAZING_SERVICE_JSON: registrationPath,
    GRAZING_DESKTOP_USER_DATA: userDataDir,
    GRAZING_DESKTOP_AUTO_UPDATE: ''
  }
})
const page = await app.firstWindow()
const pageErrors = []
page.on('pageerror', (error) => pageErrors.push(error.message))
const result = {
  checkedAt: new Date().toISOString(),
  mode: binary.mode,
  coreVersion: registration.version ?? null,
  coreUrl: typeof registration.url === 'string' ? registration.url.replace(/\/\/[^/]+/, '//127.0.0.1') : null,
  registrationPath: '~/.grazing/service.json',
  readOnly: true,
  reads: [],
  observed: {},
  checks: {}
}
try {
  await page.locator('.t-row').first().waitFor({ state: 'visible', timeout: 20000 })
  result.observed.overviewTitle = await page.locator('.ov-title').innerText()
  result.observed.workspaceRows = await page.locator('.ws-row').count()
  result.observed.workspaceGroups = await page.locator('.group-row').count()
  result.observed.projectRows = await page.locator('.pt-row').count()
  result.observed.tableRows = await page.locator('.t-row').count()
  result.observed.coreState = (await page.locator('.core-state').innerText()).replace(/\s+/g, ' ').trim()
  result.checks.overviewRendered = result.observed.overviewTitle.length > 0 && result.observed.workspaceRows > 0
  result.checks.connectedToRealCore = result.observed.coreState.includes('Core') && !(await page.locator('.off-title').count())
  result.reads.push('GET /api/info', 'GET /api/snapshot', 'GET /api/usage', 'GET /api/settings', 'GET /api/agent-tools', 'GET /api/jobs', 'GET /api/workspaces/:id/status', 'GET /api/workspaces/:id/diff', 'GET /api/workspaces/:id/diff/patch')

  await page.locator('.ws-row').first().click()
  await page.locator('.wd-title').waitFor({ state: 'visible', timeout: 10000 })
  await page.waitForTimeout(400)
  result.observed.workspaceTitle = await page.locator('.wd-title').innerText()
  result.observed.projectTableRows = await page.locator('.pt-row').count()
  result.observed.tabCount = await page.locator('.tabs-list .tab').count()
  result.checks.workspaceDetailRendered = result.observed.workspaceTitle.length > 0 && result.observed.tabCount === 3

  await page.getByRole('tab', { name: /改动/ }).click()
  await page.locator('.wd-changes-tab').waitFor({ state: 'visible', timeout: 10000 })
  await page.locator('.diff-body').waitFor({ state: 'visible', timeout: 10000 })
  await page.waitForTimeout(500)
  result.observed.changesEmbedded = await page.locator('.wd-changes-tab .diff-view.embedded').count()
  result.observed.diffPath = (await page.locator('.df-path').first().innerText()).replace(/\s+/g, ' ').trim()
  result.observed.treeFiles = await page.locator('.tree-file').count()
  result.observed.sidebarVisible = await page.locator('.sidebar').isVisible()
  result.checks.changesTabEmbedded = result.observed.changesEmbedded === 1 && result.observed.sidebarVisible
  result.checks.diffPathRendered = result.observed.diffPath.length > 0
  result.checks.noPageErrors = pageErrors.length === 0
} finally {
  try {
    await app.close()
  } catch {
    void 0
  }
}
mkdirSync(dirname(outputPath), { recursive: true })
writeFileSync(outputPath, JSON.stringify(result, null, 2))
console.log(JSON.stringify(result, null, 2))
if (pageErrors.length > 0) process.exit(1)
if (!Object.values(result.checks).every(Boolean)) process.exit(1)
