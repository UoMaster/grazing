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
command in every project, `grazing path` prints workspace or project paths, and `grazing ws` lists
the workspaces you have. grazing focuses on creating workspaces and making them visible; Git
operations such as committing, pushing, or opening pull requests stay with `git`, lazygit, `gh`, or
your agent. All workspace metadata is kept in a single `~/.grazing/workspace.json` registry, created
automatically by the first command.

## Demo

https://github.com/user-attachments/assets/bcd985de-8e18-4d77-bca5-6f9014aa4fa5

Three minutes, one feature across three repositories: the branch-by-branch ritual, `grazing
create`, one workspace, status and cross-repo diffs, the dashboard, and parallel tests. Chinese
voice-over with bilingual subtitles.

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
recorded base branches, base commits/upstreams, and workspace intents. There is no setup command;
workspace commands create the registry when it is missing. Atomic writes also maintain
`~/.grazing/workspace.json.bak`: if the primary registry is missing, corrupt, truncated, or empty,
grazing restores it from the backup (preserving IDs, bases, upstreams, and intents) and moves a
corrupt primary aside as `workspace.corrupt-*.json`. Only when both files are unavailable or
unusable is the registry rebuilt from the workspace directories (base branches and intents then
cannot be recovered). The model config is separate and is only created by `grazing model login`.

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
dashboard. The main area has three views:

- `overview` — workspace metadata and a project table with changes, ahead, sync, pull, push,
  conflict counts, and the latest commit. The selected project's path, branch, base, and status stay
  pinned at the bottom. Columns adapt to the terminal width: project, changes, ahead, sync, pull,
  and push are always visible; the conflict column and latest commit appear as space allows, and
  the latest commit grows with the screen.
- `changes` — a file list for the workspace, grouped by project, with a patch preview. Switch
  between working tree, staged, and base diff modes. Working mode includes untracked new files
  as added files in the file list, patch, stat, name-only, JSON, and API, respecting .gitignore;
  staged mode follows the index only. When working mode has staged changes that are not shown,
  it notes how many and points to `S` / `--staged`. Base mode resolves the recorded base branch
  to its upstream when configured (falling back to the stored base commit) and reports the
  resolved base and any fallback warning; staged mode never scans untracked content, and working/base
  modes scan each untracked file once with cached metadata. Untracked listing covers the first 2000
  files with a total/truncation notice in the header, surfaces nested repositories/directories as
  unexpanded entries with warnings, and handles huge or binary untracked files with bounded reads.
  The header shows when the diff was fetched and refreshes on re-entry, window focus, and `r`. `Enter` toggles directories and focuses the patch while the file tree stays visible;
  `W` toggles word wrap, `h` / `l` pan long lines when unwrapped, `0` resets the pan, `f` opens
  a fullscreen Changes view, and `Esc` returns to the tree or split view.
- `activity` — a live log of `create`, `add`, `remove`, `ws rm`, and `exec` runs, with the job
  title, key parameters, workspace, projects, streamed output, and the exit status of each job.
  The run dialog lists the projects it will run in (or all projects).

Every action maps to an existing command, but confirmation is required before anything destructive:
create and add use the same project scan, base-branch selection, and AI/manual branch naming as
the CLI, then end with a final preview of the workspace path, branch, intent, AGENTS.md source,
and every project's base and worktree; conflicts such as an existing workspace directory, target
path, or branch are checked before running. Removal builds a live plan from the current state and
lists every affected project, worktree path, branch action, uncommitted changes, unpushed commits,
and unmerged commits against base, plus the workspace directory and the non-Git files it deletes.
Unpushed or unmerged commits block branch deletion unless you keep branches (`b`) or explicitly
turn on force branch deletion (`x`); dirty worktrees need `f`. If state changes while the dialog
is open, confirming revalidates against the latest plan and shows the updated plan. exec asks for
the command and runs it through `sh -c` in every project.

