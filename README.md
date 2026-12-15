# grazing

Multi-project Git worktree workspaces.

`grazing` looks at a directory that contains several Git projects, lets you pick the ones you
want, and creates a workspace under `~/.grazing/workspace/<projects-dir>/<name>`. The branch
name can be typed directly or generated from a short description with DeepSeek. Every selected
project gets a new branch named `<name>`, based on the branch you choose for that project,
checked out in its own worktree inside the workspace. An `AGENTS.md` (or `agents.md`) in the
parent directory is copied to the workspace root. Later, `grazing add` puts more projects into
an existing workspace, `grazing remove` takes one out, `grazing projects` shows every project
across workspaces, `grazing status` shows the state of one workspace, `grazing usage` reports
runtime memory and workspace disk space, `grazing diff` shows its changes, `grazing exec` runs a
command in every project, `grazing sync` updates every workspace
branch from its base, `grazing path` prints workspace or project paths, and `grazing ws` lists
the workspaces you have. The ship commands close the loop: `grazing commit` commits every
project, `grazing push` pushes every branch, `grazing pr` opens a linked pull request per
project, `grazing checks` reports CI and merge readiness, `grazing land` merges the pull request
set, and `grazing ship` runs the whole flow with one confirmation. All workspace metadata is
kept in a single `~/.grazing/workspace.json` registry, created automatically by the first
command.

## Demo

https://github.com/user-attachments/assets/bcd985de-8e18-4d77-bca5-6f9014aa4fa5

Three minutes, one feature across three repositories: the branch-by-branch ritual, `grazing
create`, one workspace, status and cross-repo diffs, the dashboard, parallel tests, and a linked
pull request set through CI and merge. Chinese voice-over with bilingual subtitles.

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

macOS, Linux, and Windows x86_64, without a Rust toolchain.

macOS and Linux:

```bash
curl -fsSL https://uomaster.github.io/grazing/install.sh | sh
```

Windows PowerShell:

```powershell
powershell -ExecutionPolicy Bypass -c "irm https://uomaster.github.io/grazing/install.ps1 | iex"
```

The installers download the latest release from GitHub, verify its SHA-256 checksum, and put
`grazing` on your `PATH`: `~/.local/bin` on macOS and Linux, and
`%LOCALAPPDATA%\Programs\grazing\bin` on Windows. Set `GRAZING_INSTALL_DIR` to install
somewhere else. Windows support requires Windows 10 or newer with Git for Windows on `PATH`.

From source:

```bash
cargo install --path crates/grazing --locked
```

## Interactive dashboard

Run `grazing` with no command to open the interactive dashboard in a terminal:

```bash
grazing
```

The left sidebar lists every workspace, grouped by the directory that contains the source projects.
Each row shows the workspace health dot, its change count, a sync or push hint, conflicts, and the
workspace intent or project names. The sidebar collapses to one line per workspace when the list is
taller than the screen, hides itself below 90 columns, and can be toggled with `z`; when it is
hidden, `[` / `]` or the `▥` switcher in the tab bar move between workspaces. The bottom of the
sidebar shows the memory used by every running `grazing` process on the left and the disk space
used by all workspaces on the right. A slim logo bar with the `grazing` wordmark separates the
content from the terminal edge. The status data refreshes in the background without blocking the
dashboard. The main area has four views:

- `overview` — workspace metadata and a project table with changes, ahead, sync, pull, push,
  conflict counts, and the latest commit. The selected project's path, branch, base, and status stay
  pinned at the bottom. Columns adapt to the terminal width: project, changes, ahead, sync, pull,
  and push are always visible; the conflict column and latest commit appear as space allows, and
  the latest commit grows with the screen.
- `changes` — a file list for the workspace, grouped by project, with a patch preview. Switch
  between working tree, staged, and base diff modes. `Enter` expands the patch to the full width,
  `h` / `l` pan long lines, and `Esc` returns to the split view.
- `activity` — a live log of `create`, `add`, `remove`, `sync`, and `exec` runs, with streamed
  output and the exit status of each job.
