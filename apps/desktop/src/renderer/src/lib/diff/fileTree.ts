import type { FileEntry } from '@shared/types'

export interface TreeFile {
  kind: 'file'
  id: string
  name: string
  path: string
  project: string
  entry: FileEntry
}

export interface TreeDir {
  kind: 'dir'
  id: string
  name: string
  project: string
  path: string
  additions: number
  deletions: number
  children: TreeNode[]
}

export type TreeNode = TreeDir | TreeFile

export interface TreeProject {
  kind: 'project'
  id: string
  name: string
  additions: number
  deletions: number
  fileCount: number
  children: TreeNode[]
}

export function fileKey(project: string, path: string): string {
  return `${project}:${path}`
}

function compareText(left: string, right: string): number {
  const leftIterator = left[Symbol.iterator]()
  const rightIterator = right[Symbol.iterator]()
  for (;;) {
    const a = leftIterator.next()
    const b = rightIterator.next()
    if (a.done || b.done) return Number(a.done) - Number(b.done)
    const ac = a.value.codePointAt(0) ?? 0
    const bc = b.value.codePointAt(0) ?? 0
    if (ac !== bc) return ac - bc
  }
}

function buildDirChildren(files: FileEntry[], project: string): TreeNode[] {
  interface DirAccumulator {
    name: string
    path: string
    dirs: Map<string, DirAccumulator>
    files: TreeFile[]
  }
  const root: DirAccumulator = { name: '', path: '', dirs: new Map(), files: [] }
  for (const entry of files) {
    const segments = entry.path.split('/')
    let current = root
    for (let index = 0; index < segments.length - 1; index += 1) {
      const segment = segments[index]
      const dirPath = segments.slice(0, index + 1).join('/')
      let next = current.dirs.get(segment)
      if (!next) {
        next = { name: segment, path: dirPath, dirs: new Map(), files: [] }
        current.dirs.set(segment, next)
      }
      current = next
    }
    current.files.push({
      kind: 'file',
      id: `f:${project}:${entry.path}`,
      name: segments[segments.length - 1] ?? entry.path,
      path: entry.path,
      project,
      entry
    })
  }
  const convert = (accumulator: DirAccumulator, isRoot: boolean): { nodes: TreeNode[]; additions: number; deletions: number } => {
    let additions = 0
    let deletions = 0
    const dirNodes: TreeDir[] = []
    const dirNames = [...accumulator.dirs.keys()].sort(compareText)
    for (const name of dirNames) {
      const child = accumulator.dirs.get(name) as DirAccumulator
      const converted = convert(child, false)
      additions += converted.additions
      deletions += converted.deletions
      dirNodes.push({
        kind: 'dir',
        id: `d:${project}:${child.path}`,
        name: child.name,
        project,
        path: child.path,
        additions: converted.additions,
        deletions: converted.deletions,
        children: converted.nodes
      })
    }
    const fileNodes = [...accumulator.files].sort((a, b) => compareText(a.name, b.name))
    for (const file of fileNodes) {
      additions += file.entry.additions
      deletions += file.entry.deletions
    }
    const nodes = [...dirNodes, ...fileNodes]
    if (isRoot) return { nodes, additions, deletions }
    return { nodes, additions, deletions }
  }
  return convert(root, true).nodes
}

export function buildFileTree(
  projectNames: string[],
  files: FileEntry[],
  query: string,
  rangeProject: string | null
): { projects: TreeProject[]; visibleFiles: FileEntry[] } {
  const normalized = query.trim().toLowerCase()
  const filtered = files.filter((entry) => {
    if (rangeProject && entry.project !== rangeProject) return false
    if (!normalized) return true
    return entry.path.toLowerCase().includes(normalized) || entry.project.toLowerCase().includes(normalized)
  })
  const byProject = new Map<string, FileEntry[]>()
  const order: string[] = []
  for (const name of projectNames) {
    if (!order.includes(name)) order.push(name)
    byProject.set(name, [])
  }
  for (const entry of files) {
    if (!byProject.has(entry.project)) {
      byProject.set(entry.project, [])
      order.push(entry.project)
    }
  }
  for (const entry of filtered) {
    byProject.get(entry.project)?.push(entry)
  }
  const withFiles: TreeProject[] = []
  const emptyProjects: TreeProject[] = []
  for (const name of order) {
    const entries = byProject.get(name) ?? []
    if (entries.length === 0) {
      if (!rangeProject || rangeProject === name) {
        if (normalized && !name.toLowerCase().includes(normalized)) continue
        emptyProjects.push({ kind: 'project', id: `p:${name}`, name, additions: 0, deletions: 0, fileCount: 0, children: [] })
      }
      continue
    }
    const children = buildDirChildren(entries, name)
    let additions = 0
    let deletions = 0
    for (const entry of entries) {
      additions += entry.additions
      deletions += entry.deletions
    }
    withFiles.push({ kind: 'project', id: `p:${name}`, name, additions, deletions, fileCount: entries.length, children })
  }
  return { projects: [...withFiles, ...emptyProjects], visibleFiles: filtered }
}

export interface FlatNode {
  node: TreeNode | TreeProject
  depth: number
  parentId: string | null
  expandable: boolean
  expanded: boolean
}

export function flattenTree(projects: TreeProject[], collapsed: Set<string>): FlatNode[] {
  const flat: FlatNode[] = []
  const visit = (node: TreeNode | TreeProject, depth: number, parentId: string | null): void => {
    const expandable = node.kind === 'project' ? node.children.length > 0 : node.kind === 'dir'
    const expanded = expandable ? !collapsed.has(node.id) : false
    flat.push({ node, depth, parentId, expandable, expanded })
    if (!expanded) return
    if (node.kind === 'project' || node.kind === 'dir') {
      for (const child of node.children) visit(child, depth + 1, node.id)
    }
  }
  for (const project of projects) visit(project, 0, null)
  return flat
}

export function allExpandableIds(projects: TreeProject[]): string[] {
  const ids: string[] = []
  const visit = (node: TreeNode | TreeProject): void => {
    if (node.kind === 'project' && node.children.length > 0) ids.push(node.id)
    if (node.kind === 'dir') {
      ids.push(node.id)
      for (const child of node.children) visit(child)
    }
  }
  for (const project of projects) visit(project)
  return ids
}

export function visibleFilesFromTree(projects: TreeProject[]): FileEntry[] {
  const entries: FileEntry[] = []
  const visit = (node: TreeNode | TreeProject): void => {
    if (node.kind === 'file') {
      entries.push(node.entry)
      return
    }
    if (node.kind === 'project' || node.kind === 'dir') {
      for (const child of node.children) visit(child)
    }
  }
  for (const project of projects) visit(project)
  return entries
}