Creating a workspace ends with an agent tools dialog. `Nothing` is the default; pick `Orca` to see
the workspace path, the editable project name prefilled from the intent, and whether it will
create or reuse an existing Orca project before confirming. The core calls the Orca CLI, registers
the workspace folder as a project, and names it; a successful attach switches to Orca, falling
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
| `1` / `2` / `3` | Overview / changes / activity |
| `m` | Context menu for the selected workspace or project |
| `Enter` | Open the selection, show a menu, or focus the patch |
| `Esc` | Go back |
| `n` | New workspace |
| `a` | Add a project to the selected workspace |
| `x` | Run a command in every project |
| `d` / `D` | Changes for all projects / for the selected project |
| `w` / `S` / `b` | Changes view: working tree / staged / base |
| `A` | Changes view: toggle all projects and the selected project |
| `h` / `l` / `0` | Changes view, focused patch: pan left or right, reset the pan |
| `e` | Activity view: stop the running job |
| `r` | Refresh the workspace list and status |
| `F` | Fetch remotes for the selected workspace and refresh status |
| `u` | Upgrade to the latest release, or check for updates |
| `y` / `o` | Copy / open the selected path |
| `/` | Filter workspaces (opens the switcher when the sidebar is hidden) |
| `Ctrl+P` or `:` | Command palette and workspace/project switcher |
| `t` | Theme picker with live preview |
| `s` | Settings dialog (language) |
| `?` | Keyboard help |
| `q` or `Ctrl+C` | Quit |

Inside the changes view, `S` selects the staged diff.

Press `s` to open settings. The first global setting is language, selectable as `English` or
`简体中文`. Choosing a language applies immediately to every view, dialog, hint, and toast and is
saved by the core to `~/.grazing/settings.json`; the same file is read by `grazing settings`. When
no language is stored, the TUI follows the system language (Chinese systems use `简体中文`,
otherwise English). The dashboard is fully localized, including overlays and help.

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
mode-specific overrides on top of `[theme.custom]`. Setting a non-empty `NO_COLOR` or
`TERM=dumb` renders the dashboard in a monochrome theme without changing the saved theme.

The git columns are explicit: `ahead` counts the commits on top of the resolved base ref (the
recorded base branch, its configured upstream when the local branch stays behind it, or the
stored base commit), `sync yes` means that base ref has commits to bring in, `pull` counts the
commits behind it, `push` counts commits that are not pushed to the remote yet, and `conflict`
counts files with merge conflicts. ahead/behind never fetch automatically; press `F` (or run
`grazing status --fetch`) to update from remotes. The project detail line repeats them in words
and breaks changes down into staged, unstaged, and untracked counts. Sidebar rows for unselected
workspaces use the workspace list data (refreshed about every two minutes), show its refresh age,
and never display a green clean dot without a fresh status snapshot.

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
dashboard does not stop it; a running job continues in the background.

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
usage, jobs, and a Server-Sent Events feed for job output.

Agent tool handoff is a core capability rather than a client script: `GET /api/agent-tools` lists
the available targets, `POST /api/agent-tools/preview` reports whether a path already maps to a
project, `POST /api/agent-tools/attach` registers a workspace path with the chosen tool, and
`POST /api/agent-tools/open` switches to that tool on the workspace. Orca is the first target; the
core resolves its CLI from `GRAZING_ORCA`, `PATH`, the macOS app bundle, and the standard Windows
`LocalAppData` and `Program Files` locations, so launching the core from outside an Orca terminal
still works.

Platform settings are owned and persisted by the core in `~/.grazing/settings.json`:
`GET /api/settings` returns the stored settings and effective language, and `PUT /api/settings`
updates them. `GET /api/workspaces/{id}/removal-plan` returns the same live removal plan the CLI
uses, and `POST /api/build/preview` returns the create/add preview and conflict checks.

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

### --skill

Print the official agent skill Markdown and exit. The skill is embedded in the binary, so it works from any directory without a Git repository, configuration, network, or core service:

```bash
grazing --skill
grazing --skill > ~/.claude/skills/grazing/SKILL.md
```

The source of truth is [`skills/grazing/SKILL.md`](skills/grazing/SKILL.md).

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

### settings

Read or change global platform settings. Settings live in `~/.grazing/settings.json`, separate
from the workspace registry and service data, and are shared by the CLI, the core, and every
client.

```bash
grazing settings
grazing settings --json
grazing settings --language en
grazing settings --language zh-CN --json
grazing settings --language system
```

