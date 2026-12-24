use crate::data::DiffSnapshot;
use grazing_schema::FileStatus;
use std::collections::{BTreeMap, HashSet};

#[derive(Clone, Debug)]
pub enum TreeRow {
    Dir(DirRow),
    File(FileRow),
}

#[derive(Clone, Debug)]
pub struct DirRow {
    pub key: String,
    pub title: String,
    pub label: String,
    pub depth: usize,
    pub collapsed: bool,
    pub files: usize,
    pub additions: usize,
    pub deletions: usize,
}

#[derive(Clone, Debug)]
pub struct FileRow {
    pub index: usize,
    pub label: String,
    pub old_path: Option<String>,
    pub status: FileStatus,
    pub depth: usize,
    pub additions: usize,
    pub deletions: usize,
    pub binary: bool,
    pub too_large: bool,
}

impl TreeRow {
    pub fn depth(&self) -> usize {
        match self {
            TreeRow::Dir(dir) => dir.depth,
            TreeRow::File(file) => file.depth,
        }
    }

    pub fn file_index(&self) -> Option<usize> {
        match self {
            TreeRow::File(file) => Some(file.index),
            TreeRow::Dir(_) => None,
        }
    }
}

#[derive(Clone)]
struct FileMeta {
    index: usize,
    old_path: Option<String>,
    status: FileStatus,
    additions: usize,
    deletions: usize,
    binary: bool,
    too_large: bool,
}

struct Node {
    label: String,
    key: String,
    title: String,
    dirs: BTreeMap<String, Node>,
    files: BTreeMap<String, FileMeta>,
    count: usize,
    additions: usize,
    deletions: usize,
}

impl Node {
    fn new(label: String, key: String, title: String) -> Self {
        Node {
            label,
            key,
            title,
            dirs: BTreeMap::new(),
            files: BTreeMap::new(),
            count: 0,
            additions: 0,
            deletions: 0,
        }
    }
}

pub fn build(
    snapshot: Option<&DiffSnapshot>,
    project: Option<&str>,
    collapsed: &HashSet<String>,
) -> Vec<TreeRow> {
    let Some(snapshot) = snapshot else {
        return Vec::new();
    };
    let mut roots: BTreeMap<String, Node> = BTreeMap::new();
    let mut seen = HashSet::new();
    for (index, file) in snapshot
        .files
        .iter()
        .filter(|file| project.is_none_or(|project| file.project == project))
        .enumerate()
    {
        if !seen.insert((file.project.clone(), file.path.clone())) {
            continue;
        }
        let parts = file
            .path
            .split('/')
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>();
        let Some((name, dirs)) = parts.split_last() else {
            continue;
        };
        let meta = FileMeta {
            index,
            old_path: file.old_path.clone(),
            status: file.status,
            additions: file.additions,
            deletions: file.deletions,
            binary: file.binary,
            too_large: file.too_large,
        };
        let root = roots.entry(file.project.clone()).or_insert_with(|| {
            Node::new(
                file.project.clone(),
                file.project.clone(),
                file.project.clone(),
            )
        });
        insert(root, &file.project, dirs, name, meta);
    }
    let mut rows = Vec::new();
    for root in roots.values() {
        flatten(root, 0, collapsed, &mut rows);
    }
    rows
}

fn insert(node: &mut Node, project: &str, dirs: &[&str], name: &str, meta: FileMeta) {
    node.count += 1;
    node.additions += meta.additions;
    node.deletions += meta.deletions;
    let Some((dir, rest)) = dirs.split_first() else {
        node.files.insert(name.to_string(), meta);
        return;
    };
    let rel = relative_dir(&node.key, project, dir);
    let key = format!("{project}\0{rel}");
    let title = format!("{project}/{rel}");
    let child = node
        .dirs
        .entry((*dir).to_string())
        .or_insert_with(|| Node::new((*dir).to_string(), key, title));
    insert(child, project, rest, name, meta);
}

fn relative_dir(parent_key: &str, project: &str, dir: &str) -> String {
    let Some(parent) = parent_key
        .strip_prefix(project)
        .and_then(|rest| rest.strip_prefix('\0'))
    else {
        return dir.to_string();
    };
    if parent.is_empty() {
        dir.to_string()
    } else {
        format!("{parent}/{dir}")
    }
}

fn flatten(node: &Node, depth: usize, collapsed: &HashSet<String>, rows: &mut Vec<TreeRow>) {
    let mut current = node;
    let mut label = node.label.clone();
    while depth > 0 && current.files.is_empty() && current.dirs.len() == 1 {
        let Some(child) = current.dirs.values().next() else {
            break;
        };
        label.push('/');
        label.push_str(&child.label);
        current = child;
    }
    let closed = collapsed.contains(&current.key);
    rows.push(TreeRow::Dir(DirRow {
        key: current.key.clone(),
        title: current.title.clone(),
        label,
        depth,
        collapsed: closed,
        files: current.count,
        additions: current.additions,
        deletions: current.deletions,
    }));
    if closed {
        return;
    }
    for dir in current.dirs.values() {
        flatten(dir, depth + 1, collapsed, rows);
    }
    for (label, meta) in &current.files {
        rows.push(TreeRow::File(FileRow {
            index: meta.index,
            label: label.clone(),
            old_path: meta.old_path.clone(),
            status: meta.status,
            depth: depth + 1,
            additions: meta.additions,
            deletions: meta.deletions,
            binary: meta.binary,
            too_large: meta.too_large,
        }));
    }
}