- `ship` — pull request checks and merge readiness for every project, with the PR number, check
  state, merge state, and a ready flag. The view refreshes from GitHub while it is open; press
  `r` to refresh immediately, `S` to ship the workspace, `C` to run checks, and `L` to land the
  pull request set.

Every action maps to an existing command, but confirmation is required before anything destructive:
create and add use the same project scan, base-branch selection, and AI/manual branch naming as
the CLI; remove keeps branches by default and can force dirty worktrees; sync can opt into
autostash; exec asks for the command and runs it through `sh -c` in every project. Ship asks for a
commit message, stages every project, pushes the branches, and opens the pull request set. Check
waits for the workspace checks, and land merges the ready pull requests after confirming.

Creating a workspace ends with an agent tools dialog. `Nothing` is the default; pick `Orca` to have
the core call the Orca CLI, register the workspace folder as a project, and name it after the intent
you typed. The name is editable before attaching, and a successful attach switches to Orca, falling
back to a focused new window when the running Orca cannot activate the workspace. The same dialog
reopens from the workspace context menu (`m` or right-click) and the `Ctrl+P` palette for any
existing workspace.

| Key | Action |
| --- | --- |
| `j` / `k`, `↑` / `↓` | Move the selection |
| `h` / `l`, `←` / `→` | Focus the sidebar / main view; collapse or expand a group |
| `[` / `]` | Previous / next workspace |
| `z` | Show or hide the sidebar |
| `g` / `G` | First / last item |
| `Tab` / `Shift+Tab` | Next / previous view |
| `1` / `2` / `3` / `4` | Overview / changes / activity / ship |
| `m` | Context menu for the selected workspace or project |
| `Enter` | Open the selection, show a menu, or focus the patch |
| `Esc` | Go back |
| `n` | New workspace |
| `a` | Add a project to the selected workspace |
| `s` | Sync the selected workspace |
| `S` | Ship the selected workspace: commit, push, and open pull requests (outside the changes view) |
| `C` | Check the workspace pull requests and wait for CI |
| `L` | Land the workspace pull requests after checks pass |
| `x` | Run a command in every project |
| `d` / `D` | Changes for all projects / for the selected project |
| `w` / `S` / `b` | Changes view: working tree / staged / base |
| `A` | Changes view: toggle all projects and the selected project |
| `h` / `l` / `0` | Changes view, focused patch: pan left or right, reset the pan |
| `e` | Activity view: stop the running job |
| `r` | Refresh the workspace list, status, and ship checks |
| `u` | Upgrade to the latest release, or check for updates |
| `y` / `o` | Copy / open the selected path |
| `/` | Filter workspaces (opens the switcher when the sidebar is hidden) |
| `Ctrl+P` or `:` | Command palette and workspace/project switcher |
| `t` | Theme picker with live preview |
| `?` | Keyboard help |
| `q` or `Ctrl+C` | Quit |

Inside the changes view, `S` selects the staged diff instead of shipping.

Press `t` to preview and save a theme. The picker starts on the active theme and applies each
selection live; `Enter` writes it to `~/.grazing/config.toml` and `Esc` restores the previous one.
The built-in palettes are `grazing` (the default), `catppuccin`, `catppuccin-latte`, `terminal`,
`tokyo-night`, `tokyo-night-day`, `dracula`, `nord`, `gruvbox`, `gruvbox-light`, `one-dark`,
`one-light`, `solarized`, `solarized-light`, `kanagawa`, `kanagawa-lotus`, `rose-pine`,
`rose-pine-dawn`, and `vesper`. The `terminal` palette uses the terminal's ANSI colors.

```toml
[theme]
name = "catppuccin"
auto_switch = false
dark_name = "catppuccin"
light_name = "catppuccin-latte"

[theme.custom]
accent = "#89b4fa"
panel_bg = "rgb(24, 24, 37)"
sidebar_bg = "reset"
active_row_bg = "#1e1e2e"
selection_bg = "#313244"
green = "#a6e3a1"
yellow = "#f9e2af"
red = "#f38ba8"
blue = "#89b4fa"
```

