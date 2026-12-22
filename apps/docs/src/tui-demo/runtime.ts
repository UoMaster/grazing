import { tuiT, tuiTr } from './copy';
import type { DemoCommand, RuntimeLogLine, RuntimeProject, RuntimeService, TuiState, Workspace } from './types';

function log(seq: number, stream: string, text: string): RuntimeLogLine {
  return { seq, at: Date.now(), stream, text };
}

export function initialRuntimes(): Record<string, RuntimeProject> {
  return {
    '~/Code/apps': {
      source: '~/Code/apps',
      configured: true,
      phase: 'running',
      active: {
        workspaceId: 'ws-checkout',
        reference: 'apps/checkout',
        params: { webid: 'default', mode: 'dev' }
      },
      pending: null,
      params: [
        { name: 'webid', label: 'Web ID', default: 'default' },
        { name: 'mode', label: 'Mode', default: 'dev' }
      ],
      services: [
        { name: 'web', url: 'http://127.0.0.1:5173', healthy: true },
        { name: 'api', url: 'http://127.0.0.1:8080/health', healthy: true }
      ],
      verify: { ok: true },
      lastError: null,
      switchedAt: Date.now() - 120000,
      workspaces: {
        'ws-hotfix': { webid: 'hotfix-2', mode: 'dev' }
      },
      logs: [
        log(1, 'system', '▸ Switch to apps/checkout'),
        log(2, 'stdout', 'starting web and api'),
        log(3, 'system', '✓ Running apps/checkout')
      ]
    },
    '~/Code/labs': {
      source: '~/Code/labs',
      configured: false,
      phase: 'unconfigured',
      active: null,
      pending: null,
      params: [],
      services: [],
      verify: null,
      lastError: null,
      workspaces: {},
      logs: []
    }
  };
}

export function runtimeForSource(state: TuiState, source: string | undefined): RuntimeProject | undefined {
  return source ? state.runtimes[source] : undefined;
}

export function runtimeForWorkspace(state: TuiState, workspace: Workspace | undefined): RuntimeProject | undefined {
  return runtimeForSource(state, workspace?.source);
}

export type RuntimeTone = 'success' | 'warning' | 'danger' | 'accent' | 'muted';

export type RuntimeBadge = {
  text: string;
  tone: RuntimeTone;
};

export function runtimeBadgeForWorkspace(
  state: TuiState,
  workspace: Workspace | undefined,
  language: TuiState['language']
): RuntimeBadge | null {
  const project = runtimeForWorkspace(state, workspace);
  if (!project || !workspace) return null;
  const active = project.active?.workspaceId === workspace.id;
  const pending = project.pendingWorkspaceId === workspace.id;
  const t = (en: string) => tuiT(language, en);
  if (project.phase === 'running' && active) return { text: `● ${t('Running')}`, tone: 'success' };
  if (project.phase === 'degraded' && active) return { text: `! ${t('Degraded')}`, tone: 'warning' };
  if (project.phase === 'switching' && (pending || (active && !project.pendingWorkspaceId))) {
    return { text: `● ${t('Switching')}`, tone: 'accent' };
  }
  if (project.phase === 'stopping' && active) return { text: `● ${t('Stopping')}`, tone: 'accent' };
  if (project.phase === 'failed' && active) return { text: `✕ ${t('Failed')}`, tone: 'danger' };
  return null;
}

export type RuntimeChromeEntry = {
  prefix: string;
  reference: string;
  tone: RuntimeTone;
};

export function runtimeChromeEntries(
  state: TuiState,
  selectedId: string | null | undefined,
  language: TuiState['language']
): RuntimeChromeEntry[] {
  const t = (en: string) => tuiT(language, en);
  const entries: RuntimeChromeEntry[] = [];
  for (const project of Object.values(state.runtimes)) {
    if (project.phase === 'running') {
      if (project.active) entries.push({ prefix: `● ${t('Running')}`, reference: project.active.reference, tone: 'success' });
    } else if (project.phase === 'degraded') {
      entries.push({ prefix: `! ${t('Degraded')}`, reference: project.active?.reference ?? '', tone: 'warning' });
    } else if (project.phase === 'switching') {
      entries.push({ prefix: `● ${t('Switching to')}`, reference: project.pending ?? project.active?.reference ?? '', tone: 'accent' });
    } else if (project.phase === 'stopping') {
      entries.push({ prefix: `● ${t('Stopping')}`, reference: project.active?.reference ?? '', tone: 'accent' });
    } else if (project.phase === 'failed') {
      entries.push({ prefix: `✕ ${t('Failed')}`, reference: project.active?.reference ?? '', tone: 'danger' });
    }
  }
  if (entries.length === 0) {
    const workspace = state.workspaces.find((entry) => entry.id === selectedId);
    const project = runtimeForWorkspace(state, workspace);
    if (project && !project.configured) {
      entries.push(
        project.configError
          ? { prefix: `! ${t('Invalid runtime config')}`, reference: '', tone: 'danger' }
          : { prefix: `○ ${t('Not configured')}`, reference: '', tone: 'muted' }
      );
    } else if (project?.phase === 'stopped') {
      entries.push({ prefix: `○ ${t('Stopped')}`, reference: '', tone: 'muted' });
    }
  }
  const order: Record<RuntimeTone, number> = { success: 0, warning: 1, accent: 2, danger: 3, muted: 4 };
  return entries.sort((left, right) => order[left.tone] - order[right.tone]);
}

