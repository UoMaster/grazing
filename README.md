# grazing

Multi-project Git worktree workspaces.

`grazing` looks at a directory that contains several Git projects, lets you pick the ones you
want, and creates a workspace under `~/.grazing/workspace/<projects-dir>/<name>`. The branch
name can be typed directly or generated from a short description with DeepSeek. Every selected
project gets a new branch named `<name>`, based on the branch you choose for that project,
checked out in its own worktree inside the workspace. An `AGENTS.md` (or `agents.md`) in the
parent directory is copied to the workspace root. Later, `grazing add` puts more projects into
an existing workspace, `grazing remove` takes one out, `grazing projects` shows every project
across workspaces, and `grazing ws` lists the workspaces you have. All workspace metadata is
kept in a single `~/.grazing/workspace.json` registry, created automatically by the first
command.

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

All metadata lives in `~/.grazing/workspace.json`: workspace IDs, source directories, branches,
and the base branch of every project. There is no setup command; workspace commands create the
registry when it is missing. If the registry is lost, it is rebuilt from the workspace
directories (base branches and workspace intents cannot be recovered). The model config is
separate and is only created by `grazing model login`.

## Install

macOS and Linux, without a Rust toolchain:

```bash
curl -fsSL https://uomaster.github.io/grazing/install.sh | sh
```

The installer downloads the latest release from GitHub, verifies its SHA-256 checksum, and
puts `grazing` in `~/.local/bin`. Set `GRAZING_INSTALL_DIR` to install somewhere else. When
`~/.local/bin` is not on your `PATH`, the installer prints the line to add.

From source:

```bash
cargo install --path crates/grazing --locked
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

### model

Connect a model for AI branch names. DeepSeek is built in.

```bash
grazing model login
grazing model status
grazing model logout
```

`model login` asks for the provider, the API key, and the model. The key is verified with
DeepSeek, the available models are read from the API, and the result is written to
`~/.grazing/model.config.json` with mode `0600` on Unix. The default choice is
`deepseek-flash`, the fast non-thinking model used for branch names.

Non-interactive:

```bash
grazing model login --api-key "$DEEPSEEK_API_KEY" --model deepseek-flash
grazing model login --api-key "$DEEPSEEK_API_KEY" --model deepseek-v4-pro \
  --base-url https://api.deepseek.com
grazing model status --json
grazing model logout --json
```

`DEEPSEEK_API_KEY` is used when `--api-key` is omitted, and `DEEPSEEK_BASE_URL` is used when
`--base-url` is omitted. Use `--base-url` for a DeepSeek proxy or gateway that exposes both
`/models` and `/chat/completions`.

The key is stored in plain text in `~/.grazing/model.config.json`; the file is private to your
user, but it is still a secret. `model status` only shows a masked key. `model logout` removes
the provider and deletes the file when no providers remain. A custom `--base-url` receives your
API key; only use endpoints you trust.

Branch generation always sends `thinking: {"type": "disabled"}` so naming stays fast. It sends
the work description, project names, and existing branch names of the selected projects to the
configured endpoint.

### create

Create a workspace with one worktree per selected project.

Interactive:

```bash
grazing create --dir ~/Code/apps
```

`grazing` asks which projects to include, then asks what the branch does. Describe the work in
any language and press Enter. DeepSeek returns three branch names. Use the arrow keys or `1`-`3`
to choose one, Enter to confirm, `r` to regenerate, and `Tab` to type a name yourself. `Tab` in
manual mode returns to the previous step. If no model is configured, the prompt starts in
manual mode.

A name can also be supplied up front:

```bash
grazing create uo-work-tree --dir ~/Code/apps
```

Fully non-interactive:

```bash
grazing create uo-work-tree --dir ~/Code/apps \
  --project api --project web \
  --base api=main --base web=origin/release
```

Or let the model pick a name:

```bash
grazing create --describe "add passkey login" --pick 2 --dir ~/Code/apps \
  --project api --project web --base api=main --base web=main --yes
