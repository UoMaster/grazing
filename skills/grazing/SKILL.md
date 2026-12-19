---
name: grazing
description: "Manage multi-project Git worktree workspaces with grazing: inspect Git projects, create one feature workspace across several repositories, check status and diffs across the workspace, and run commands in its worktrees. Use when the user mentions grazing, asks to create or inspect a multi-repo feature workspace, or wants cross-project Git worktree status, diffs, paths, or parallel command execution."
---

# grazing

`grazing` manages multi-project Git worktree workspaces. One workspace is one feature across several projects: every selected project gets a real Git worktree on a new branch with the same name as the workspace, based on a recorded base branch for that project. The product includes a CLI, an interactive TUI dashboard, and a local core service that backs the dashboard.

Workspaces are ordinary Git worktrees. Run normal `git` commands inside each project worktree.

## Product boundary

- grazing creates workspaces and provides information: status, diffs, paths, parallel command execution, usage, and workspace management.
- grazing intentionally does not perform Git write operations: it does not commit, push, open pull requests, merge, or sync branches. Use `git`, lazygit, or `gh` directly inside the worktrees.
- The Orca integration only registers a workspace folder as an Orca project and opens or switches to it. It never starts an agent or sends the first task. Do not ask grazing to perform Git operations or to start an agent for you.

## Learn the current CLI

The installed binary is the authority for command syntax. Start with:

```bash
grazing --help
grazing <command> --help
```

Do not run bare `grazing` for discovery: in a terminal it opens the interactive TUI dashboard. Without a terminal it prints help and exits with status 2. `grazing --skill` prints this skill file to stdout and exits 0 without touching the repository, configuration, or core service.

CLI and JSON output are English.

## State and locations

- Workspaces live under `~/.grazing/workspace/`. A workspace created from projects in `~/Code/apps` named `feat-auth` lives at `~/.grazing/workspace/apps/feat-auth/`, with one worktree directory per project inside it. Older ungrouped workspaces directly under `~/.grazing/workspace/<name>` are also supported.
- `~/.grazing/workspace.json` is the workspace registry (IDs, source directories, branches, base branches, intents). `~/.grazing/registry.lock` serializes CLI writes.
- `~/.grazing/settings.json` stores platform settings; `~/.grazing/config.toml` stores TUI theme settings; `~/.grazing/model.config.json` stores model credentials; `~/.grazing/service.json` stores the local core registration and token.
- Registry and service files are managed by grazing. Do not hand-edit them. If the registry is lost, grazing rebuilds it from workspace directories, but recorded base branches and intents cannot be recovered.

## Address a workspace

Commands that take `[TARGET]` (`status`, `diff`, `path`, `ws show`, `ws rm`) accept a workspace ID, `GROUP/NAME`, a bare name when it is unique, or a path. Inside a workspace or project worktree, omit the target and grazing infers it from the current directory. `add`, `remove`, and `exec` take `-w, --workspace <ID|GROUP/NAME|PATH>` instead.

## Core workflows

### Inspect projects: doctor

```bash
grazing doctor --dir ~/Code/apps
grazing doctor --dir ~/Code/apps --json
```

Lists Git projects in a directory with branch and status. Non-Git directories are ignored; repositories without commits are shown as `no commits`.

### Create a workspace: create

```bash
grazing create feat-auth --dir ~/Code/apps \
  --project api --project web --base api=main --base web=develop

grazing create --describe "add passkey login" --pick 1 --dir ~/Code/apps \
  --project api --project web --yes
```

- Every selected project gets a new branch named after the workspace, checked out at `~/.grazing/workspace/<projects-dir>/<name>/<project>`.
- `-b, --base [PROJECT=]BRANCH` sets the base for all projects or for one project; repeatable. When omitted in a non-interactive run, each project's current branch is used.
- `--describe` asks the configured model for three branch names; `--pick` (1-3) chooses one without prompting and requires `--describe`. `--intent` records intent without generating a name. A positional name and `--describe` cannot be combined.
- `AGENTS.md` (or `agents.md`) in the projects directory is copied to the workspace root unless `--skip-agents` is passed.
- grazing prints a plan and asks for confirmation in a terminal. `-y, --yes` skips the prompt. Non-interactive runs never prompt, but require a workspace name or `--describe`, explicit `--project` entries, and resolvable bases.
- The workspace path is copied to the clipboard in an interactive terminal after success unless `--no-copy` is passed; `--json` runs never touch the clipboard.
- If the workspace directory or branch already exists, `create` aborts before changing anything; worktree failures are rolled back.

### Check state: status

`status` is the most-used command. Ground decisions in its real output.

```bash
grazing status
grazing status apps/feat-auth --fetch --json
```

Shows every project's branch, recorded base, dirty counts (staged, unstaged, untracked), commits ahead of and behind the local base ref, unpushed commits, conflicts, and latest commit. `--fetch` fetches remotes first and is the only network access; failures are warnings. Without `--fetch`, ahead/behind use local refs and may lag the remote.

### Review changes: diff

```bash
grazing diff
grazing diff --stat
grazing diff --staged
grazing diff --base -p api
grazing diff apps/feat-auth --name-only --json
```

- Default mode shows unstaged working-tree changes; `--staged` shows the index. Both follow `git diff` and exclude untracked files, printing a note with how many untracked files were omitted.
- `--base` compares each project against its recorded base branch chosen at creation: the baseline is the merge base of that base branch and `HEAD`, compared to the current working tree. This excludes commits added to the base branch after branching off and includes untracked new files as added files in patch, stat, `--name-only`, and JSON output (with bounded handling for huge or binary files). `--base` and `--staged` cannot be combined.
- `-p, --project <NAME>` filters to specific projects; repeatable. `--stat` and `--name-only` cannot be combined. `--json` prints structured output.

