# grazing

Multi-project Git worktree workspaces.

`grazing` looks at a directory that contains several Git projects, lets you pick the ones you
want, and creates a workspace under `~/.grazing/workspace/<projects-dir>/<name>`. Every selected
project gets a new branch named `<name>`, based on the branch you choose for that project,
checked out in its own worktree inside the workspace. An `AGENTS.md` (or `agents.md`) in the
parent directory is copied to the workspace root. Later, `grazing add` puts more projects into
an existing workspace, and `grazing ws` lists the workspaces you have. Every workspace stores
its metadata in a hidden `.grazing.json` file.

```
~/Code/apps
├── AGENTS.md
├── api        (Git project)
└── web        (Git project)

        ↓  grazing create uo-work-tree --project api --project web

~/.grazing/workspace/apps/uo-work-tree
├── AGENTS.md
├── api        (branch uo-work-tree, based on api's chosen branch)
└── web        (branch uo-work-tree, based on web's chosen branch)
```

The projects directory name (`apps` above) groups workspaces, so different project directories
can use the same workspace name without colliding. Older workspaces stored directly under
`~/.grazing/workspace` are still listed.

Each workspace gets a `.grazing.json` file with its ID, parent projects directory, branch, and
the base branch of every project. `create` and `add` keep it up to date.

## Install

```bash
cargo install --path . --locked
```

## Commands

### doctor

Show the Git projects in a directory, with their current branch and status.

```bash
grazing doctor
grazing doctor --dir ~/Code/apps
grazing doctor --dir ~/Code/apps --json
```

```
directory  /Users/me/Code/apps

PROJECT  BRANCH  STATUS
api      main    clean
web      dev     2 changes
```

Directories that are not Git projects are not listed. Repositories without commits are shown
with the status `no commits`.

### create

Create a workspace with one worktree per selected project.

Interactive:

```bash
grazing create uo-work-tree --dir ~/Code/apps
```

`grazing` asks which projects to include, then asks for the base branch of each project with
fuzzy search.

Fully non-interactive:

```bash
grazing create uo-work-tree --dir ~/Code/apps \
  --project api --project web \
  --base api=main --base web=origin/release
```

When `--base` is omitted in a non-interactive run, each project's current branch is used.
Every project's new branch is named after the workspace, and `AGENTS.md` from the parent
directory is copied into the workspace root. The workspace name is also used as a directory
name, so it cannot contain path separators.

| Option | Description |
| --- | --- |
| `--dir <DIR>` | Directory that contains the projects. Defaults to `.`. |
| `-p, --project <NAME>` | Project to include. Repeat for several projects. |
| `-b, --base [PROJECT=]BRANCH` | Base branch for all projects, or `PROJECT=BRANCH` for one project. Repeatable. |
| `--skip-agents` | Do not copy `AGENTS.md` into the workspace. |
| `-y, --yes` | Skip the confirmation prompt. |
| `--json` | Print the result as JSON. |

Only Git projects are listed. Repositories without commits cannot be selected; make an initial
commit first. If a selected project already has a branch with the workspace name, `create`
aborts before changing anything. If creating a worktree fails, worktrees and branches created
by that run are rolled back.

### add

Add one or more projects to an existing workspace. The new worktrees use the workspace's
existing branch, and each project can use a different base branch.

```bash
grazing add --workspace apps/uo-work-tree --project db --base origin/main
```

A bare name works when it is unique across workspace groups. Run it from inside the workspace
to omit `--workspace`:

```bash
cd ~/.grazing/workspace/apps/uo-work-tree
grazing add --project db
```

The projects directory is inferred from the existing worktrees, so `--dir` is only needed when
the source projects moved. Without `--project`, an interactive picker lists the Git projects
that are not in the workspace yet.

| Option | Description |
| --- | --- |
| `-w, --workspace <NAME\|GROUP/NAME\|PATH>` | Workspace reference or path. A bare name works when unique. Omitted inside a workspace. |
| `--dir <DIR>` | Directory that contains the projects. Inferred from the workspace by default. |
| `-p, --project <NAME>` | Project to add. Repeat for several projects. |
| `-b, --base [PROJECT=]BRANCH` | Base branch for all projects, or `PROJECT=BRANCH` for one project. Repeatable. |
| `-y, --yes` | Skip the confirmation prompt. |
| `--json` | Print the result as JSON. |

If a project is already in the workspace, has no commits, or already has a branch with the
workspace branch name, `add` aborts before changing anything. If creating a worktree fails,
only the worktrees created by that run are rolled back.

### init

Initialize metadata for workspaces that do not have `.grazing.json` yet. `create` writes
metadata automatically; this is for workspaces created by older versions or with the file
removed.

```bash
grazing init
grazing init mind/mo-tree
grazing init <ID>
grazing init --force
```

Without a target, every workspace is checked. Existing metadata is skipped unless `--force`
is given. Base branches of existing projects are unknown after initialization and show up as
`-`; `--force` preserves bases and IDs that are already recorded.

Commands that modify a workspace require metadata. `grazing ws` still lists uninitialized
workspaces and prints a hint to run `grazing init`.

| Option | Description |
| --- | --- |
| `<ID\|GROUP/NAME\|NAME\|PATH>` | Workspace to initialize. Defaults to every workspace. |
| `-f, --force` | Rewrite existing or corrupt metadata. Known bases and IDs are preserved. |
| `--json` | Print the result as JSON. |

### ws

List the workspaces under `~/.grazing/workspace`, each with a stable ID.

```bash
grazing ws
grazing ws ls
grazing ws ls --json
grazing workspace
```

```
ID            PARENT  WORKSPACE    BRANCH        PROJECTS
8ac625bb85ed  apps    uo-work-tree  uo-work-tree  api, web
7627619b9546  apps    hotfix        hotfix        api
```

The ID is derived from the workspace reference (`parent/name`), so it stays the same between
runs and different groups can reuse a workspace name. A workspace whose worktrees are on
different branches shows all of them in the `BRANCH` column. Workspaces created by older
versions directly under `~/.grazing/workspace` are listed with `PARENT` set to `-`.

Workspaces without `.grazing.json` are marked uninitialized in `--json` output and produce a
warning in human output. Run `grazing init` to initialize them.

## Development

```bash
cargo run -- --help
cargo build
cargo test
```

Link the debug binary into `~/.cargo/bin` once:

```bash
cargo build
ln -sf "$PWD/target/debug/grazing" ~/.cargo/bin/grazing
```

Every `cargo build` updates the global `grazing` command automatically.

For a release build installed into `~/.cargo/bin`:

```bash
cargo install --path . --locked
```

## Distribution

- `cargo install grazing` once the crate is published to crates.io
- Homebrew via a tap: `brew install <you>/tap/grazing`
- GitHub Releases with a shell installer, automated with
  [`cargo-dist`](https://opensource.axo.dev/cargo-dist/)