Colors accept `#rgb`, `#rrggbb`, `rgb(r, g, b)`, named ANSI colors, and the reset aliases `reset`,
`default`, `none`, and `transparent`. With `auto_switch = true`, `light_name` and `dark_name`
choose the palette for the terminal's reported appearance at startup (`COLORFGBG`, or
`GRAZING_APPEARANCE=light|dark`); `[theme.custom.light]` and `[theme.custom.dark]` layer
mode-specific overrides on top of `[theme.custom]`.

The git columns are explicit: `ahead` counts the commits on top of the base branch, `sync yes`
means the base branch has commits to bring in (`s` syncs them), `pull` counts the commits you are
behind the base branch, `push` counts commits that are not pushed to the remote yet, and `conflict`
counts files with merge conflicts. The project detail line repeats them in words.

The dashboard is mouse-friendly: hover a row, tab, or button to see it respond, click workspaces and
tabs, click project rows, right-click a workspace or project for its context menu, scroll lists and
patches with the wheel, and drag across text to copy it to the clipboard. Jobs keep streaming while
you move around and continue running in the core service after you quit.

Bare `grazing` requires a terminal. When stdin or stdout is not a terminal, it prints the command
help and exits with status 2 so scripts and batch usage never hang.

The website includes a playable in-browser replica of this dashboard:
<https://uomaster.github.io/grazing/#dashboard>. It uses mock workspaces and an in-memory
registry, so it performs no Git operations. The same keys apply; click the window to capture the
keyboard, expand it to full screen, and press `Esc` from the sidebar to release focus.

## Core service

The dashboard is a client of a local core service. The first `grazing` run, or the first
`grazing service start`, starts the core and records it in `~/.grazing/service.json` with a
private token. The core owns the registry, Git worktrees, jobs, caches, and events. Closing the
dashboard does not stop it; a running `sync`, `ship`, or `exec` continues in the background.

```bash
grazing serve                  # run the core in the foreground
grazing serve --service        # run the managed core
grazing service status         # show the running core
grazing service status --json
grazing service start          # start a detached core
grazing service restart
grazing service stop
```

The recorded core is reused only when its version and executable both match the client, so a
local build restarts a stale service instead of talking to a different binary. Running jobs block
that restart just like they block an upgrade.

The core listens on `127.0.0.1` only, requires its token for `/api`, and rejects cross-site
requests. The HTTP API exposes the same data the dashboard renders: workspaces, status, diffs,
pull request checks, usage, jobs, and a Server-Sent Events feed for job output.

Agent tool handoff is a core capability rather than a client script: `GET /api/agent-tools` lists
the available targets, `POST /api/agent-tools/attach` registers a workspace path with the chosen
tool, and `POST /api/agent-tools/open` switches to that tool on the workspace. Orca is the first
target; the core resolves its CLI from `GRAZING_ORCA`, `PATH`, the macOS app bundle, and the
standard Windows `LocalAppData` and `Program Files` locations, so launching the core from outside
an Orca terminal still works.

## Updates

The core compares its version with the latest GitHub release when it starts and every 10 minutes.
When a newer release exists, the dashboard shows `↑ vX.Y.Z available · u upgrade` in the top bar
and the core publishes `update.available` on the event stream. `GET /api/update` returns the
cached status, `POST /api/update/check` checks immediately, and `GRAZING_DISABLE_UPDATE_CHECK=1`
turns off automatic checks.

Press `u` in the dashboard or run `grazing upgrade` to install the update. The command downloads
the archive for the current platform, verifies it against the release's `SHA256SUMS`, replaces
the running executable, and asks you to restart `grazing`. It refuses to run while the core has
queued or running jobs. `grazing upgrade --json` prints the result for scripts.

```bash
grazing upgrade
grazing upgrade --json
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
| `--intent <TEXT>` | Record the work intent without generating a name. |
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

### status

Show one workspace with the state of every project: branch, recorded base, dirty files, commits
ahead of and behind the base, unpushed commits, conflicts, and the latest commit.

```bash
grazing status
grazing status apps/uo-work-tree
grazing status apps/uo-work-tree --fetch --json
```

```
workspace  apps/uo-work-tree
id         8ac625bb85ed
branch     uo-work-tree
intent     add passkey login
source     ~/Code/apps
path       ~/.grazing/workspace/apps/uo-work-tree