`--language` accepts `en`, `zh-CN`, or `system`; `system` removes the stored choice so the
effective language follows the system locale. The JSON output includes the stored settings, the
effective language, warnings, and the config path. A missing or corrupt settings file safely
falls back to defaults with a warning, and writes are locked and atomic while preserving unknown
future fields.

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

When `--base` is omitted in a non-interactive run, each project's current branch is used; its configured upstream is followed during diff, status, exec --changed, and removal while the local branch stays behind it.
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
workspace. The command builds a live plan and lists the worktree path, branch action, uncommitted
changes, unpushed commits, and unmerged commits against base. Untracked or modified files cause
the command to stop unless `--force` is given; deleting a branch with unpushed or unmerged commits
is blocked unless `--keep-branches` or `--force-branch` is passed. In a non-interactive session,
`--yes` is required.

| Option | Description |
| --- | --- |
| `-w, --workspace <ID\|GROUP/NAME\|PATH>` | Workspace reference or path. Inferred from the current directory. |
| `-p, --project <NAME>` | Project to remove. Inferred from the current worktree, otherwise prompted. |
| `--keep-branches` | Keep the workspace branch in the source project. |
| `-f, --force` | Remove a worktree that has uncommitted changes. |
| `--force-branch` | Delete branches even when they have unpushed or unmerged commits. |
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

Show one workspace with the state of every project: branch, recorded base, dirty files broken
down into staged, unstaged, and untracked, commits ahead of and behind the resolved base ref,
unpushed commits, conflicts, and the latest commit.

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

PROJECT  BRANCH        BASE  DIRTY  STAGED  UNSTAGED  UNTRACKED  AHEAD  BEHIND  UNPUSHED  CONFLICT  LAST
api      uo-work-tree  main      2       1         1          0      3       1         2         -  1h ago  5f2c1ab  add /auth
web      uo-work-tree  main  clean       0         0          0      1       0         1         -  3h ago  8d0b4c2  passkey button