export function runtimeEffectiveParams(project: RuntimeProject, workspaceId: string | undefined): Record<string, string> {
  const values: Record<string, string> = {};
  for (const param of project.params) values[param.name] = param.default;
  const remembered = workspaceId ? project.workspaces[workspaceId] : undefined;
  if (remembered) {
    for (const param of project.params) {
      if (Object.prototype.hasOwnProperty.call(remembered, param.name)) values[param.name] = remembered[param.name];
    }
  }
  return values;
}

export function runtimeOverviewLine(project: RuntimeProject | undefined, language: TuiState['language']): string {
  if (!project || !project.configured) {
    if (project?.configError) {
      return tuiTr(language, '! Invalid runtime config · {error}', { error: project.configError });
    }
    return tuiT(language, '○ Not configured · add .grazing/runtime.toml');
  }
  const active = project.active?.reference ?? '-';
  const total = project.services.length;
  const healthy = project.services.filter((service) => service.healthy === true).length;
  const summary = total > 0 ? tuiTr(language, '{healthy}/{total} services healthy', { healthy, total }) : '';
  if (project.phase === 'running') {
    const base = tuiTr(language, '● Running {reference}', { reference: active });
    return summary ? `${base} · ${summary}` : base;
  }
  if (project.phase === 'degraded') {
    const base = tuiTr(language, '! Degraded {reference}', { reference: active });
    return summary ? `${base} · ${summary}` : base;
  }
  if (project.phase === 'switching') {
    return tuiTr(language, '● Switching to {reference}', { reference: project.pending ?? '-' });
  }
  if (project.phase === 'stopping') {
    return project.active
      ? tuiTr(language, '● Stopping {reference}', { reference: active })
      : `● ${tuiT(language, 'Stopping')}`;
  }
  if (project.phase === 'failed') {
    const error = project.lastError ?? tuiT(language, 'Failed');
    return project.active
      ? tuiTr(language, '✕ Failed {reference} · {error}', { reference: active, error })
      : tuiTr(language, '✕ Failed · {error}', { error });
  }
  if (project.phase === 'stopped') {
    return project.active ? tuiTr(language, '○ Stopped {reference}', { reference: active }) : tuiT(language, '○ Stopped');
  }
  return tuiT(language, '○ Not configured · add .grazing/runtime.toml');
}

function toastState(state: TuiState, text: string, kind: 'info' | 'success' | 'error'): TuiState {
  return { ...state, toast: { id: state.seq + 1, text, kind }, seq: state.seq + 1 };
}

function withRuntime(state: TuiState, source: string, update: (project: RuntimeProject) => RuntimeProject): TuiState {
  const project = state.runtimes[source];
  if (!project) return state;
  return { ...state, runtimes: { ...state.runtimes, [source]: update(project) } };
}

function appendLog(project: RuntimeProject, stream: string, text: string): RuntimeProject {
  const next = project.logs.length + 1;
  return { ...project, logs: [...project.logs, log(next, stream, text)].slice(-200) };
}

export function runtimeActionItems(state: TuiState, workspace: Workspace | undefined): { label: string; hint: string; command: DemoCommand }[] {
  const project = runtimeForWorkspace(state, workspace);
  if (!project) return [];
  const t = (en: string) => tuiT(state.language, en);
  const busy = project.phase === 'switching' || project.phase === 'stopping';
  const items: { label: string; hint: string; command: DemoCommand }[] = [];
  if (project.configured && !busy) {
    items.push({ label: t('Switch runtime here'), hint: 'R', command: { kind: 'runtimeRun' } });
    if (project.active) items.push({ label: t('Stop runtime'), hint: '', command: { kind: 'runtimeStop' } });
  }
  items.push({ label: t('Runtime status'), hint: 'v', command: { kind: 'runtimeLogs' } });
  return items;
}

