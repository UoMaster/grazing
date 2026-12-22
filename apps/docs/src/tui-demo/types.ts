import type { TuiTheme } from './themes';

export type View = 'overview' | 'changes' | 'activity';
export type Focus = 'sidebar' | 'main';
export type DiffMode = 'working' | 'staged' | 'base';
export type ToastKind = 'info' | 'success' | 'error';
export type LogKind = 'command' | 'output' | 'stderr' | 'success' | 'error' | 'dim';
export type ConfirmLineKind = 'text' | 'muted' | 'warning' | 'error';

export type LastCommit = {
  hash: string;
  subject: string;
  when: string;
};

export type Project = {
  name: string;
  branch: string;
  base: string;
  dirty: number;
  staged: number;
  unstaged: number;
  untracked: number;
  ahead: number | null;
  behind: number | null;
  unpushed: number | null;
  conflicts: number;
  last: LastCommit | null;
  present: boolean;
  error?: string;
};

export type Workspace = {
  id: string;
  group: string;
  name: string;
  reference: string;
  branch: string;
  intent?: string;
  source: string;
  path: string;
  agents: boolean;
  projects: Project[];
};

export type FileEntry = {
  project: string;
  path: string;
  additions: number;
  deletions: number;
  binary?: boolean;
};

export type LogLine = {
  text: string;
  kind: LogKind;
  pause?: number;
};

export type RuntimePhase = 'unconfigured' | 'stopped' | 'switching' | 'stopping' | 'running' | 'degraded' | 'failed';

export type RuntimeParam = {
  name: string;
  label: string;
  default: string;
};

export type RuntimeService = {
  name: string;
  url: string;
  healthy: boolean | null;
  error?: string;
};

export type RuntimeActive = {
  workspaceId: string;
  reference: string;
  params: Record<string, string>;
};

export type RuntimeLogLine = {
  seq: number;
  at: number;
  stream: string;
  text: string;
};

export type RuntimeProject = {
  source: string;
  configured: boolean;
  configError?: string;
  phase: RuntimePhase;
  active: RuntimeActive | null;
  pending?: string | null;
  pendingWorkspaceId?: string | null;
  pendingParams?: Record<string, string>;
  params: RuntimeParam[];
  services: RuntimeService[];
  verify?: { ok: boolean; error?: string } | null;
  lastError?: string | null;
  switchedAt?: number | null;
  workspaces: Record<string, Record<string, string>>;
  logs: RuntimeLogLine[];
};

export type DemoCommand =
  | { kind: 'newWorkspace' }
  | { kind: 'agentTools' }
  | { kind: 'addProject' }
  | { kind: 'runAll' }
  | { kind: 'runIn'; project: string }
  | { kind: 'changes'; project?: string }
  | { kind: 'overview' }
  | { kind: 'activity' }
  | { kind: 'refresh' }
  | { kind: 'upgrade' }
  | { kind: 'copyWorkspacePath' }
  | { kind: 'copyProjectPath'; project: string }
  | { kind: 'openWorkspacePath' }
  | { kind: 'openProjectPath'; project: string }
  | { kind: 'removeWorkspace' }
  | { kind: 'removeProject'; project: string }
  | { kind: 'help' }
  | { kind: 'theme' }
  | { kind: 'settings'; selected: number }
  | { kind: 'palette' }
  | { kind: 'settings' }
  | { kind: 'fetch' }
  | { kind: 'quit' }
  | { kind: 'selectWorkspace'; id: string }
  | { kind: 'selectProject'; workspaceId: string; project: string }
  | { kind: 'runtimeRun' }
  | { kind: 'runtimeStop' }
  | { kind: 'runtimeLogs' };

export type PaletteItem = {
  label: string;
  hint: string;
  command: DemoCommand;
};

export type ContextItem = {
  label: string;
  hint: string;
  command: DemoCommand;
};

export type ConfirmAction =
  | { kind: 'removeProject'; workspaceId: string; project: string }
  | { kind: 'removeWorkspace'; workspaceId: string }
  | { kind: 'upgrade'; version: string }
  | { kind: 'cancelJob' }
  | { kind: 'stopRuntime'; workspaceId: string; reference: string }
  | { kind: 'quit' };