### Paths and commands: path, exec

```bash
cd "$(grazing path apps/feat-auth)"
cd "$(grazing path -p api)"
grazing path --json

grazing exec -- cargo test
grazing exec -p api -p web --jobs 4 -- npm run lint
grazing exec --changed --json -- git status --short
grazing exec --shell -- 'npm test 2>&1 | tail -20'
```

`path` prints the workspace root or one project's worktree with `-p, --project`; `--json` includes workspace, ID, project, path, and whether it exists on disk.

`exec` runs a command in every project of a workspace in parallel (default: CPU count, capped at 8). Use `--` before commands with flags. Options: `-w, --workspace`, `-p, --project` (repeatable), `-j, --jobs`, `--fail-fast`, `--timeout <SECONDS>`, `--shell` (runs through `sh -c` or `cmd /C`), `--changed` (only projects with uncommitted changes or commits ahead of base), `--json`, and `--jsonl`. Commands get `GRAZING_WORKSPACE`, `GRAZING_WORKSPACE_PATH`, `GRAZING_PROJECT`, `GRAZING_PROJECT_PATH`, `GRAZING_BRANCH`, and `GRAZING_BASE` (when recorded). Exit status is 0 only when every project succeeds.

### Manage projects and workspaces

```bash
grazing add --workspace apps/feat-auth --project db --base origin/main
grazing projects
grazing projects api --json
grazing projects --workspace apps/feat-auth --dirty
grazing ws
grazing ws show apps/feat-auth
grazing ws show apps/feat-auth --json
grazing usage
grazing usage --json
```

- `add` adds one or more projects to an existing workspace on the workspace's existing branch. Flags: `-w, --workspace`, `--dir`, `-p, --project` (repeatable), `-b, --base`, `-y, --yes`, `--json`. Inside a workspace, `-w` can be omitted. Non-interactive runs require `--project`.
- `projects [PROJECT]` lists every project across workspaces with branch, status, and worktree path. The positional filter is a case-insensitive substring. Flags: `-w, --workspace`, `--dirty`, `--missing`, `--json`.
- `ws` (alias `workspace`) lists workspaces; `ws ls`, `ws show [TARGET]`, and `ws rm [TARGET]` operate on them. `--json` works on `ws`, `ws ls`, `ws show`, and `ws rm`.
- `usage` reports runtime memory of running grazing processes and workspace disk usage; `--no-disk` skips the disk scan.

### Destructive removal: ws rm, remove

```bash
grazing ws rm apps/feat-auth --dry-run
grazing ws rm apps/feat-auth --yes
grazing remove --workspace apps/feat-auth --project db --yes
```

- `ws rm` deletes the workspace directory, every project worktree, and the workspace branch by default. `remove` deletes one project from a workspace; the last project cannot be removed this way.
- Both build a live removal plan listing worktree paths, branch actions, uncommitted changes, unpushed commits, and unmerged commits against base.
- Dirty worktrees block removal unless `-f, --force` is passed. Deleting a branch with unpushed or unmerged commits is blocked unless `--keep-branches` or `--force-branch` is passed; `--keep-branches` leaves the branch in each source project. `--force` does not override branch blockers.
- `--dry-run` previews the plan and blockers without changing anything (it does not require `--yes`). Non-interactive deletion requires `-y, --yes`; interactive deletion prompts with default false.
- Never run `ws rm` or `remove` without explicit user intent.

### Other global commands

```bash
grazing settings --json
grazing settings --language zh-CN
grazing model status --json
grazing model login --api-key "$DEEPSEEK_API_KEY" --model deepseek-flash
grazing serve
grazing service status --json
grazing service start
grazing service stop
grazing upgrade --json
```

- `settings` reads or writes `~/.grazing/settings.json`; `--language` accepts `en`, `zh-CN`, or `system`.
- `model login` verifies and stores DeepSeek credentials in `~/.grazing/model.config.json`; non-interactive use requires `--api-key` or `DEEPSEEK_API_KEY`, with `--model`, optional `--base-url` (or `DEEPSEEK_BASE_URL`), and `--json`. `model status --json` masks the key; `model logout` removes it.
- `serve [--host HOST] [--port PORT] [--service]` runs the local core service (default `127.0.0.1:47821`). `service status|start|stop|restart` manages it. Clients lazily start the core; stopping the dashboard does not stop running jobs.
- `upgrade [--json]` downloads, verifies, and replaces the binary with the latest GitHub release. It refuses while the core has queued or running jobs.

## TUI and Orca

Run bare `grazing` only in a user's terminal to open the interactive dashboard. After creating a workspace, the dashboard ends with an agent tools dialog; choose Orca to register the workspace folder as an Orca project, optionally name it (prefilled from the workspace intent), and switch to Orca. The same dialog is available from the workspace context menu (`m` or right-click) and the `Ctrl+P` palette for existing workspaces. It creates or reuses an Orca project only; it does not launch an agent or send a task.

## Rules for agents

- Prefer `--json` where supported (verify with `grazing <command> --help`); parse JSON instead of human output.
- Verify syntax against the installed binary before running unfamiliar commands. Do not assume flags from older documentation.
- Never launch interactive TUI, login, or prompt flows from automation. Pass explicit flags (`--project`, workspace name or `--describe`, `--base`, `--yes` for deletes); non-TTY sessions error instead of prompting.
- Never run destructive commands without the user's explicit intent. Preview with `--dry-run`, respect blockers, and never force past dirty worktrees or unpushed/unmerged commits without confirmation.
- Do not hand-edit `~/.grazing` state files or move/delete workspace directories manually; use grazing commands so worktrees, branches, and the registry stay consistent.
- Use `git` directly inside worktrees for commits, branches, pushes, merges, and syncing.
