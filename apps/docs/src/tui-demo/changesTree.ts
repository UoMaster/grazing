import type { FileEntry } from './types';

export type ChangeTreeRow =
  | {
      kind: 'dir';
      key: string;
      title: string;
      label: string;
      depth: number;
      collapsed: boolean;
      files: number;
      additions: number;
      deletions: number;
    }
  | {
      kind: 'file';
      index: number;
      label: string;
      depth: number;
      additions: number;
      deletions: number;
      binary: boolean;
    };

type FileMeta = {
  index: number;
  additions: number;
  deletions: number;
  binary: boolean;
};

type DirNode = {
  label: string;
  key: string;
  title: string;
  dirs: Map<string, DirNode>;
  files: Map<string, FileMeta>;
  count: number;
  additions: number;
  deletions: number;
};

function makeNode(label: string, key: string, title: string): DirNode {
  return {
    label,
    key,
    title,
    dirs: new Map(),
    files: new Map(),
    count: 0,
    additions: 0,
    deletions: 0
  };
}

function insert(node: DirNode, project: string, dirs: string[], name: string, meta: FileMeta) {
  node.count += 1;
  node.additions += meta.additions;
  node.deletions += meta.deletions;
  const dir = dirs[0];
  if (dir === undefined) {
    node.files.set(name, meta);
    return;
  }
  const parentRel = node.key.startsWith(`${project}\0`) ? node.key.slice(project.length + 1) : '';
  const rel = parentRel ? `${parentRel}/${dir}` : dir;
  let child = node.dirs.get(dir);
  if (!child) {
    child = makeNode(dir, `${project}\0${rel}`, `${project}/${rel}`);
    node.dirs.set(dir, child);
  }
  insert(child, project, dirs.slice(1), name, meta);
}

function flatten(node: DirNode, depth: number, closed: Set<string>, rows: ChangeTreeRow[]) {
  let current = node;
  let label = node.label;
  while (depth > 0 && current.files.size === 0 && current.dirs.size === 1) {
    const child = current.dirs.values().next().value as DirNode | undefined;
    if (!child) break;
    label = `${label}/${child.label}`;
    current = child;
  }
  const collapsed = closed.has(current.key);
  rows.push({
    kind: 'dir',
    key: current.key,
    title: current.title,
    label,
    depth,
    collapsed,
    files: current.count,
    additions: current.additions,
    deletions: current.deletions
  });
  if (collapsed) return;
  for (const key of [...current.dirs.keys()].sort()) {
    flatten(current.dirs.get(key) as DirNode, depth + 1, closed, rows);
  }
  for (const key of [...current.files.keys()].sort()) {
    const meta = current.files.get(key) as FileMeta;
    rows.push({
      kind: 'file',
      index: meta.index,
      label: key,
      depth: depth + 1,
      additions: meta.additions,
      deletions: meta.deletions,
      binary: meta.binary
    });
  }
}

export function buildChangeTree(files: FileEntry[], collapsed: string[]): ChangeTreeRow[] {
  const closed = new Set(collapsed);
  const roots = new Map<string, DirNode>();
  files.forEach((file, index) => {
    const parts = file.path.split('/').filter(Boolean);
    if (parts.length === 0) return;
    const name = parts[parts.length - 1];
    const dirs = parts.slice(0, -1);
    let root = roots.get(file.project);
    if (!root) {
      root = makeNode(file.project, file.project, file.project);
      roots.set(file.project, root);
    }
    insert(root, file.project, dirs, name, {
      index,
      additions: file.additions,
      deletions: file.deletions,
      binary: Boolean(file.binary)
    });
  });
  const rows: ChangeTreeRow[] = [];
  for (const key of [...roots.keys()].sort()) {
    flatten(roots.get(key) as DirNode, 0, closed, rows);
  }
  return rows;
}