export function applyRuntimeCommand(state: TuiState, command: DemoCommand): TuiState | null {
  if (command.kind !== 'runtimeRun' && command.kind !== 'runtimeStop' && command.kind !== 'runtimeLogs') return null;
  const workspace = state.workspaces.find((entry) => entry.id === state.selected);
  const project = runtimeForWorkspace(state, workspace);
  const t = (en: string) => tuiT(state.language, en);
  if (command.kind === 'runtimeLogs') {
    return { ...state, overlays: [...state.overlays, { kind: 'runtime' }] };
  }
  if (!workspace) return toastState(state, t('Select a workspace first'), 'error');
  if (!project) return toastState(state, t('○ Not configured · add .grazing/runtime.toml'), 'error');
  if (!project.configured) return toastState(state, t('No runtime configured · add .grazing/runtime.toml'), 'error');
  if (project.phase === 'switching' || project.phase === 'stopping') return toastState(state, t('Runtime is busy'), 'error');
  if (command.kind === 'runtimeStop') {
    if (!project.active) return toastState(state, t('Runtime is not running'), 'error');
    return {
      ...state,
      overlays: [
        ...state.overlays,
        {
          kind: 'confirm',
          confirm: {
            title: t('Stop runtime'),
            lines: [
              { text: project.active.reference, kind: 'text' },
              { text: t('Stops the local runtime services for this workspace'), kind: 'warning' }
            ],
            action: { kind: 'stopRuntime', workspaceId: project.active.workspaceId, reference: project.active.reference },
            danger: false,
            force: false,
            keep: false,
            forceBranch: false,
            toggles: false
          }
        }
      ]
    };
  }
  const values = runtimeEffectiveParams(project, workspace.id);
  if (project.params.length === 0) {
    return beginRuntimeSwitch(state, project.source, workspace.id, workspace.reference, values);
  }
  return {
    ...state,
    overlays: [
      ...state.overlays,
      {
        kind: 'runtimeParams',
        workspaceId: workspace.id,
        reference: workspace.reference,
        source: project.source,
        fields: project.params.map((param) => ({
          name: param.name,
          label: param.label || param.name,
          value: values[param.name] ?? ''
        })),
        selected: 0
      }
    ]
  };
}

export function beginRuntimeSwitch(
  state: TuiState,
  source: string,
  workspaceId: string,
  reference: string,
  params: Record<string, string>
): TuiState {
  const language = state.language;
  const next = withRuntime(state, source, (project) => {
    const cleared = { ...project, phase: 'switching' as const, pending: reference, pendingWorkspaceId: workspaceId, pendingParams: params, lastError: null, logs: [] };
    const started = appendLog(cleared, 'system', tuiTr(language, '▸ Switch to {reference}', { reference }));
    return appendLog(started, 'stdout', 'activating workspace');
  });
  return {
    ...toastState(next, tuiTr(language, 'Switching runtime to {reference}', { reference }), 'info'),
    overlays: []
  };
}

export function finishRuntime(state: TuiState, source: string): TuiState {
  const project = state.runtimes[source];
  if (!project) return state;
  const language = state.language;
  if (project.phase === 'switching') {
    const workspaceId = project.pendingWorkspaceId;
    const reference = project.pending ?? '-';
    const params = project.pendingParams ?? {};
    const next = withRuntime(state, source, (current) => {
      const updated: RuntimeProject = {
        ...current,
        phase: 'running',
        active: workspaceId ? { workspaceId, reference, params: { ...params } } : current.active,
        pending: null,
        pendingWorkspaceId: null,
        pendingParams: undefined,
        switchedAt: Date.now(),
        lastError: null,
        services: current.services.map((service) => ({ ...service, healthy: true, error: undefined })),
        verify: { ok: true },
        workspaces: workspaceId ? { ...current.workspaces, [workspaceId]: { ...params } } : current.workspaces
      };
      const health = appendLog(updated, 'system', tuiTr(language, '✓ health {healthy}/{total}', { healthy: current.services.length, total: current.services.length }));
      const verify = appendLog(health, 'system', tuiT(language, '✓ verify'));
      return appendLog(verify, 'system', tuiTr(language, '✓ Running {reference}', { reference }));
    });
    return toastState(next, tuiTr(language, 'Switched runtime to {reference}', { reference }), 'success');
  }
  if (project.phase === 'stopping') {
    const reference = project.active?.reference ?? '-';
    const next = withRuntime(state, source, (current) => {
      const stopped: RuntimeProject = {
        ...current,
        phase: 'stopped',
        active: null,
        pending: null,
        pendingWorkspaceId: null,
        pendingParams: undefined,
        services: current.services.map((service) => ({ ...service, healthy: null, error: undefined })),
        verify: null,
        lastError: null,
        switchedAt: null
      };
      return appendLog(stopped, 'system', tuiTr(language, '✓ Stopped {reference}', { reference }));
    });
    return toastState(next, tuiT(language, 'Runtime stopped'), 'success');
  }
  return state;
}

export function beginRuntimeStop(state: TuiState, workspaceId: string, reference: string): TuiState {
  const workspace = state.workspaces.find((entry) => entry.id === workspaceId) ?? state.workspaces.find((entry) => entry.reference === reference);
  const source = workspace ? workspace.source : Object.keys(state.runtimes).find((key) => state.runtimes[key].active?.workspaceId === workspaceId);
  if (!source) return state;
  const language = state.language;
  const next = withRuntime(state, source, (project) => appendLog({ ...project, phase: 'stopping', pending: null, lastError: null }, 'system', tuiTr(language, '▸ Stop {reference}', { reference })));
  return {
    ...toastState(next, tuiTr(language, 'Stopping runtime {reference}', { reference }), 'info'),
    overlays: []
  };
}

export function runtimeServiceLabel(service: RuntimeService, language: TuiState['language']): string {
  if (service.healthy === true) return tuiT(language, 'healthy');
  if (service.healthy === false) return service.error ?? tuiT(language, 'unhealthy');
  return tuiT(language, 'not checked');
}
