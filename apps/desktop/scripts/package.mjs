import { spawnSync } from 'node:child_process'
import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, renameSync, rmSync, statSync, symlinkSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = join(fileURLToPath(new URL('.', import.meta.url)), '..')
const releaseDir = join(root, 'release')

function run(command, args, env = {}) {
  const started = Date.now()
  const result = spawnSync(command, args, {
    cwd: root,
    stdio: 'inherit',
    env: { ...process.env, ...env }
  })
  if (result.status !== 0) {
    throw new Error(`${command} ${args.join(' ')} failed with ${result.status}`)
  }
  return Date.now() - started
}

function findApp(directory) {
  const stack = [directory]
  while (stack.length > 0) {
    const current = stack.pop()
    for (const entry of readdirSync(current, { withFileTypes: true })) {
      if (!entry.isDirectory()) continue
      const full = join(current, entry.name)
      if (entry.name.endsWith('.app')) return full
      stack.push(full)
    }
  }
  return null
}

rmSync(releaseDir, { recursive: true, force: true })
mkdirSync(releaseDir, { recursive: true })

const builderMs = run(
  join(root, 'node_modules', '.bin', 'electron-builder'),
  ['--mac', '--config', 'electron-builder.yml', '--publish', 'never'],
  { CSC_IDENTITY_AUTO_DISCOVERY: 'false', NODE_USE_ENV_PROXY: '1' }
)

const appPath = findApp(releaseDir)
if (!appPath) throw new Error('electron-builder did not produce a .app')

const signMs = run('codesign', [
  '--force',
  '--deep',
  '--sign',
  '-',
  '--options',
  'runtime',
  '--entitlements',
  join(root, 'build', 'entitlements.mac.plist'),
  appPath
])

const verify = spawnSync('codesign', ['--verify', '--deep', '--strict', '--verbose=2', appPath], {
  cwd: root,
  encoding: 'utf8'
})
if (verify.status !== 0) {
  throw new Error(`codesign verify failed: ${verify.stderr}`)
}
const details = spawnSync('codesign', ['-dv', '--verbose=4', appPath], { encoding: 'utf8' })
const signDetails = `${details.stdout}\n${details.stderr}`

const version = JSON.parse(readFileSync(join(root, 'package.json'), 'utf8')).version
const staging = join(releaseDir, 'dmg-staging')
rmSync(staging, { recursive: true, force: true })
mkdirSync(staging, { recursive: true })
cpSync(appPath, join(staging, 'Grazing Desktop.app'), { recursive: true, verbatimSymlinks: true })
symlinkSync('/Applications', join(staging, 'Applications'))
const dmgPath = join(releaseDir, `Grazing-Desktop-${version}-arm64.dmg`)
const tempDmg = join(tmpdir(), `Grazing-Desktop-${version}-arm64-${process.pid}.dmg`)
rmSync(tempDmg, { force: true })
const dmgMs = run('hdiutil', [
  'create',
  '-volname',
  'Grazing Desktop',
  '-srcfolder',
  staging,
  '-ov',
  '-format',
  'UDZO',
  tempDmg
])
renameSync(tempDmg, dmgPath)
rmSync(staging, { recursive: true, force: true })

const appSize = Number(spawnSync('du', ['-sk', appPath], { encoding: 'utf8' }).stdout.trim().split(/\s+/)[0]) * 1024
const dmgSize = statSync(dmgPath).size
const asarPath = join(appPath, 'Contents', 'Resources', 'app.asar')
const asarSize = existsSync(asarPath) ? statSync(asarPath).size : 0
const info = {
  appPath,
  dmgPath,
  appBytes: appSize,
  dmgBytes: dmgSize,
  asarBytes: asarSize,
  electronBuilderMs: builderMs,
  adhocSignMs: signMs,
  dmgCreateMs: dmgMs,
  codesignVerified: verify.status === 0,
  hardenedRuntime: signDetails.includes('Runtime'),
  signature: signDetails.includes('Signature=adhoc') ? 'adhoc' : 'unknown'
}
writeFileSync(join(releaseDir, 'package-info.json'), JSON.stringify(info, null, 2))
console.log(JSON.stringify(info, null, 2))
