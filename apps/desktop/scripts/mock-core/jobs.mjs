import { addProjectsFromJob, buildRemovalPlanFor, createWorkspaceFromJob, emptyStatusFor } from './fixture.mjs'
import { EMPTY_DIFF } from './http.mjs'

export function createJobManager({ getState, broadcast }) {
  const applyJobEffect = (job) => {
    const state = getState()
    const args = job.args
    if (args[0] === 'create') {
      const result = createWorkspaceFromJob(state.snapshot, job, args)
      if (!result.created) throw new Error('workspace already exists')
      const workspace = result.workspace
      state.workspaces[workspace.id] = {
        status: emptyStatusFor(workspace),
        diff: { working: EMPTY_DIFF(), staged: EMPTY_DIFF(), base: EMPTY_DIFF() },
        patches: {},
        removalPlan: buildRemovalPlanFor(workspace)
      }
      state.usage.disk.workspaces.push({ id: workspace.id, reference: workspace.reference, path: workspace.path, projects: workspace.projects.length, present: true, bytes: 1048576 })
      state.usage.workspaces = state.snapshot.workspaces.length
      state.usage.projects += workspace.projects.length
      return workspace.id
    }
    if (args[0] === 'add') {
      const workspace = addProjectsFromJob(state.snapshot, job, args)
      if (!workspace) throw new Error('workspace not found')
      const record = state.workspaces[workspace.id]
      if (record) {
        record.status = emptyStatusFor(workspace)
        record.removalPlan = buildRemovalPlanFor(workspace)
      }
      return workspace.id
    }
    if (args[0] === 'ws' && args[1] === 'rm') {
      const target = args[2]
      const workspace = state.snapshot.workspaces.find((item) => item.reference === target || item.id === target || item.name === target)
      if (!workspace) throw new Error('workspace not found')
      state.snapshot.workspaces = state.snapshot.workspaces.filter((item) => item.id !== workspace.id)
      delete state.workspaces[workspace.id]
      state.usage.workspaces = state.snapshot.workspaces.length
      return workspace.id
    }
    return null
  }

  const publicJob = (job) => ({
    id: job.id,
    client_id: job.client_id,
    workspace: job.workspace,
    title: job.title,
    status: job.status,
    pid: job.pid,
    started_at: job.started_at,
    finished_at: job.finished_at,
    exit_code: job.exit_code,
    error: job.error
  })

  const finishJob = (job, shouldFail) => {
    const state = getState()
    if (job.status !== 'running' && job.status !== 'queued') return
    const logs = state.jobLogs.get(job.id) ?? []
    if (shouldFail || state.options.jobFail) {
      job.status = 'failed'
      job.exit_code = 1
      job.error = 'mock_job_failed'
      logs.push({ stream: 'stderr', text: 'error: mock job failure' })
      job.finished_at = Date.now()
      job.pid = null
      state.jobLogs.set(job.id, logs)
      broadcast('job.finished', job)
      return
    }
    try {
      logs.push({ stream: 'stdout', text: 'applying changes…' })
      const workspaceId = applyJobEffect(job)
      job.status = 'succeeded'
      job.exit_code = 0
      job.finished_at = Date.now()
      job.pid = null
      logs.push({ stream: 'stdout', text: 'done' })
      state.jobLogs.set(job.id, logs)
      broadcast('job.finished', job)
      if (workspaceId) broadcast('workspace.updated', { id: workspaceId })
    } catch (error) {
      job.status = 'failed'
      job.exit_code = 1
      job.error = error.message
      job.finished_at = Date.now()
      job.pid = null
      logs.push({ stream: 'stderr', text: `error: ${error.message}` })
      state.jobLogs.set(job.id, logs)
      broadcast('job.finished', job)
    }
  }

  const createJob = (body) => {
    const state = getState()
    if (!body || !Array.isArray(body.args) || body.args.length === 0) {
      throw Object.assign(new Error('job args cannot be empty'), { status: 400, code: 'invalid_job' })
    }
    const workspaceKey = body.workspace ?? null
    if (workspaceKey) {
      for (const existing of state.jobs.values()) {
        if (existing.workspace === workspaceKey && (existing.status === 'queued' || existing.status === 'running')) {
          throw Object.assign(new Error(`workspace ${workspaceKey} already has a running job`), { status: 409, code: 'workspace_busy' })
        }
      }
    }
    const id = `job-${String(state.jobSeq++).padStart(3, '0')}`
    const job = {
      id,
      client_id: typeof body.client_id === 'number' ? body.client_id : null,
      workspace: workspaceKey,
      title: typeof body.title === 'string' && body.title.trim().length > 0 ? body.title : body.args.join(' '),
      status: 'queued',
      pid: null,
      started_at: Date.now(),
      finished_at: null,
      exit_code: null,
      error: null,
      args: body.args
    }
    state.jobs.set(id, job)
    state.jobLogs.set(id, [{ stream: 'stdout', text: `$ grazing ${body.args.join(' ')}` }])
    broadcast('job.queued', publicJob(job))
    const shouldFail = state.options.failNextJob
    if (shouldFail) state.options.failNextJob = false
    const delay = Math.max(60, Number(state.options.jobDelayMs) || 320)
    const timers = []
    timers.push(
      setTimeout(() => {
        if (job.status !== 'queued') return
        job.status = 'running'
        job.pid = 50000 + Math.floor(Math.random() * 1000)
        broadcast('job.started', publicJob(job))
        const logs = state.jobLogs.get(job.id) ?? []
        logs.push({ stream: 'stdout', text: 'scanning projects and preparing worktrees…' })
        state.jobLogs.set(job.id, logs)
        timers.push(setTimeout(() => finishJob(job, shouldFail), delay))
      }, 40)
    )
    state.jobTimers.set(id, timers)
    return publicJob(job)
  }

  const cancelJob = (id) => {
    const state = getState()
    const job = state.jobs.get(id)
    if (!job) throw Object.assign(new Error(`job ${id} does not exist`), { status: 404, code: 'job_not_found' })
    if (job.status !== 'queued' && job.status !== 'running') {
      throw Object.assign(new Error(`job ${id} is not running`), { status: 400, code: 'job_not_running' })
    }
    for (const timer of state.jobTimers.get(id) ?? []) clearTimeout(timer)
    job.status = 'cancelled'
    job.exit_code = 143
    job.error = 'cancelled'
    job.finished_at = Date.now()
    job.pid = null
    broadcast('job.finished', publicJob(job))
    return publicJob(job)
  }

  return { applyJobEffect, publicJob, finishJob, createJob, cancelJob }
}