```

`--pick` is 1-based and defaults to 1 in a non-interactive run. `--describe` and a positional
name cannot be combined. Suggestions are normalized into valid branch names and names that
already exist in the selected projects are filtered out. The description is recorded as the
workspace intent (up to 2000 characters) and is shown by `grazing ws` and `grazing ws show`.

After the name, `grazing` asks for the base branch of each project with fuzzy search when
`--base` is not given. The base branch list shows five branches at a time and scrolls with the
arrow keys; the footer shows how many branches are above and below the visible window.

When `--base` is omitted in a non-interactive run, each project's current branch is used.
Every project's new branch is named after the workspace, and `AGENTS.md` from the parent
directory is copied into the workspace root. The workspace name is also used as a directory
name, so it cannot contain path separators.

| Option | Description |
| --- | --- |
| `--describe <TEXT>` | Describe the work and generate three branch names with the configured model. |
| `--pick <N>` | Use suggestion N (1-3) without prompting. Requires `--describe`. |
| `--dir <DIR>` | Directory that contains the projects. Defaults to `.`. |
| `-p, --project <NAME>` | Project to include. Repeat for several projects. |
| `-b, --base [PROJECT=]BRANCH` | Base branch for all projects, or `PROJECT=BRANCH` for one project. Repeatable. |
| `--skip-agents` | Do not copy `AGENTS.md` into the workspace. |
| `-y, --yes` | Skip the confirmation prompt. |
| `--no-copy` | Do not copy the workspace path to the clipboard. |
| `--json` | Print the result as JSON. |

In an interactive terminal, the workspace path is copied to the clipboard after a successful
create so you can `cd` and paste it. `--no-copy` disables this, and `--json` runs do not touch
the clipboard.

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

### remove

Remove one project from a workspace. The project's worktree and workspace branch are deleted
by default; pass `--keep-branches` to leave the branch in the source repository.

```bash
grazing remove --workspace apps/uo-work-tree --project db --yes
grazing remove --workspace apps/uo-work-tree --project db --keep-branches --yes
```

A bare workspace name works when it is unique. Run it from inside a project worktree to infer
both the workspace and the project:

```bash
cd ~/.grazing/workspace/apps/uo-work-tree/db
grazing remove --yes
```

The last project cannot be removed this way; use `grazing ws rm` to remove the whole
workspace. Untracked or modified files cause the command to stop unless `--force` is given.
In a non-interactive session, `--yes` is required.

| Option | Description |
| --- | --- |
| `-w, --workspace <ID\|GROUP/NAME\|PATH>` | Workspace reference or path. Inferred from the current directory. |
| `-p, --project <NAME>` | Project to remove. Inferred from the current worktree, otherwise prompted. |
| `--keep-branches` | Keep the workspace branch in the source project. |
| `-f, --force` | Remove a worktree that has uncommitted changes. |
| `--dry-run` | Show what would be removed without changing anything. |
| `-y, --yes` | Skip the confirmation prompt. |
| `--json` | Print the result as JSON. |

### projects

Show every project across all workspaces, with its branch, status, and worktree path. Projects
are sorted by name so the same project across workspaces appears together.

```bash
grazing projects
grazing projects api
grazing projects --workspace apps/uo-work-tree
grazing projects --dirty
grazing projects --missing
grazing projects api --json
```

```
WORKSPACE          ID            PROJECT  BRANCH        STATUS    WORKTREE
apps/uo-work-tree  8ac625bb85ed  api      uo-work-tree  clean     ~/.grazing/workspace/apps/uo-work-tree/api
apps/hotfix        7627619b9546  api      hotfix        2 changes ~/.grazing/workspace/apps/hotfix/api
```

The positional filter matches project names case-insensitively as a substring. `--dirty` keeps
only projects with uncommitted changes, and `--missing` keeps only worktrees that disappeared
from disk.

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
                      ↳ add passkey login
7627619b9546  apps    hotfix        hotfix        api
```

Show one workspace in detail:

