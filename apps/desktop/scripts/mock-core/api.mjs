import { basename } from 'node:path'
import {
  MOCK_VERSION,
  buildBranches,
  buildLargePatch,
  buildPreviewFromRequest,
  buildRemovalPlanFor,
  buildScan,
  buildSuggest,
  clone
} from './fixture.mjs'
import { EMPTY_DIFF, originAllowed, readBody, sendError, sendJson } from './http.mjs'

function removalPlanFor(state, record) {
  const plan = clone(record.removalPlan)
  const variant = state.options.removalVariant
  if (variant === 'default') return plan
  if (variant === 'unpushed') {
    plan.projects = plan.projects.map((project, index) => ({
      ...project,
      changes: 0,
      unpushed: index === 0 ? 2 : 0,
      unmerged: index === 0 ? 3 : 0,
      branch_exists: true,
      delete_branch: plan.branch,
      branch_in_use: null,
      source_missing: false
    }))
    return plan
  }
  if (variant === 'source_missing') {
    plan.projects = plan.projects.map((project, index) => ({
      ...project,
      changes: 0,
      unpushed: 0,
      unmerged: 0,
      source_missing: index === 0,
      branch_in_use: null
    }))
    return plan
  }
  if (variant === 'branch_in_use') {
    plan.projects = plan.projects.map((project, index) => ({
      ...project,
      changes: 0,
      unpushed: 0,
      unmerged: 0,
      branch_in_use: index === 0 ? '/Users/bench/other-worktree' : null,
      source_missing: false
    }))
    return plan
  }
  if (variant === 'clean') {
    plan.projects = plan.projects.map((project) => ({ ...project, changes: 0, unpushed: 0, unmerged: 0 }))
    return plan
  }
  if (variant === 'missing') {
    plan.present = false
    plan.projects = plan.projects.map((project, index) => ({
      ...project,
      changes: 0,
      present: false,
      unpushed: index === 0 ? 2 : 0,
      unmerged: index === 0 ? 3 : 0,
      branch_exists: true,
      delete_branch: plan.branch,
      branch_in_use: index === 0 ? '/Users/bench/other-worktree' : null,
      source_missing: false
    }))
    return plan
  }
  return plan
}

