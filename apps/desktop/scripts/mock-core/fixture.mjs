import { readFileSync } from 'node:fs'
import { basename } from 'node:path'

export const MOCK_VERSION = '0.11.1'

export const MOCK_PROJECTS = {
  process: ['bupt_hr_1105', 'master', 'feat/tag-labels'],
  'web-table-ssr': ['bupt_hr_1105', 'master', 'develop'],
  'zhilin-agent': ['zhilin_master', 'main', 'release']
}

export const MOCK_SCAN_BRANCH = {
  process: 'master',
  'web-table-ssr': 'bupt_hr_1105',
  'zhilin-agent': 'zhilin_master'
}

export function loadFixture(path) {
  return JSON.parse(readFileSync(path, 'utf8'))
}

export function clone(value) {
  return JSON.parse(JSON.stringify(value))
}

export function hashId(value) {
  let hash = 2166136261
  for (let index = 0; index < value.length; index += 1) {
    hash ^= value.charCodeAt(index)
    hash = Math.imul(hash, 16777619)
  }
  return (hash >>> 0).toString(16).padStart(8, '0') + 'abcd'
}

export function buildScan(directory) {
  return {
    directory,
    projects: Object.keys(MOCK_PROJECTS).map((name, index) => ({
      name,
      path: `${directory.replace(/\/+$/, '')}/${name}`,
      branch: MOCK_SCAN_BRANCH[name],
      changes: index === 1 ? 2 : 0,
      has_commits: true
    }))
  }
}

export function buildBranches(projects) {
  const branches = {}
  for (const project of projects) {
    branches[project] = MOCK_PROJECTS[project] ?? ['main']
  }
  return { branches }
}

export function buildSuggest() {
  return { names: ['feat-browser-sdk-origin', 'feat-cloud-browser-handoff', 'feat-sdk-integration'] }
}

export function buildPreviewFromRequest(snapshot, request, extraConflicts) {
  const conflicts = clone(extraConflicts ?? [])
  const directory = request.directory.replace(/\/+$/, '')
  const projectsInput = Array.isArray(request.projects) ? request.projects : []
  if (request.mode === 'add') {
    const workspace = snapshot.workspaces.find(
      (item) => item.reference === request.workspace || item.id === request.workspace || item.name === request.workspace
    )
    if (!workspace) {
      const error = new Error(`workspace ${request.workspace ?? ''} does not exist`)
      error.code = 'workspace_not_found'
      error.status = 404
      throw error
    }
    const projects = []
    for (const entry of projectsInput) {
      const branchExists = (MOCK_PROJECTS[entry.name] ?? []).includes(workspace.branch)
      if (branchExists) {
        conflicts.push({
          code: 'branch_exists',
          project: entry.name,
          branch: workspace.branch,
          path: null,
          message: `branch ${workspace.branch} already exists in ${entry.name}`
        })
      }
      if (!(MOCK_PROJECTS[entry.name] ?? []).includes(entry.base)) {
        conflicts.push({
          code: 'base_missing',
          project: entry.name,
          branch: entry.base,
          path: null,
          message: `branch ${entry.base} does not exist in ${entry.name}`
        })
      }
      if (workspace.projects.some((project) => project.name === entry.name)) {
        conflicts.push({
          code: 'project_in_workspace',
          project: entry.name,
          branch: null,
          path: null,
          message: `project ${entry.name} is already in the workspace`
        })
      }
      projects.push({
        name: entry.name,
        base: entry.base,
        branch: workspace.branch,
        worktree: `${workspace.path}/${entry.name}`,
        branch_exists: branchExists
      })
    }
    return {
      workspace: workspace.reference,
      id: workspace.id,
      path: workspace.path,
      branch: workspace.branch,
      intent: workspace.intent ?? null,
      agents: null,
      projects,
      conflicts
    }
  }
  const name = (request.name ?? '').trim()
  if (name.length === 0) {
    const error = new Error('missing workspace name')
    error.code = 'invalid_argument'
    error.status = 400
    throw error
  }
  const group = basename(directory) || 'workspace'
  const reference = `${group}/${name}`
  const path = `/Users/wuhongbin/.grazing/workspace/${group}/${name}`
  const id = hashId(reference)
  if (snapshot.workspaces.some((workspace) => workspace.reference === reference || workspace.id === id)) {
    conflicts.push({
      code: 'workspace_id_exists',
      project: null,
      branch: null,
      path,
      message: `workspace id ${id} already exists; choose another workspace name`
    })
  }
  const projects = projectsInput.map((entry) => {
    const branchExists = (MOCK_PROJECTS[entry.name] ?? []).includes(name)
    if (!(MOCK_PROJECTS[entry.name] ?? []).includes(entry.base)) {
      conflicts.push({
        code: 'base_missing',
        project: entry.name,
        branch: entry.base,
        path: null,
        message: `branch ${entry.base} does not exist in ${entry.name}`
      })
    }
    if (branchExists) {
      conflicts.push({
        code: 'branch_exists',
        project: entry.name,
        branch: name,
        path: null,
        message: `branch ${name} already exists in ${entry.name}`
      })
    }
    return {
      name: entry.name,
      base: entry.base,
      branch: name,
      worktree: `${path}/${entry.name}`,
      branch_exists: branchExists
    }
  })
  return {
    workspace: reference,
    id,
    path,
    branch: name,
    intent: request.intent ?? null,
    agents: `/Users/wuhongbin/qilin/project/${group}/AGENTS.md`,
    projects,
    conflicts
  }
}

