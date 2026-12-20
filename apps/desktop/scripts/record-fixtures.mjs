import { readFileSync, writeFileSync, mkdirSync } from 'node:fs'
import { homedir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = join(fileURLToPath(new URL('.', import.meta.url)), '..')
const registrationPath = process.env.GRAZING_SERVICE_JSON || join(homedir(), '.grazing', 'service.json')
const outputPath = process.env.GRAZING_FIXTURE_OUTPUT || join(root, 'tests', 'fixtures', 'core-real.json')
const registration = JSON.parse(readFileSync(registrationPath, 'utf8'))

async function get(path) {
  const response = await fetch(`${registration.url}${path}`, {
    headers: { Authorization: `Bearer ${registration.token}`, Accept: 'application/json' }
  })
  const text = await response.text()
  let json = null
  try {
    json = text ? JSON.parse(text) : null
  } catch {
    json = null
  }
  if (!response.ok) {
    return { ok: false, status: response.status, error: json?.error ?? { code: 'http_error', message: text.slice(0, 200) } }
  }
  return { ok: true, data: json }
}

const modes = ['working', 'staged', 'base']
const fixture = {
  recordedAt: new Date().toISOString(),
  coreVersion: registration.version ?? '',
  info: (await get('/api/info')).data,
  snapshot: (await get('/api/snapshot')).data,
  usage: (await get('/api/usage')).data,
  settings: (await get('/api/settings')).data,
  agentTools: (await get('/api/agent-tools')).data,
  jobs: (await get('/api/jobs')).data ?? { jobs: [] },
  workspaces: {}
}

for (const workspace of fixture.snapshot?.workspaces ?? []) {
  const id = workspace.id
  const record = {
    status: (await get(`/api/workspaces/${id}/status`)).data,
    diff: {},
    patches: {},
    removalPlan: (await get(`/api/workspaces/${id}/removal-plan`)).data
  }
  for (const mode of modes) {
    const diff = await get(`/api/workspaces/${id}/diff?mode=${mode}`)
    record.diff[mode] = diff.ok ? diff.data : { files: [], errors: [], untracked: 0 }
    for (const file of record.diff[mode]?.files ?? []) {
      if (file.binary) continue
      const query = new URLSearchParams({ mode, project: file.project, path: file.path }).toString()
      const patch = await get(`/api/workspaces/${id}/diff/patch?${query}`)
      if (patch.ok) record.patches[`${mode}|${file.project}|${file.path}`] = patch.data.text
    }
  }
  fixture.workspaces[id] = record
}

mkdirSync(dirname(outputPath), { recursive: true })
writeFileSync(outputPath, JSON.stringify(fixture, null, 2), 'utf8')
const workspaceCount = fixture.snapshot?.workspaces?.length ?? 0
console.log(JSON.stringify({ outputPath, workspaceCount, bytes: readFileSync(outputPath).length }))