```bash
grazing ws show apps/uo-work-tree
grazing ws show <ID>
grazing ws show apps/uo-work-tree --json
```

```
workspace  apps/uo-work-tree
id         8ac625bb85ed
branch     uo-work-tree
intent     add passkey login
source     ~/Code/apps
path       ~/.grazing/workspace/apps/uo-work-tree
agents     present

PROJECT  BASE  BRANCH        STATUS   WORKTREE
api      main  uo-work-tree  clean    ~/.grazing/workspace/apps/uo-work-tree/api
web      dev   uo-work-tree  2 changes ...
```

Targets can be an ID, `GROUP/NAME`, a bare name when it is unique, or a path. Inside a
workspace, `--target` can be omitted.

The ID is derived from the workspace reference (`parent/name`), so it stays the same between
runs and different groups can reuse a workspace name. A workspace whose worktrees are on
different branches shows all of them in the `BRANCH` column. Workspaces created by older
versions directly under `~/.grazing/workspace` are listed with `PARENT` set to `-`.

When a workspace was created from a description, `ws` shows the original intent on a second
line, `ws show` prints it as `intent`, and `--json` includes an `intent` field. Older
workspaces simply have no intent.

Remove a workspace and everything in its directory:

```bash
grazing ws rm apps/uo-work-tree --yes
grazing ws rm apps/uo-work-tree --keep-branches --yes
grazing ws rm apps/uo-work-tree --dry-run
```

Each project worktree and the workspace branch are deleted by default. `--keep-branches`
leaves the branches in the source projects. Untracked or modified files cause the command to
stop unless `--force` is given. The workspace is also removed from the registry; if its
directory already disappeared, the registry entry and branches are cleaned up.

| Option | Description |
| --- | --- |
| `--keep-branches` | Keep the workspace branch in every project. |
| `-f, --force` | Remove worktrees that have uncommitted changes. |
| `--dry-run` | Show what would be removed without changing anything. |
| `-y, --yes` | Skip the confirmation prompt. Required in a non-interactive session. |
| `--json` | Print the result as JSON. |

The registry is created automatically by the first command. `ws` also imports workspace
directories that are missing from the registry. If the registry file is corrupt, it is backed
up as `workspace.corrupt-*.json` and rebuilt. Registered workspaces whose directory disappeared
are marked `present: false` in JSON and produce a warning in human output.

## Repository layout

```text
crates/grazing   the CLI
apps/web         the official website
apps/desktop     future desktop client
scripts          repository checks
```

The CLI keeps Git-specific worktree code in dedicated modules so another repository backend
can be added without restructuring the workspace.

## Website

The official site lives in `apps/web` and is built with React, TypeScript, and Vite. It has an
English and a Chinese view, a light and a dark ground, a scripted animation for the main
workspace commands, and an AI branch naming section with a `model login` demo.

```bash
cd apps/web
npm install
npm run dev
npm run build
```

The site is a static build with relative asset URLs. To publish it with GitHub Pages, enable
Pages with **GitHub Actions** as the source and run the **Pages** workflow.

## Development

```bash
cargo run -p grazing -- --help
cargo build
cargo test
```

For local DeepSeek testing, copy the environment template and fill in the key:

```bash
cp .env.example .env
set -a
source .env
set +a
cargo run -p grazing -- model login
```

`.env` is ignored by git.

Link the debug binary into `~/.cargo/bin` once:

```bash
cargo build
ln -sf "$PWD/target/debug/grazing" ~/.cargo/bin/grazing
```

Every `cargo build` updates the global `grazing` command automatically.

For a release build installed into `~/.cargo/bin`:

```bash
cargo install --path crates/grazing --locked
```

## Distribution

- [GitHub Releases](https://github.com/UoMaster/grazing/releases) with a curl installer for
  macOS arm64/x86_64 and Linux arm64/x86_64
- `cargo install grazing` once the crate is published to crates.io
- Homebrew via a tap: `brew install <you>/tap/grazing`

## License

MIT. See [LICENSE](LICENSE).