export type ConfirmState = {
  title: string;
  lines: { text: string; kind: ConfirmLineKind }[];
  action: ConfirmAction;
  danger: boolean;
  force: boolean;
  keep: boolean;
  forceBranch: boolean;
  toggles: boolean;
};

export type JobEffect =
  | { kind: 'create'; workspace: Workspace }
  | { kind: 'add'; workspaceId: string; projects: Project[] }
  | { kind: 'removeProject'; workspaceId: string; project: string }
  | { kind: 'removeWorkspace'; workspaceId: string }
  | { kind: 'upgrade'; version: string }
  | { kind: 'run' }
  | { kind: 'none' };

export type JobSpec = {
  title: string;
  command: string;
  lines: LogLine[];
  effect: JobEffect;
  result: { kind: ToastKind; text: string };
};

export type BuildMode = 'create' | 'add';
export type BuildStep = 'projects' | 'intent' | 'name' | 'bases' | 'preview';

export type BuildProject = {
  name: string;
  branch: string;
  exists: boolean;
  changes: number;
  hasCommits: boolean;
};

export type BuildState = {
  mode: BuildMode;
  step: BuildStep;
  dir: string;
  filter: string;
  scanning: boolean;
  projects: BuildProject[];
  selected: string[];
  cursor: number;
  intent: string;
  names: string[];
  nameCursor: number;
  namesLoading: boolean;
  manualMode: boolean;
  manual: string;
  chosen: string;
  bases: Record<string, string>;
  baseCursor: number;
  error?: string;
  targetId?: string;
  existing: string[];
};

export type AgentTool = {
  id: string;
  name: string;
  description: string;
  available: boolean;
  reason?: string;
};

export type AgentsStep = 'tools' | 'name';

export type Overlay =
  | { kind: 'help' }
  | { kind: 'palette'; value: string; selected: number }
  | { kind: 'context'; title: string; items: ContextItem[]; selected: number; x?: number; y?: number }
  | { kind: 'confirm'; confirm: ConfirmState }
  | { kind: 'input'; title: string; label: string; hint: string; detail?: string[]; value: string; project?: string; error?: string }
  | { kind: 'picker'; title: string; project: string; value: string; selected: number }
  | { kind: 'build'; build: BuildState }
  | {
      kind: 'agents';
      workspace: string;
      path: string;
      tools: AgentTool[];
      selected: number;
      step: AgentsStep;
      value: string;
      loading: boolean;
      attaching: boolean;
      previewLoading: boolean;
      error?: string;
    }
  | { kind: 'theme'; selected: number; original: TuiTheme; error?: string }
  | { kind: 'settings'; selected: number }
  | { kind: 'runtime' }
  | {
      kind: 'runtimeParams';
      workspaceId: string;
      reference: string;
      source: string;
      fields: { name: string; label: string; value: string }[];
      selected: number;
      error?: string;
    };

export type Toast = {
  id: number;
  text: string;
  kind: ToastKind;
};

export type ChangesState = {
  mode: DiffMode;
  project?: string;
  selected: number;
  collapsed: string[];
  patchFocus: boolean;
  fullscreen: boolean;
  wrap: boolean;
};

export type UpdateState = {
  current: string;
  latest: string;
  available: boolean;
  installed?: string;
};

export type TuiState = {
  workspaces: Workspace[];
  runtimes: Record<string, RuntimeProject>;
  update: UpdateState;
  selected: string | null;
  project: string | null;
  focus: Focus;
  view: View;
  collapsed: string[];
  filter: string;
  filterActive: boolean;
  sidebar: boolean;
  overlays: Overlay[];
  changes: ChangesState;
  lines: LogLine[];
  job: { spec: JobSpec; index: number; startedAt: number } | null;
  toast: Toast | null;
  pendingCopy: { text: string; label: string } | null;
  lastCommand: string;
  history: string[];
  theme: TuiTheme;
  language: 'English' | '简体中文';
  ended: boolean;
  refreshedAt: number;
  seq: number;
};