PROJECT  BRANCH        BASE  DIRTY  AHEAD  BEHIND  UNPUSHED  CONFLICT  LAST
api      uo-work-tree  main      2      3       1         2         -  1h ago  5f2c1ab  add /auth
web      uo-work-tree  main  clean      1       0         1         -  3h ago  8d0b4c2  passkey button

2 projects  ·  2 dirty  ·  0 conflicts  ·  4 ahead  ·  1 behind  ·  3 unpushed
```

The target can be an ID, `GROUP/NAME`, a bare name when it is unique, or a path. Inside a
workspace, the target can be omitted. `--fetch` fetches each project's remote first; it is the
only network access and failures are reported as warnings. `--json` includes staged, unstaged,
and untracked counts per project, the latest commit, and a summary.

### usage

Show how much memory the running `grazing` processes use and how much disk space the workspaces
take. Workspace sizes count the files in each workspace directory, including its working trees,
and are measured in 512-byte blocks so hard links inside a workspace are counted once. The
command itself appears in the process list, like any other `grazing` process.

```bash
grazing usage
grazing usage --json
```

```
runtime    2 processes  ·  54.3 MB rss  ·  7m 14s cpu
memory     18.9 GB available of 48 GB
disk       3.62 GB in 6 workspaces  ·  1.31 KB registry  ·  411 GB free of 926 GB

PROCESS  RSS      CPU     PID   COMMAND
grazing  48.1 MB  6m 2s   4812  ~/.local/bin/grazing
grazing  6.2 MB   1m 12s  4930  ~/.local/bin/grazing exec -- cargo test