export function createApiHandler({ getState, token, startedAt, jobs, requestShutdown }) {
  return async (req, res, url) => {
    const state = getState()
    const method = req.method ?? 'GET'
    const path = url.pathname
    let body = null
    if (method === 'POST' || method === 'PUT') {
      try {
        body = await readBody(req)
      } catch (error) {
        sendError(res, error.status ?? 400, error.code ?? 'invalid_body', error.message)
        return
      }
    }
    if (path !== '/api/events') {
      state.requests.push({ method, path: path + url.search, body, at: Date.now() })
    }
    if (state.options.outage) {
      sendError(res, 503, 'core_unavailable', 'mock outage')
      return
    }
    if (method === 'GET' && (path === '/api/info' || path === '/api/health')) {
      if (path === '/api/health') sendJson(res, 200, { ok: true })
      else sendJson(res, 200, { version: state.options.infoVersion ?? MOCK_VERSION, pid: state.options.infoPid ?? process.pid, uptime_ms: Date.now() - startedAt })
      return
    }
    if (!originAllowed(req)) {
      sendError(res, 403, 'origin_not_allowed', 'cross-site requests are not allowed')
      return
    }
    if (req.headers.authorization !== `Bearer ${token}`) {
      sendError(res, 401, 'unauthorized', 'missing or invalid core token')
      return
    }
    if (method === 'POST' && path === '/api/shutdown') {
      sendJson(res, 200, { ok: true })
      requestShutdown()
      return
    }
    if (method === 'GET' && path === '/api/snapshot') {
      sendJson(res, 200, { workspaces: state.options.snapshotEmpty ? [] : state.snapshot.workspaces, warnings: state.options.warnings })
      return
    }
    if (method === 'GET' && path === '/api/usage') {
      sendJson(res, 200, state.usage)
      return
    }
    if (path === '/api/settings') {
      if (method === 'GET') {
        sendJson(res, 200, state.settings)
        return
      }
      if (method === 'PUT') {
        if (state.options.settingsFail) {
          sendError(res, 500, 'settings_write_failed', 'mock settings write failed')
          return
        }
        const language = body?.language
        if (language !== 'en' && language !== 'zh-CN') {
          sendError(res, 400, 'invalid_language', 'unknown language')
          return
        }
        state.settings = { settings: { version: 1, language }, effective_language: language, warnings: [] }
        sendJson(res, 200, state.settings)
        return
      }
    }
    if (method === 'GET' && path === '/api/update') {
      sendJson(res, 200, { current: '1.0.0', latest: null, available: false, url: null })
      return
    }
    if (method === 'POST' && path === '/api/update/check') {
      sendJson(res, 200, { current: '1.0.0', latest: null, available: false, url: null })
      return
    }
    if (method === 'GET' && path === '/api/agent-tools') {
      const tools = clone(state.agentTools.tools)
      if (state.options.orcaUnavailable) {
        for (const tool of tools) {
          tool.available = false
          tool.reason = 'Orca was not found; install it or set GRAZING_ORCA'
        }
      }
      sendJson(res, 200, { tools })
      return
    }
    if (method === 'POST' && path === '/api/agent-tools/preview') {
      const name = String(body?.name ?? '').trim() || basename(String(body?.path ?? ''))
      sendJson(res, 200, {
        tool: body?.tool ?? 'orca',
        path: body?.path ?? '',
        name,
        action: state.options.attachReuse ? 'reuse' : 'create',
        existing_id: state.options.attachReuse ? 'orca-existing-1' : null,
        existing_name: state.options.attachReuse ? name : null
      })
      return
    }
    if (method === 'POST' && path === '/api/agent-tools/attach') {
      if (state.options.attachFail) {
        sendError(res, 500, 'orca_attach_failed', 'Orca repo add failed: permission denied')
        return
      }
      sendJson(res, 200, { tool: body?.tool ?? 'orca', path: body?.path ?? '', name: body?.name ?? '', id: 'orca-repo-42', detail: null })
      return
    }
    if (method === 'POST' && path === '/api/agent-tools/open') {
      if (state.options.openFail) {
        sendError(res, 500, 'orca_open_failed', 'Orca window open failed')
        return
      }
      sendJson(res, 200, { tool: body?.tool ?? 'orca', path: body?.path ?? '', method: 'activate' })
      return
    }
    if (method === 'POST' && path === '/api/scan') {
      const directory = String(body?.directory ?? '').trim()
      if (!directory || directory.includes('missing')) {
        sendError(res, 400, 'directory_not_found', `directory does not exist: ${directory}`)
        return
      }
      if (directory.includes('empty')) {
        sendJson(res, 200, { directory, projects: [] })
        return
      }
      sendJson(res, 200, buildScan(directory))
      return
    }
    if (method === 'POST' && path === '/api/branches') {
      if (state.options.branchesError) {
        sendError(res, 500, 'branches_failed', 'mock branches failure')
        return
      }
      sendJson(res, 200, buildBranches(Array.isArray(body?.projects) ? body.projects : []))
      return
    }
    if (method === 'POST' && path === '/api/suggest') {
      if (String(body?.description ?? '').includes('fail')) {
        sendError(res, 500, 'model_not_configured', 'no model configured; run grazing model login')
        return
      }
      sendJson(res, 200, buildSuggest())
      return
    }
    if (method === 'POST' && path === '/api/build/preview') {
      try {
        const preview = buildPreviewFromRequest(state.snapshot, body ?? {}, state.options.buildConflicts)
        sendJson(res, 200, preview)
      } catch (error) {
        sendError(res, error.status ?? 500, error.code ?? 'preview_failed', error.message)
      }
      return
    }
    if (path === '/api/jobs' && method === 'GET') {
      sendJson(res, 200, { jobs: [...state.jobs.values()].map(jobs.publicJob) })
      return
    }
    if (path === '/api/jobs' && method === 'POST') {
      try {
        const job = jobs.createJob(body)
        sendJson(res, 202, job)
      } catch (error) {
        sendError(res, error.status ?? 500, error.code ?? 'job_failed', error.message)
      }
      return
    }
    const jobMatch = /^\/api\/jobs\/([^/]+)(?:\/(log|cancel))?$/.exec(path)
    if (jobMatch) {
      const job = state.jobs.get(jobMatch[1])
      if (!job) {
        sendError(res, 404, 'job_not_found', `job ${jobMatch[1]} does not exist`)
        return
      }
      if (jobMatch[2] === 'log' && method === 'GET') {
        sendJson(res, 200, { job: job.id, lines: state.jobLogs.get(job.id) ?? [] })
        return
      }
      if (jobMatch[2] === 'cancel' && method === 'POST') {
        try {
          sendJson(res, 200, jobs.cancelJob(job.id))
        } catch (error) {
          sendError(res, error.status ?? 500, error.code ?? 'cancel_failed', error.message)
        }
        return
      }
      if (!jobMatch[2] && method === 'GET') {
        sendJson(res, 200, jobs.publicJob(job))
        return
      }
    }
    const workspaceMatch = /^\/api\/workspaces\/([^/]+)(?:\/(status|diff\/patch|diff|removal-plan))?$/.exec(path)
    if (workspaceMatch && method === 'GET') {
      const id = workspaceMatch[1]
      const suffix = workspaceMatch[2] ?? ''
      const workspace = state.snapshot.workspaces.find((item) => item.id === id)
      const record = state.workspaces[id]
      if (!workspace || !record) {
        sendError(res, 404, 'workspace_not_found', `workspace ${id} does not exist`)
        return
      }
      if (suffix === 'status') {
        if (state.options.statusErrorId === id) {
          sendError(res, 500, 'status_failed', 'mock status failure')
          return
        }
        if (url.searchParams.get('fetch') === 'true' && state.options.fetchDelayMs > 0) {
          await new Promise((resolve) => setTimeout(resolve, state.options.fetchDelayMs))
        }
        sendJson(res, 200, record.status)
        return
      }
      if (suffix === 'diff') {
        const mode = url.searchParams.get('mode') ?? 'working'
        const errorSpec = state.options.diffError
        if (errorSpec && errorSpec.id === id && errorSpec.mode === mode) {
          sendError(res, 500, 'diff_failed', 'mock diff failure')
          return
        }
        const payload = record.diff?.[mode] ?? EMPTY_DIFF()
        if (state.options.binaryPath && payload.files.some((file) => file.path === state.options.binaryPath)) {
          sendJson(res, 200, {
            ...payload,
            files: payload.files.map((file) =>
              file.path === state.options.binaryPath ? { ...file, binary: true, additions: 0, deletions: 0 } : file
            )
          })
          return
        }
        sendJson(res, 200, payload)
        return
      }
      if (suffix === 'diff/patch') {
        const mode = url.searchParams.get('mode') ?? 'working'
        const project = url.searchParams.get('project') ?? ''
        const filePath = url.searchParams.get('path') ?? ''
        const errorSpec = state.options.patchError
        if (errorSpec && errorSpec.path === filePath && (!errorSpec.mode || errorSpec.mode === mode)) {
          sendError(res, 500, 'patch_failed', 'mock patch failure')
          return
        }
        if (state.options.oversizePath === filePath && (!mode || mode === 'working')) {
          const lines = [
            `diff --git a/${filePath} b/${filePath}`,
            'index 5555555555..6666666666 100644',
            `--- a/${filePath}`,
            `+++ b/${filePath}`,
            '@@ -1,26000 +1,26000 @@'
          ]
          for (let index = 0; index < 26000; index += 1) {
            lines.push(`-export const oversizedLegacyValue${index} = computeValue("${'x'.repeat(48)}", ${index})`)
          }
          for (let index = 0; index < 26000; index += 1) {
            lines.push(`+export const oversizedValue${index} = computeValue("${'y'.repeat(48)}", ${index})`)
          }
          sendJson(res, 200, { text: `${lines.join('\n')}\n` })
          return
        }
        if (state.large && project === state.large.workspace.projects[0].name && mode === 'working') {
          const exists = state.large.files.some((file) => file.path === filePath) || (state.workspaces[id]?.diff?.working?.files ?? []).some((file) => file.path === filePath)
          if (exists) {
            sendJson(res, 200, { text: buildLargePatch(filePath) })
            return
          }
        }
        const text = record.patches?.[`${mode}|${project}|${filePath}`]
        if (typeof text !== 'string') {
          sendError(res, 404, 'patch_unavailable', `no patch for ${mode} ${project} ${filePath}`)
          return
        }
        sendJson(res, 200, { text })
        return
      }
      if (suffix === 'removal-plan') {
        if (state.options.removalPlanError) {
          sendError(res, 500, 'removal_plan_failed', 'mock removal plan failure')
          return
        }
        if (!record.removalPlan) record.removalPlan = buildRemovalPlanFor(workspace)
        sendJson(res, 200, removalPlanFor(state, record))
        return
      }
    }
    if (path === '/api/events' && method === 'GET') {
      res.writeHead(200, {
        'Content-Type': 'text/event-stream',
        'Cache-Control': 'no-cache',
        Connection: 'keep-alive'
      })
      res.write('event: server.connected\ndata: {}\n\n')
      state.sseClients.add(res)
      const keepAlive = setInterval(() => {
        try {
          res.write(': keep-alive\n\n')
        } catch {
          void 0
        }
      }, 5000)
      req.on('close', () => {
        clearInterval(keepAlive)
        state.sseClients.delete(res)
      })
      return
    }
    sendError(res, 404, 'not_found', `route ${method} ${path} not found`)
  }
}
