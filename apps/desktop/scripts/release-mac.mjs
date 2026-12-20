import { spawnSync } from 'node:child_process'
import { existsSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = join(fileURLToPath(new URL('.', import.meta.url)), '..')
const args = process.argv.slice(2)
const checkOnly = args.includes('--check-only')

function present(name) {
  return typeof process.env[name] === 'string' && process.env[name].length > 0
}

const appleIdMode = present('APPLE_ID') && present('APPLE_APP_SPECIFIC_PASSWORD') && present('APPLE_TEAM_ID')
const keychainMode = present('APPLE_KEYCHAIN_PROFILE')
const apiKeyMode = present('APPLE_API_KEY') && present('APPLE_API_KEY_ID') && present('APPLE_API_ISSUER')
const notarizationReady = appleIdMode || keychainMode || apiKeyMode
const checks = {
  CSC_NAME: present('CSC_NAME'),
  notarizationCredentials: notarizationReady,
  GRAZING_DESKTOP_UPDATE_URL: present('GRAZING_DESKTOP_UPDATE_URL')
}

if (checkOnly) {
  console.log(JSON.stringify({ checks, ready: Object.values(checks).every(Boolean) }, null, 2))
  process.exit(Object.values(checks).every(Boolean) ? 0 : 1)
}

const missing = Object.entries(checks)
  .filter(([, ok]) => !ok)
  .map(([name]) => name)
if (missing.length > 0) {
  console.error(`missing required release environment: ${missing.join(', ')}`)
  process.exit(1)
}

const pkg = JSON.parse(readFileSync(join(root, 'package.json'), 'utf8'))
const updateUrl = process.env.GRAZING_DESKTOP_UPDATE_URL
const identity = process.env.CSC_NAME
const tempConfig = join(tmpdir(), `grazing-desktop-release-${process.pid}.yml`)
const yaml = [
  'appId: com.grazing.desktop',
  'productName: Grazing Desktop',
  'artifactName: Grazing-Desktop-${version}-${arch}-${ext}',
  'directories:',
  '  buildResources: build',
  '  output: release',
  'files:',
  '  - out/**/*',
  '  - package.json',
  'asar: true',
  'publish:',
  '  provider: generic',
  `  url: ${JSON.stringify(updateUrl)}`,
  'mac:',
  '  category: public.app-category.developer-tools',
  `  identity: ${JSON.stringify(identity)}`,
  '  hardenedRuntime: true',
  '  gatekeeperAssess: false',
  '  notarize: true',
  '  entitlements: build/entitlements.mac.plist',
  '  entitlementsInherit: build/entitlements.mac.plist',
  '  target:',
  '    - target: dmg',
  '      arch:',
  '        - arm64',
  '    - target: zip',
  '      arch:',
  '        - arm64',
  '  extendInfo:',
  '    NSHumanReadableCopyright: Grazing Desktop',
  '    LSMinimumSystemVersion: "13.0"'
].join('\n')

writeFileSync(tempConfig, yaml, 'utf8')

function run(command, commandArgs, env = {}) {
  const result = spawnSync(command, commandArgs, {
    cwd: root,
    stdio: 'inherit',
    env: { ...process.env, ...env }
  })
  if (result.status !== 0) throw new Error(`${command} ${commandArgs.join(' ')} failed with ${result.status}`)
}

try {
  run(join(root, 'node_modules', '.bin', 'electron-vite'), ['build'])
  run(join(root, 'node_modules', '.bin', 'electron-builder'), ['--mac', '--config', tempConfig, '--publish', 'never'])
  const appPath = join(root, 'release', 'mac-arm64', 'Grazing Desktop.app')
  const dmgPath = join(root, 'release', `Grazing-Desktop-${pkg.version}-arm64.dmg`)
  if (!existsSync(appPath)) throw new Error('release app not found')
  const signInfo = spawnSync('codesign', ['-dv', '--verbose=4', appPath], { encoding: 'utf8' })
  const details = `${signInfo.stdout}\n${signInfo.stderr}`
  if (!details.includes('Developer ID Application')) throw new Error('app is not signed with Developer ID Application')
  if (!details.includes('Runtime')) throw new Error('hardened runtime flag missing')
  run('codesign', ['--verify', '--deep', '--strict', '--verbose=2', appPath])
  run('xcrun', ['stapler', 'validate', appPath])
  run('spctl', ['-a', '-vv', '--type', 'execute', appPath])
  console.log(
    JSON.stringify(
      {
        appPath,
        dmgPath,
        dmgExists: existsSync(dmgPath),
        signed: 'Developer ID Application',
        hardenedRuntime: true,
        notarized: true,
        published: false
      },
      null,
      2
    )
  )
} finally {
  rmSync(tempConfig, { force: true })
}