WORKSPACE          SIZE     PROJECTS  PATH
apps/checkout      1.42 GB  5         ~/.grazing/workspace/apps/checkout
apps/hotfix        612 MB   3         ~/.grazing/workspace/apps/hotfix
```

The process list covers every `grazing` binary on the machine, so other dashboards and running
`exec` jobs are included. Disk sizes include files, not just Git objects. `--json` includes every
process and workspace entry plus byte totals, the registry size, and the workspace volume's total
and free bytes.

### diff

Show changes across the projects in a workspace. By default it shows unstaged changes; use
`--staged` for the index and `--base` for everything since the recorded base branch.

```bash
grazing diff
grazing diff --stat
grazing diff --staged
grazing diff --base -p api
grazing diff apps/uo-work-tree --name-only --json
```

Patches are grouped by project. `--stat` shows a diffstat, `--name-only` lists changed files,
and `-p/--project` limits the output to selected projects. Like `git diff`, untracked files are
not part of the patch; `grazing status` counts them.

| Option | Description |
| --- | --- |
| `-p, --project <NAME>` | Only diff this project; repeatable. |
| `--staged` | Diff the index instead of the working tree. |
| `--base` | Diff from each project's recorded base branch to the working tree. |
| `--stat` | Show a diffstat instead of patches. |
| `--name-only` | Show only changed file names. |
| `--json` | Print the result as JSON. |

### exec

Run a command in every project of a workspace, in parallel.

```bash
grazing exec -- cargo test
grazing exec -p api -p web --jobs 4 -- npm run lint
grazing exec --changed -- cargo test
grazing exec --json -- git status --short
grazing exec --jsonl -- cargo test
grazing exec --shell -- 'npm test 2>&1 | tail -20'
grazing exec --timeout 900 -- cargo test
```

By default each project runs in its own worktree, with up to the CPU count (capped at 8)
in parallel. Output from several projects is streamed with `[project]` prefixes; a single
project runs with its output passed through directly. `--changed` limits the run to projects
with uncommitted changes or commits ahead of their recorded base.

The command gets `GRAZING_WORKSPACE`, `GRAZING_WORKSPACE_PATH`, `GRAZING_PROJECT`,
`GRAZING_PROJECT_PATH`, `GRAZING_BRANCH`, and `GRAZING_BASE` (when a base is recorded). Exit
status is 0 only when every project succeeds; a failed command prints a summary and exits 1
without an extra error panel.

| Option | Description |
| --- | --- |
| `-w, --workspace <ID\|GROUP/NAME\|PATH>` | Workspace to run in; inferred from the current directory when omitted. |
| `-p, --project <NAME>` | Only run in this project; repeatable. |
| `-j, --jobs <N>` | Maximum parallel projects. |
| `--fail-fast` | Stop starting new projects after the first failure. |
| `--timeout <SECONDS>` | Kill a project's command after N seconds. |
| `--shell` | Run the command through `sh -c` on macOS/Linux or `cmd /C` on Windows. |
| `--changed` | Only run in projects with changes relative to their base. |
| `--json` | Print one JSON result with captured stdout and stderr. |
| `--jsonl` | Stream one JSON object per project as it finishes. |

### sync

Bring each project's workspace branch up to date with its recorded base branch. Each project
fetches the remote behind its base when there is one, then rebases the workspace branch onto the
base; `--merge` uses a merge commit instead. When the recorded base is a local branch with an
upstream, the upstream is used, so a workspace based on `main` follows `origin/main`.

```bash
grazing sync
grazing sync --dry-run
grazing sync --merge
grazing sync -p api -p web
grazing sync --autostash
grazing sync --continue
grazing sync --abort
```

`--dry-run` reports what would happen without touching a branch. `--no-fetch` skips the remote
fetch, and `--local-base` uses the recorded base literally instead of resolving its upstream.
Uncommitted tracked changes block a project that needs syncing unless `--autostash` is given.
If the local base has commits that are not on its upstream, use `--local-base` so those commits
stay in the base.

A conflict stops only that project; other projects keep syncing. The command keeps a
`.grazing/sync.json` state file and prints the worktree to enter. Resolve the files with normal
Git, then either continue:

```bash
cd ~/.grazing/workspace/apps/checkout/web
git status
git add <files>
grazing sync --continue
```

`grazing sync --continue` runs `git rebase --continue` or `git merge --continue` for every
paused project, stopping again if a new conflict appears. You can also run the Git command
yourself and then use `grazing sync --continue` to clear the state. To give up, abort the paused
rebases or merges:

```bash
grazing sync --abort
```

`--stop-on-conflict` stops after the first conflict instead of continuing with other projects.
A sync never pushes branches or merges a workspace branch back into its base.

| Option | Description |
| --- | --- |
| `-w, --workspace <ID\|GROUP/NAME\|PATH>` | Workspace to sync; inferred from the current directory when omitted. |
| `-p, --project <NAME>` | Only sync this project; repeatable. |
| `--merge` | Merge the base instead of rebasing. |
| `--autostash` | Stash tracked changes and reapply them after the sync. |
| `--local-base` | Use the recorded base branch literally instead of its upstream. |
| `--no-fetch` | Do not fetch remotes before syncing. |
| `--dry-run` | Show what would happen without changing any branch. |
| `--stop-on-conflict` | Stop after the first conflict. |
| `--continue` | Continue syncs left in a conflicted state. |
| `--abort` | Abort syncs left in a conflicted state. |
| `--json` | Print the result as JSON. |

### commit

Commit changes in every project of a workspace. By default only staged changes are committed,
like `git commit`; `-a` stages tracked and untracked changes first.

```bash
grazing commit -a -m "feat: add passkey login"
grazing commit -p api -m "fix: handle expired tokens"
grazing commit -a --ai
grazing commit -a -m "feat: add passkey login" --dry-run --json
```

`--ai` asks the configured model for one conventional commit message per project, using the
staged diff, the project name, and the workspace intent. Keep `-m` as a fallback: if the model
fails, the shared message is used. Without `--ai`, a terminal prompts for the message; scripts
must pass `-m` or `--ai`. The staged diff is sent to the configured endpoint, so do not use
`--ai` on changes that contain secrets; large diffs are truncated before they are sent. Each
project reports `committed`, `clean`,
`nothing-staged`, or `error`, with the short commit hash.

| Option | Description |
| --- | --- |
| `-w, --workspace <ID\|GROUP/NAME\|PATH>` | Workspace to commit; inferred from the current directory. |
| `-p, --project <NAME>` | Only commit this project; repeatable. |
| `-m, --message <TEXT>` | Commit message for every project. |
| `-a, --all` | Stage all changes, including untracked files. |
| `--ai` | Generate a message per project with the configured model. |
| `--dry-run` | Show what would be committed without staging or committing. |
| `--json` | Print the result as JSON. |

### push

Push the workspace branch in every project. Each project's remote is chosen from its current
upstream, the remote of its recorded base branch, `origin`, then the first remote. A branch
without an upstream is pushed with `--set-upstream`.

```bash
grazing push
grazing push -p api -p web
grazing push --dry-run --json
grazing push --force-with-lease
```

Force pushing is never implied. `--force-with-lease` is the only way to force a push.

| Option | Description |
| --- | --- |
| `-w, --workspace <ID\|GROUP/NAME\|PATH>` | Workspace to push; inferred from the current directory. |
| `-p, --project <NAME>` | Only push this project; repeatable. |
| `--force-with-lease` | Use `--force-with-lease`; explicit and never automatic. |
| `--dry-run` | Show what would be pushed without changing any remote. |
| `--json` | Print the result as JSON. |

### pr

Open one pull request per project with the GitHub CLI. The branch must already be pushed.
`grazing pr` needs `gh` on `PATH`, or set `GRAZING_GH` to its path. Authenticate once with
`gh auth login`; `GH_TOKEN` works through `gh`.

```bash
grazing pr --draft --label feature
grazing pr --title "feat: add passkey login" --body-file .grazing/pr.md
grazing pr -p api --reviewer octocat --json
```

The default title is the workspace intent, then the branch. The default body lists the
workspace, branch, intent, and projects. The base is each project's recorded base branch with
any remote prefix removed (`origin/main` becomes `main`). After all pull requests exist,
`grazing pr` adds a **Workspace pull requests** section to every body with links to the whole
set. Pull request numbers and URLs are stored in the workspace registry, so rerunning the
command reports the existing pull requests instead of creating duplicates. Projects with no
commits ahead of their recorded base are reported as `no-commits` and skipped, so a workspace can
include repositories this change does not touch.

| Option | Description |
| --- | --- |
| `-w, --workspace <ID\|GROUP/NAME\|PATH>` | Workspace to open pull requests for; inferred from the current directory. |
| `-p, --project <NAME>` | Only open a pull request for this project; repeatable. |
| `--title <TEXT>` | Title for every pull request. |
| `--body <TEXT>` | Body shared by every pull request. |
| `--body-file <FILE>` | Read the shared body from a file. |
| `--draft` | Open the pull requests as drafts. |
| `--label <NAME>` | Label to add; repeatable. |
| `--reviewer <LOGIN>` | Reviewer to request; repeatable. |
| `--dry-run` | Show what would be created without calling `gh`. |
| `--json` | Print the result as JSON. |

### checks

Show the CI checks and merge readiness of the workspace pull requests. A pull request is ready
when it is open, not a draft, has no conflicts, has no changes requested, and every check passes.
A pull request with no checks is considered ready. A project with no commits ahead of its
recorded base is treated as having nothing to land and does not block the set.

```bash
grazing checks
grazing checks --wait
grazing checks --wait --timeout 1800 --interval 10 --json
grazing checks -p api
```

`--wait` polls until every pull request is ready, a check fails, or the timeout expires (900
seconds by default). The command exits 0 only when every selected pull request is ready; a
failure, pending check, conflict, draft, or missing pull request exits 1. Each project reports
the pull request number, URL, state, check state, merge state, review decision, and each check.

| Option | Description |
| --- | --- |
| `-w, --workspace <ID\|GROUP/NAME\|PATH>` | Workspace to inspect; inferred from the current directory. |
| `-p, --project <NAME>` | Only check this project; repeatable. |
| `--wait` | Wait until every pull request is ready or a check fails. |
| `--timeout <SECONDS>` | Timeout for `--wait`; default 900. |
| `--interval <SECONDS>` | Polling interval for `--wait`; default 5. |
| `--json` | Print the result as JSON. |

### land

Merge the workspace pull request set. Every selected pull request is checked first; if any is
blocked, nothing merges unless `--force` is given. Merges run one project at a time and stop on
the first error.

```bash
grazing land --yes
grazing land --wait --method squash --yes
grazing land --cleanup --yes
grazing land --dry-run --json
```

`--wait` waits for checks before merging. `--force` bypasses the readiness check, but GitHub
still enforces branch protection. `--cleanup` removes the workspace after every selected pull
request is merged: remote branches, worktrees, local branches, the workspace directory, and the
registry entry. Cleanup requires the whole workspace, so it cannot be combined with `-p`;
`--keep-branches` keeps local branches and skips remote branch deletion. `--yes` is required in
a non-interactive session. The default merge method is `squash`.

| Option | Description |
| --- | --- |
| `-w, --workspace <ID\|GROUP/NAME\|PATH>` | Workspace to land; inferred from the current directory. |
| `-p, --project <NAME>` | Only land this project; repeatable. |
| `--method <squash\|merge\|rebase>` | Merge method passed to `gh pr merge`; default `squash`. |
| `--wait` | Wait for checks before merging. |
| `--timeout <SECONDS>` | Timeout for `--wait`; default 900. |
| `--interval <SECONDS>` | Polling interval for `--wait`; default 5. |
| `--cleanup` | Remove the workspace after every selected pull request merges. |
| `--keep-branches` | Keep local branches during `--cleanup`. |
| `--force` | Merge even when checks or reviews are not ready. |
| `--dry-run` | Show what would be merged without changing anything. |
| `-y, --yes` | Skip the confirmation prompt; required without a terminal. |
| `--json` | Print the result as JSON. |

### ship

Run the delivery flow in one command: commit, push, and open pull requests. By default it stops
after opening the pull requests; `--wait` waits for checks and `--land` waits and merges.

```bash
grazing ship -a -m "feat: add passkey login" --yes
grazing ship -a -m "feat: add passkey login" --land --yes
grazing ship -a -m "feat: add passkey login" --land --cleanup --yes
grazing ship -a -m "feat: add passkey login" --dry-run --json
```

`ship` prints the plan and asks once before changing anything. In a non-interactive session,
pass `--yes` unless `--dry-run` is used. Commit, push, and pull request failures stop the flow;
pull requests already created are kept and reported. `--json` returns the results of every
phase in one object. `--cleanup` requires `--land` and the whole workspace.

| Option | Description |
| --- | --- |
| `-w, --workspace <ID\|GROUP/NAME\|PATH>` | Workspace to ship; inferred from the current directory. |
| `-p, --project <NAME>` | Only ship this project; repeatable. |
| `-m, --message <TEXT>` | Commit message for every project. |
| `-a, --all` | Stage all changes, including untracked files. |
| `--ai` | Generate a commit message per project with the configured model. |
| `--title <TEXT>` | Title for every pull request. |
| `--body <TEXT>` | Body shared by every pull request. |
| `--body-file <FILE>` | Read the shared body from a file. |
| `--draft` | Open the pull requests as drafts. |
| `--label <NAME>` | Label to add; repeatable. |
| `--reviewer <LOGIN>` | Reviewer to request; repeatable. |
| `--method <squash\|merge\|rebase>` | Merge method used by `--land`; default `squash`. |
| `--wait` | Wait for checks after opening the pull requests. |
| `--timeout <SECONDS>` | Timeout for `--wait` and `--land`; default 900. |
| `--interval <SECONDS>` | Polling interval for `--wait` and `--land`; default 5. |
| `--land` | Merge every pull request after checks pass. |
| `--cleanup` | Remove the workspace after every pull request merges; requires `--land`. |
| `--keep-branches` | Keep local branches during `--cleanup`; requires `--land`. |
| `--force` | Merge even when checks or reviews are not ready; requires `--land`. |
| `--dry-run` | Show the full plan without changing anything. |
| `-y, --yes` | Skip the confirmation prompt; required without a terminal. |
| `--json` | Print the result as JSON. |

`--ai` sends the staged diff, the project name, and the workspace intent to the configured
model; use `-m` to avoid network calls. Pull request bodies stay local except for the `gh`
calls that create and edit the pull requests.

### upgrade

Replace the current `grazing` executable with the latest GitHub release.

```bash
grazing upgrade
grazing upgrade --json
```

The command checks the latest release, downloads `grazing-<target>.tar.gz` (or `.zip` on
Windows), verifies it with `SHA256SUMS`, and replaces the running executable. Restart `grazing`
to use the new version. Upgrading stops with an error if the core still has queued or running
jobs.

| Option | Description |
| --- | --- |
| `--json` | Print the result as JSON. |

### path

Print a workspace or project path, for `cd`, scripts, and editor integrations.

```bash
cd "$(grazing path apps/uo-work-tree)"
cd "$(grazing path -p api)"
grazing path --json
```

Without a target, the workspace is inferred from the current directory, or selected from a
fuzzy list in a terminal. `--json` prints the path with the workspace reference, ID, and whether
it exists on disk.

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
crates/grazing-schema    shared domain and wire types
crates/grazing-protocol  API paths, event names, and request/response payloads
crates/grazing-domain    registry, Git, status, diff, usage, and ship behavior
crates/grazing-core      jobs, events, and the CLI bridge
crates/grazing-server    HTTP/SSE transport, auth, and service lifecycle
crates/grazing-client    HTTP/SSE client and service discovery
crates/grazing-tui       terminal dashboard client
crates/grazing           CLI and composition root
apps/docs                the documentation and official website
apps/desktop             future desktop client
scripts                  repository checks
```