export type Action =
  | { type: 'selectWorkspace'; id: string }
  | { type: 'cycleWorkspace'; delta: number }
  | { type: 'toggleSidebar' }
  | { type: 'selectProject'; name: string }
  | { type: 'setFocus'; focus: Focus }
  | { type: 'setView'; view: View }
  | { type: 'move'; delta: number; scope?: Focus | 'auto' }
  | { type: 'jump'; last: boolean; scope?: Focus | 'auto' }
  | { type: 'toggleGroup'; group: string }
  | { type: 'filter'; value: string }
  | { type: 'startFilter' }
  | { type: 'endFilter'; clear: boolean }
  | { type: 'back' }
  | { type: 'enter' }
  | { type: 'refresh' }
  | { type: 'toast'; text: string; kind: ToastKind }
  | { type: 'dismissToast'; id: number }
  | { type: 'copy'; text: string; label: string }
  | { type: 'clearCopy' }
  | { type: 'runCommand'; command: DemoCommand }
  | { type: 'openTheme' }
  | { type: 'themeMove'; delta: number }
  | { type: 'themeSelect'; index: number }
  | { type: 'themeApply' }
  | { type: 'themeCancel' }
  | { type: 'openSettings' }
  | { type: 'settingsToggle' }
  | { type: 'fetchRemotes' }
  | { type: 'openPalette' }
  | { type: 'paletteValue'; value: string }
  | { type: 'paletteMove'; delta: number }
  | { type: 'paletteRun' }
  | { type: 'openContext'; project?: string; x?: number; y?: number }
  | { type: 'contextMove'; delta: number }
  | { type: 'contextRun' }
  | { type: 'confirmToggle'; option: 'force' | 'keep' | 'forceBranch' }
  | { type: 'confirmRun' }
  | { type: 'modalValue'; value: string }
  | { type: 'modalMove'; delta: number }
  | { type: 'modalSubmit' }
  | { type: 'history'; delta: number }
  | { type: 'closeOverlay' }
  | { type: 'buildDir'; value: string }
  | { type: 'buildScan' }
  | { type: 'buildScanDone'; projects: BuildProject[] }
  | { type: 'buildFilter'; value: string }
  | { type: 'buildMove'; delta: number }
  | { type: 'buildToggle' }
  | { type: 'buildToggleAll' }
  | { type: 'buildIntent'; value: string }
  | { type: 'buildNamesLoading' }
  | { type: 'buildNamesDone'; names: string[] }
  | { type: 'buildManual'; value: string }
  | { type: 'buildManualMode'; value: boolean }
  | { type: 'buildNameMove'; delta: number }
  | { type: 'buildNameUse' }
  | { type: 'buildNext' }
  | { type: 'buildBack' }
  | { type: 'baseMove'; delta: number }
  | { type: 'pickerOpen'; project: string }
  | { type: 'pickerValue'; value: string }
  | { type: 'pickerMove'; delta: number }
  | { type: 'pickerChoose' }
  | { type: 'chooseBase'; project: string; base: string }
  | { type: 'buildCreate' }
  | { type: 'agentTools' }
  | { type: 'agentMove'; delta: number }
  | { type: 'agentChoose' }
  | { type: 'agentPreview' }
  | { type: 'agentBack' }
  | { type: 'agentValue'; value: string }
  | { type: 'agentSubmit' }
  | { type: 'jobLine' }
  | { type: 'jobFinish' }
  | { type: 'jobCancel' }
  | { type: 'openCancelJob' }
  | { type: 'quitRequest' }
  | { type: 'restart' }
  | { type: 'setDiffMode'; mode: DiffMode }
  | { type: 'changesScope' }
  | { type: 'selectRow'; index: number }
  | { type: 'toggleDir' }
  | { type: 'foldLeft' }
  | { type: 'foldRight' }
  | { type: 'toggleFullscreen' }
  | { type: 'toggleWrap' }
  | { type: 'patchFocus'; value: boolean }
  | { type: 'runSubmit'; value: string }
  | { type: 'runtimeParamValue'; index: number; value: string }
  | { type: 'runtimeParamMove'; delta: number }
  | { type: 'runtimeParamSelect'; index: number }
  | { type: 'runtimeFinish'; source: string };