2 projects  ·  2 dirty  ·  0 conflicts  ·  4 ahead  ·  1 behind  ·  3 unpushed
ahead/behind compare against the local base ref or its upstream when configured (no fetch); run `grazing status --fetch` to update from remotes
```

The target can be an ID, `GROUP/NAME`, a bare name when it is unique, or a path. Inside a
workspace, the target can be omitted. `--fetch` fetches each project's remote first; it is the
only network access and failures are reported as warnings. `--json` includes staged, unstaged,
and untracked counts per project, the resolved base (ref, merge base, fallback and warning), the
latest commit, and a summary. ahead/behind compare against the resolved base ref or stored base
commit; without `--fetch` remote-tracking refs may lag the remote.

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
`--staged` for the index and `--base` for everything since the merge base of the recorded base
branch and HEAD (the branch's fork point).

```bash
grazing diff
grazing diff --stat
grazing diff --staged
grazing diff --base -p api
grazing diff apps/uo-work-tree --name-only --json
```

Patches are grouped by project. `--stat` shows a diffstat, `--name-only` lists changed files,
and `-p/--project` limits the output to selected projects. Working mode includes untracked new
files (respecting `.gitignore`) as added files in the files list, patch, stat, name-only, JSON,
and API; oversized or binary untracked files are handled with bounded reads. Staged mode follows
the index only, never scans untracked content, and does not include untracked files. When working
mode has staged changes that are not shown, it prints a note with the staged file count and points
to `--staged`. Untracked scanning lists at most 2000 files, exposes the total in `untracked` with
`untracked_truncated: true` on JSON/API (plus warnings/notes), and represents nested Git
repositories or directories as unexpanded `untracked` entries with a warning; unreadable files
remain surfaced as warnings/API errors.

`--base` resolves each project's recorded base branch: if the recorded local branch has a
configured upstream and the local branch is behind or equal to it, the upstream is used; if the
base branch was rewritten, recreated, or deleted, grazing falls back to the base commit stored
when the workspace was created (or its merge base with HEAD) and surfaces the fallback and a
warning in both human and JSON output. It compares the selected merge base to the working tree,
so commits added to the base branch after the workspace branched off do not appear as reverse
changes, and it includes untracked new files as added files in the files list, patch, stat,
name-only, JSON, and API. Multiple merge bases (criss-cross merges) prefer the candidate on the
base branch's first-parent history.

File entries carry a `status` (`modified`, `added`, `deleted`, `renamed`, `type_changed`,
`unmerged`, `untracked`), `old_path` for renames, and `too_large` for oversized untracked text.
The latest valid registry snapshot is written atomically to both `workspace.json` and
`workspace.json.bak`, so recovery keeps recorded bases/intents. Renamed files show the new path
(and `old_path`); patch requests accept the new path and optional `--old-path` / `old_path` query
and return the complete rename patch; custom untracked patches use Git-compatible quoting that
`git apply` accepts. Paths are read and
passed literally (NUL-delimited, no quoting heuristics), so tabs, quotes, backslashes, newlines,
non-ASCII names, and pathspec metacharacters such as `[1]` or `*` never match another file.
Merge conflicts are deduplicated to one entry with `unmerged` status and combined diff hunks
(`diff --cc` / `@@@`) are rendered. Patch text preserves trailing whitespace and blank context
lines, escapes invalid non-UTF-8 bytes as `\xNN` with `escaped: true`, and is capped at 2 MiB on a
line boundary with `truncated`, `bytes`, and `limit` metadata instead of injecting a marker into
the patch. `--stat --json` includes `stat`; top-level JSON errors return an `error` object; API
user errors use stable 4xx codes instead of generic 500 internal errors; project errors are
returned in `errors` and surfaced by TUI/Desktop while successful projects remain visible.

| Option | Description |
| --- | --- |
| `-p, --project <NAME>` | Only diff this project; repeatable. |
| `--staged` | Diff the index instead of the working tree. |
| `--base` | Diff from the resolved merge base (recorded base branch, its upstream, or the stored base commit) to the working tree. |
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
with uncommitted changes or commits ahead of their resolved base.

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
leaves the branches in the source projects. Before asking, the command builds a live plan and
shows every project with its worktree path, branch action, uncommitted changes, unpushed commits,
and unmerged commits against base, plus the workspace directory and the non-Git files it removes.
Untracked or modified files cause the command to stop unless `--force` is given. Deleting a
branch with unpushed or unmerged commits is blocked unless `--keep-branches` or
`--force-branch` is passed; `--force` only covers dirty worktrees. `--dry-run` and `--json`
include the full plan and blockers. The workspace is also removed from the registry; if its
directory already disappeared, the registry entry and branches are cleaned up.

| Option | Description |
| --- | --- |
| `--keep-branches` | Keep the workspace branch in every project. |
| `-f, --force` | Remove worktrees that have uncommitted changes. |
| `--force-branch` | Delete branches even when they have unpushed or unmerged commits. |
| `--dry-run` | Show what would be removed without changing anything. |
| `-y, --yes` | Skip the confirmation prompt. Required in a non-interactive session. |
| `--json` | Print the result as JSON. |

The registry is created automatically by the first command. `ws` also imports workspace
directories that are missing from the registry. Every save atomically writes both
`workspace.json` and `workspace.json.bak`; a corrupt, truncated, empty, or missing primary is
restored from the backup (moving a corrupt primary aside as `workspace.corrupt-*.json`) preserving
IDs, bases, upstreams, and intents. Only if both files are unusable is the registry rebuilt from
workspace directories, with an explicit warning. Registered workspaces whose directory disappeared
are marked `present: false` in JSON and produce a warning in human output.

## Repository layout

```text
crates/grazing-schema    shared domain and wire types
crates/grazing-protocol  API paths, event names, and request/response payloads
crates/grazing-domain    registry, Git, status, diff, and usage behavior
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

TUI visual, component, spacing, copy, and interaction standards are documented in [UI.md](UI.md),
with the full audit record in [UI_AUDIT.md](UI_AUDIT.md). The in-browser dashboard replica follows
the same tokens and component rules.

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
Pages with **GitHub Actions** as the source. Pushing docs, workflow, or installer changes to
`main` rebuilds and deploys the site automatically; the **Pages** workflow can also be run
manually from `main`.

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