export function createWorkspaceFromJob(snapshot, request, args) {
  let name = args[1] ?? 'workspace'
  let directory = '.'
  let intent = null
  const entries = []
  for (let index = 2; index < args.length; index += 1) {
    const flag = args[index]
    if (flag === '--dir') directory = args[++index] ?? directory
    else if (flag === '--intent') intent = args[++index] ?? intent
    else if (flag === '--project') {
      const project = args[++index] ?? 'project'
      entries.push({ name: project, base: '' })
    } else if (flag === '--base') {
      const value = args[++index] ?? ''
      const split = value.indexOf('=')
      const projectName = split >= 0 ? value.slice(0, split) : value
      const base = split >= 0 ? value.slice(split + 1) : 'main'
      const existing = entries.find((entry) => entry.name === projectName)
      if (existing) existing.base = base
      else entries.push({ name: projectName, base })
    }
  }
  const group = basename(directory.replace(/\/+$/, '')) || 'workspace'
  const reference = `${group}/${name}`
  const existing = snapshot.workspaces.find((workspace) => workspace.reference === reference)
  if (existing) return { workspace: existing, created: false }
  const path = `/Users/wuhongbin/.grazing/workspace/${group}/${name}`
  const now = Math.floor(Date.now() / 1000)
  const workspace = {
    id: hashId(`${reference}-${Date.now()}`),
    reference,
    name,
    group,
    source: directory,
    path,
    branch: name,
    intent,
    agents: true,
    created_at: now,
    updated_at: now,
    projects: entries.map((entry) => ({
      name: entry.name,
      source: `${directory}/${entry.name}`,
      worktree: `${path}/${entry.name}`,
      base: entry.base || 'main',
      branch: name,
      changes: 0,
      present: true
    }))
  }
  snapshot.workspaces.push(workspace)
  return { workspace, created: true }
}

export function addProjectsFromJob(snapshot, request, args) {
  let workspaceTarget = ''
  let directory = ''
  const entries = []
  for (let index = 1; index < args.length; index += 1) {
    const flag = args[index]
    if (flag === '--workspace') workspaceTarget = args[++index] ?? ''
    else if (flag === '--dir') directory = args[++index] ?? ''
    else if (flag === '--project') {
      const project = args[++index] ?? 'project'
      entries.push({ name: project, base: '' })
    } else if (flag === '--base') {
      const value = args[++index] ?? ''
      const split = value.indexOf('=')
      const projectName = split >= 0 ? value.slice(0, split) : value
      const base = split >= 0 ? value.slice(split + 1) : 'main'
      const existing = entries.find((entry) => entry.name === projectName)
      if (existing) existing.base = base
      else entries.push({ name: projectName, base })
    }
  }
  const workspace = snapshot.workspaces.find((item) => item.reference === workspaceTarget || item.id === workspaceTarget)
  if (!workspace) return null
  if (!directory) directory = workspace.source
  for (const entry of entries) {
    if (workspace.projects.some((project) => project.name === entry.name)) continue
    workspace.projects.push({
      name: entry.name,
      source: `${directory.replace(/\/+$/, '')}/${entry.name}`,
      worktree: `${workspace.path}/${entry.name}`,
      base: entry.base || 'main',
      branch: workspace.branch,
      changes: 0,
      present: true
    })
  }
  workspace.updated_at = Math.floor(Date.now() / 1000)
  return workspace
}

export function emptyStatusFor(workspace) {
  const now = Math.floor(Date.now() / 1000)
  return {
    workspace: workspace.reference,
    id: workspace.id,
    branch: workspace.branch,
    intent: workspace.intent ?? null,
    source: workspace.source,
    path: workspace.path,
    summary: { projects: workspace.projects.length, missing: 0, dirty: 0, conflicts: 0, ahead: 0, behind: 0, unpushed: 0 },
    projects: workspace.projects.map((project) => ({
      name: project.name,
      source: project.source,
      worktree: project.worktree,
      branch: project.branch,
      base: project.base,
      present: true,
      dirty: 0,
      staged: 0,
      unstaged: 0,
      untracked: 0,
      conflicts: 0,
      ahead: 0,
      behind: 0,
      unpushed: 0,
      last_commit: { hash: hashId(project.name).repeat(2), subject: `chore(${project.name}): initial commit`, timestamp: now - 3600 },
      error: null,
      base_error: null
    }))
  }
}

