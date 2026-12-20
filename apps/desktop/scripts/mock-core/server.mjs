import http from 'node:http'
import { randomBytes } from 'node:crypto'
import { writeFileSync, mkdirSync } from 'node:fs'
import { dirname } from 'node:path'
import {
  MOCK_VERSION,
  buildLargeFixture,
  buildRemovalPlanFor,
  clone,
  hashId,
  loadFixture
} from './fixture.mjs'
import { DEFAULT_OPTIONS, EMPTY_DIFF, readBody, sendError, sendJson } from './http.mjs'
import { createJobManager } from './jobs.mjs'
import { createApiHandler } from './api.mjs'

export function createMockCore({ fixturePath, benchDiff = false, token = randomBytes(24).toString('hex') }) {
  const fixture = loadFixture(fixturePath)
  const startedAt = Date.now()
  let state = null
  let server = null

  const resetState = () => {
    if (state) {
      for (const timers of state.jobTimers.values()) for (const timer of timers) clearTimeout(timer)
      for (const client of state.sseClients) {
        try {
          client.destroy()
        } catch {
          void 0
        }
      }
    }
    const workspaces = {}
    for (const [id, record] of Object.entries(fixture.workspaces)) {
      workspaces[id] = { ...clone(record), patches: clone(record.patches ?? {}) }
    }
    state = {
      snapshot: clone(fixture.snapshot),
      usage: clone(fixture.usage),
      settings: clone(fixture.settings),
      agentTools: clone(fixture.agentTools),
      workspaces,
      jobs: new Map(),
      jobLogs: new Map(),
      jobTimers: new Map(),
      jobSeq: 1,
      requests: [],
      sseClients: new Set(),
      options: { ...DEFAULT_OPTIONS, jobDelayMs: 320 },
      benchDiff,
      large: null,
      shuttingDown: false
    }
    if (benchDiff) {
      state.large = buildLargeFixture()
      state.snapshot.workspaces.push(state.large.workspace)
      state.workspaces[state.large.workspace.id] = {
        status: state.large.status,
        diff: { working: { files: state.large.files, errors: [], untracked: 0 }, staged: EMPTY_DIFF(), base: EMPTY_DIFF() },
        patches: {},
        removalPlan: buildRemovalPlanFor(state.large.workspace)
      }
    }
  }
  resetState()

  const broadcast = (type, data) => {
    const payload = `event: ${type}\ndata: ${JSON.stringify(data)}\n\n`
    for (const client of state.sseClients) {
      try {
        client.write(payload)
      } catch {
        void 0
      }
    }
  }

  const closeSse = () => {
    for (const client of state.sseClients) {
      try {
        client.destroy()
      } catch {
        void 0
      }
    }
    state.sseClients.clear()
  }

  const jobs = createJobManager({ getState: () => state, broadcast })
  const handleApi = createApiHandler({
    getState: () => state,
    token,
    startedAt,
    jobs,
    requestShutdown: () => {
      state.shuttingDown = true
      setTimeout(() => {
        closeSse()
        server?.close()
      }, 30)
    }
  })

  const handleControl = async (req, res, url) => {
    if (url.pathname === '/__mock/requests' && req.method === 'GET') {
      sendJson(res, 200, { requests: state.requests })
      return
    }
    if (url.pathname === '/__mock/state' && req.method === 'GET') {
      sendJson(res, 200, { options: state.options, jobs: [...state.jobs.values()].map(jobs.publicJob), settings: state.settings, snapshot: state.snapshot.warnings })
      return
    }
    if (url.pathname === '/__mock/control' && req.method === 'POST') {
      let body = null
      try {
        body = await readBody(req)
      } catch (error) {
        sendError(res, 400, error.code ?? 'invalid_body', error.message)
        return
      }
      const action = body?.action
      if (action === 'set') {
        if (!(body.key in state.options)) {
          sendError(res, 400, 'unknown_option', `unknown option ${body.key}`)
          return
        }
        state.options[body.key] = body.value
        if (body.key === 'outage' && body.value === true) closeSse()
        sendJson(res, 200, { ok: true, options: state.options })
        return
      }
      if (action === 'emit') {
        broadcast(String(body?.type ?? 'workspace.updated'), body?.data ?? {})
        sendJson(res, 200, { ok: true })
        return
      }
      if (action === 'outage') {
        state.options.outage = body?.value === true
        if (state.options.outage) closeSse()
        sendJson(res, 200, { ok: true, options: state.options })
        return
      }
      if (action === 'resetRequests') {
        state.requests = []
        sendJson(res, 200, { ok: true })
        return
      }
      if (action === 'dropStreams') {
        closeSse()
        sendJson(res, 200, { ok: true })
        return
      }
      if (action === 'reset') {
        resetState()
        sendJson(res, 200, { ok: true, options: state.options })
        return
      }
      sendError(res, 400, 'unknown_action', `unknown control action ${action}`)
      return
    }
    sendError(res, 404, 'not_found', 'mock control route not found')
  }

  server = http.createServer((req, res) => {
    const url = new URL(req.url ?? '/', 'http://127.0.0.1')
    if (url.pathname.startsWith('/__mock/')) {
      handleControl(req, res, url).catch((error) => sendError(res, 500, 'mock_error', error.message))
      return
    }
    if (url.pathname.startsWith('/api/')) {
      handleApi(req, res, url).catch((error) => {
        if (!res.headersSent) sendError(res, 500, 'mock_error', error.message)
        else res.end()
      })
      return
    }
    sendError(res, 404, 'not_found', 'route not found')
  })

  return {
    server,
    token,
    get state() {
      return state
    },
    async listen(port = 0) {
      await new Promise((resolve, reject) => {
        server.once('error', reject)
        server.listen(port, '127.0.0.1', () => resolve())
      })
      const address = server.address()
      const actualPort = typeof address === 'object' && address ? address.port : port
      return { port: actualPort, url: `http://127.0.0.1:${actualPort}` }
    },
    writeRegistration(registrationPath, extra = {}) {
      mkdirSync(dirname(registrationPath), { recursive: true })
      const address = server.address()
      const actualPort = typeof address === 'object' && address ? address.port : 0
      const url = `http://127.0.0.1:${actualPort}`
      const registration = {
        version: MOCK_VERSION,
        url,
        pid: process.pid,
        token,
        started_at: Math.floor(Date.now() / 1000),
        executable: process.execPath,
        ...extra
      }
      writeFileSync(registrationPath, JSON.stringify(registration, null, 2), 'utf8')
      return registration
    },
    resetState,
    close() {
      for (const timers of state.jobTimers.values()) for (const timer of timers) clearTimeout(timer)
      closeSse()
      return new Promise((resolve) => {
        if (!server.listening) {
          resolve()
          return
        }
        server.close(() => resolve())
      })
    }
  }
}

export { hashId }