```text
grazing-schema → grazing-protocol → grazing-core → grazing-server
       ↓
grazing-domain

grazing-client → schema + protocol
grazing-tui    → client + schema
grazing        → domain + server + client + tui
```

The TUI talks to the server over HTTP and SSE. It depends only on `grazing-client` and
`grazing-schema`; it does not import domain/core/server code, read the registry, or run Git
directly. `scripts/check-core-boundary.sh` enforces the package boundary in CI.

The domain crate keeps Git-specific worktree code in dedicated modules so another repository
backend can be added without restructuring the CLI or clients.

## Docs and website

The official site and documentation live in `apps/docs` and are built with React, TypeScript, and
Vite. It has an English and a Chinese view, a light and a dark ground, a scripted animation for the main
workspace commands, and an AI branch naming section with a `model login` demo.

```bash
cd apps/docs
npm install
npm run dev
npm run build
```

The site is a static build with relative asset URLs. To publish it with GitHub Pages, enable
Pages with **GitHub Actions** as the source and run the **Pages** workflow.

## Development

```bash
cargo run -p grazing -- --help
cargo run -p grazing -- serve
cargo build
cargo test
```

Windows is tested natively in CI. From macOS or Linux, install `cargo-xwin` once and run the
Windows target check:

```bash
cargo install cargo-xwin --locked
./scripts/check-windows.sh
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

On Windows PowerShell:

```powershell
cargo build
New-Item -ItemType SymbolicLink -Force `
  -Path "$env:USERPROFILE\.cargo\bin\grazing.exe" `
  -Target "$PWD\target\debug\grazing.exe"
```

Every `cargo build` updates the global `grazing` command automatically.

For a release build installed into `~/.cargo/bin`:

```bash
cargo install --path crates/grazing --locked
```

## Distribution

- [GitHub Releases](https://github.com/UoMaster/grazing/releases) with installers for macOS
  arm64/x86_64, Linux arm64/x86_64, and Windows x86_64
- `cargo install grazing` once the crate is published to crates.io
- Homebrew via a tap: `brew install <you>/tap/grazing`

## License

MIT. See [LICENSE](LICENSE) and [NOTICE](NOTICE) for third-party attributions.
