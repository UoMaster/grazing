# grazing

Multi-project Git worktree workspaces.

`grazing` looks at a directory that contains several Git projects, lets you pick the ones you
want, and creates a workspace under `~/.grazing/workspace/<name>`. Every selected project gets
a new branch named `<name>`, based on the branch you choose for that project, checked out in
its own worktree inside the workspace. An `AGENTS.md` (or `agents.md`) in the parent directory
is copied to the workspace root.

```
~/Code/apps
├── AGENTS.md
├── api        (Git project)
└── web        (Git project)

        ↓  grazing create uo-work-tree --project api --project web

~/.grazing/workspace/uo-work-tree
├── AGENTS.md
├── api        (branch uo-work-tree, based on api's chosen branch)
└── web        (branch uo-work-tree, based on web's chosen branch)
```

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
