export const runtimeEn = {
  navLabel: 'Runtime',
  label: '03 — Local runtime',
  title: 'One workspace running.',
  titleAccent: 'No guessing which one.',
  body:
    'A project declares how to start and stop its local stack once in .grazing/runtime.toml. grazing keeps a single active workspace per project source, runs the activate and stop commands for you, waits for every service URL to pass an HTTP health check, and streams the whole switch into a live log. If anything fails, the previous workspace stays active.',
  contractTitle: 'The runtime contract',
  contractBody:
    '.grazing/runtime.toml lives at the project source root (the directory that contains your repositories). Commands run through sh -c (cmd /C on Windows) with the workspace path as the working directory.',
  fields: [
    { name: 'runtime.activate', desc: 'Required shell command that starts the workspace services. Exit 0 means success.' },
    { name: 'runtime.stop', desc: 'Required shell command that stops the active workspace services.' },
    { name: 'runtime.verify', desc: 'Optional identity check run after health passes. Exit 0 means verified.' },
    { name: 'runtime.health_timeout', desc: 'Optional seconds to wait for all service URLs to become healthy (default 15).' },
    { name: 'runtime.command_timeout', desc: 'Optional seconds before a runtime command is terminated (default 300).' },
    { name: 'runtime.services[]', desc: 'name + url pairs checked with HTTP GET; 2xx and 3xx count as healthy.' },
    { name: 'runtime.params[]', desc: 'name + optional label + default. Values are passed as GRAZING_PARAM_<NAME>.' }
  ],
  envTitle: 'Environment passed to commands',
  envBody: 'Every command receives the workspace, repository map, and resolved parameter values:',
  envVars: [
    ['GRAZING_WORKSPACE_ID', 'active workspace id'],
    ['GRAZING_WORKSPACE_NAME', 'workspace name'],
    ['GRAZING_WORKSPACE_PATH', 'workspace worktree root (also the working directory)'],
    ['GRAZING_REPOS', 'JSON object mapping repo name to worktree path'],
    ['GRAZING_PARAM_<NAME>', 'resolved runtime parameter (override > remembered > default)']
  ],
  exampleTitle: 'Example runtime.toml',
  stateTitle: 'Switching, rollback, and restart recovery',
  stateItems: [
    'Activate holds a per-project lock: concurrent switches or stops return runtime_busy (409).',
    'Order: activate exit 0 → poll every service URL until healthy or health_timeout → optional verify → commit the new active workspace.',
    'Any failure keeps the old active workspace and automatically re-activates it; if rollback fails the project is marked failed with the old target recorded and an error in the log.',
    'State is persisted in ~/.grazing/runtime.json, not the workspace registry. After a Core restart real health probes decide between running and degraded — a stale file never claims a dead service is running.',
    'The last values used for each workspace are remembered and prefilled the next time you switch back to it.'
  ],
  cliTitle: 'CLI',
  cliCommands: [
    { cmd: 'grazing run apps/checkout --param webid=web-7 --json', desc: 'Switch the project runtime to this workspace and wait for the result.' },
    { cmd: 'grazing run status --json', desc: 'Inspect active workspace, services, health, and last error.' },
    { cmd: 'grazing run logs apps/checkout', desc: 'Show the bounded runtime log stream.' },
    { cmd: 'grazing run stop --json', desc: 'Run the stop command and clear the active workspace.' }
  ],
  clientsTitle: 'TUI and Web',
  clientsBody:
    'The TUI shows the active runtime in the top bar and marks the running workspace in the sidebar, shows a runtime strip on Overview, opens a prefilled parameter dialog on R, shows services, health, params, and logs in the v overlay, and disables switching when no contract exists. All clients talk only to the Core HTTP API and SSE stream — nothing reads files or executes commands directly. Desktop support is intentionally deferred to a later pass. Try it in the dashboard above: press R to switch the active workspace and v to inspect the runtime log.',
  example: `[runtime]
activate = "./scripts/activate.sh"
stop = "./scripts/stop.sh"
verify = "./scripts/verify.sh"
health_timeout = 15

[[runtime.services]]
name = "web"
url = "http://127.0.0.1:5173"

[[runtime.services]]
name = "api"
url = "http://127.0.0.1:8080/health"

[[runtime.params]]
name = "webid"
label = "Web ID"
default = "default"`
};