export function buildRemovalPlanFor(workspace) {
  return {
    workspace: workspace.reference,
    id: workspace.id,
    branch: workspace.branch,
    path: workspace.path,
    present: true,
    projects: workspace.projects.map((project) => ({
      name: project.name,
      source: project.source,
      worktree: project.worktree,
      branch: project.branch,
      base: project.base,
      branch_exists: true,
      delete_branch: workspace.branch,
      changes: project.changes,
      unpushed: 0,
      unmerged: 0,
      present: true,
      branch_in_use: null,
      source_missing: false
    }))
  }
}

const LARGE_PROJECT = 'bench-repo'
const LARGE_FILE = 'src/services/cloud-browser/session-manager.ts'
const LARGE_PAIRS = 6670
const SMALL_FILES = 19
const SMALL_PAIRS = 175

export function buildLargeFixture() {
  const now = Math.floor(Date.now() / 1000)
  const path = '/Users/bench/.grazing/workspace/bench/feat-large-diff'
  const workspace = {
    id: 'be4c40000001',
    reference: 'bench/feat-large-diff',
    name: 'feat-large-diff',
    group: 'bench',
    source: '/Users/bench/grazing-bench/src',
    path,
    branch: 'feat-large-diff',
    intent: 'Large diff benchmark',
    agents: false,
    created_at: 1797338839,
    updated_at: 1797338839,
    projects: [
      {
        name: LARGE_PROJECT,
        source: '/Users/bench/grazing-bench/src/bench-repo',
        worktree: `${path}/${LARGE_PROJECT}`,
        base: 'main',
        branch: 'feat-large-diff',
        changes: 20,
        present: true
      }
    ]
  }
  const files = [
    { project: LARGE_PROJECT, path: LARGE_FILE, additions: LARGE_PAIRS, deletions: LARGE_PAIRS, binary: false }
  ]
  for (let index = 1; index <= SMALL_FILES; index += 1) {
    const number = String(index).padStart(2, '0')
    files.push({
      project: LARGE_PROJECT,
      path: `src/modules/module-${number}.ts`,
      additions: SMALL_PAIRS,
      deletions: SMALL_PAIRS,
      binary: false
    })
  }
  const status = {
    workspace: workspace.reference,
    id: workspace.id,
    branch: workspace.branch,
    intent: workspace.intent,
    source: workspace.source,
    path,
    summary: { projects: 1, missing: 0, dirty: 20, conflicts: 0, ahead: 2, behind: 12, unpushed: 3 },
    projects: [
      {
        name: LARGE_PROJECT,
        source: workspace.projects[0].source,
        worktree: workspace.projects[0].worktree,
        branch: workspace.branch,
        base: 'main',
        present: true,
        dirty: 20,
        staged: 0,
        unstaged: 20,
        untracked: 0,
        conflicts: 0,
        ahead: 2,
        behind: 12,
        unpushed: 3,
        last_commit: {
          hash: 'a1b2c3d4e5f60718',
          subject: 'feat(bench): synthetic large diff fixture for reader benchmarks',
          timestamp: now - 3600
        },
        error: null,
        base_error: null
      }
    ]
  }
  return { workspace, status, files }
}

export function buildLargePatch(filePath) {
  if (filePath === LARGE_FILE) {
    const lines = [
      `diff --git a/${filePath} b/${filePath}`,
      'index 1111111111..2222222222 100644',
      `--- a/${filePath}`,
      `+++ b/${filePath}`,
      `@@ -1,${LARGE_PAIRS} +1,${LARGE_PAIRS} @@`
    ]
    for (let index = 0; index < LARGE_PAIRS; index += 1) {
      lines.push(`-export const legacySessionRoute${index} = createRoute("session-${index}", ${index}, false)`)
    }
    for (let index = 0; index < LARGE_PAIRS; index += 1) {
      lines.push(`+export const sessionRoute${index} = createRoute("session-${index}", ${index}, true)`)
    }
    return `${lines.join('\n')}\n`
  }
  const match = /^src\/modules\/module-(\d+)\.ts$/.exec(filePath)
  const moduleNumber = match ? Number(match[1]) : 0
  const lines = [
    `diff --git a/${filePath} b/${filePath}`,
    'index 3333333333..4444444444 100644',
    `--- a/${filePath}`,
    `+++ b/${filePath}`,
    `@@ -1,${SMALL_PAIRS} +1,${SMALL_PAIRS} @@`
  ]
  for (let index = 0; index < SMALL_PAIRS; index += 1) {
    lines.push(`-export const module${moduleNumber}Item${index} = buildItem(${index}, false)`)
  }
  for (let index = 0; index < SMALL_PAIRS; index += 1) {
    lines.push(`+export const module${moduleNumber}Item${index} = buildItem(${index}, true)`)
  }
  return `${lines.join('\n')}\n`
}

export function buildWorktreeStatus(workspace, snapshotStatus) {
  return {
    files: snapshotStatus.files,
    errors: [],
    untracked: 0
  }
}

export { LARGE_PROJECT, LARGE_FILE }
