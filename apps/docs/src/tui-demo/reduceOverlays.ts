import { applyCommand, contextItems, paletteItems, visiblePalette } from './commands';
import { cancelJobConfirm } from './confirms';
import { agentTools } from './data';
import { landJob, removeProjectJob, removeWorkspaceJob, runJob, shipJob, syncJob, upgradeJob } from './jobs';
import { choosePicker, pickerBranches, reduceBuild } from './reduceBuild';
import { selectedWorkspace, startJob, toastState, topOverlay } from './state';
import { TUI_THEMES, themeAt, themeIndex } from './themes';
import type { Action, DemoCommand, Overlay, TuiState } from './types';

function updateAgents(
  state: TuiState,
  update: (overlay: Extract<Overlay, { kind: 'agents' }>) => Extract<Overlay, { kind: 'agents' }>
): TuiState {
  return {
    ...state,
    overlays: state.overlays.map((overlay, index) =>
      index === state.overlays.length - 1 && overlay.kind === 'agents' ? update(overlay) : overlay
    )
  };
}

function runCommand(state: TuiState, command: DemoCommand): TuiState {
  return applyCommand({ ...state, overlays: [], filterActive: false }, command);
}

export function reduceOverlay(state: TuiState, action: Action): TuiState | null {
  const top = topOverlay(state);
  switch (action.type) {
    case 'openTheme':
      return {
        ...state,
        filterActive: false,
        overlays: [{ kind: 'theme', selected: themeIndex(state.theme), original: state.theme }]
      };
    case 'themeMove':
    case 'themeSelect': {
      if (!top || top.kind !== 'theme') return null;
      const index =
        action.type === 'themeMove'
          ? Math.min(Math.max(top.selected + action.delta, 0), TUI_THEMES.length - 1)
          : Math.min(Math.max(action.index, 0), TUI_THEMES.length - 1);
      const theme = themeAt(index);
      return {
        ...state,
        theme,
        overlays: state.overlays.map((overlay, itemIndex) =>
          itemIndex === state.overlays.length - 1 && overlay.kind === 'theme'
            ? { ...overlay, selected: index, error: undefined }
            : overlay
        )
      };
    }
    case 'themeApply': {
      if (!top || top.kind !== 'theme') return null;
      return {
        ...state,
        overlays: state.overlays.slice(0, -1),
        toast: { id: state.seq + 1, text: `theme · ${state.theme}`, kind: 'success' },
        seq: state.seq + 1
      };
    }
    case 'themeCancel': {
      if (!top || top.kind !== 'theme') return null;
      return {
        ...state,
        theme: top.original,
        overlays: state.overlays.slice(0, -1)
      };
    }
    case 'openPalette':
      return { ...state, filterActive: false, overlays: [{ kind: 'palette', value: '', selected: 0 }] };
    case 'paletteValue': {
      if (!top || top.kind !== 'palette') return null;
      return {
        ...state,
        overlays: state.overlays.map((overlay, index) =>
          index === state.overlays.length - 1 && overlay.kind === 'palette'
            ? { ...overlay, value: action.value, selected: 0 }
            : overlay
        )
      };
    }
    case 'paletteMove': {
      if (!top || top.kind !== 'palette') return null;
      const visible = visiblePalette(state, paletteItems(state));
      if (visible.length === 0) return null;
      const selected = Math.min(Math.max(top.selected + action.delta, 0), visible.length - 1);
      return {
        ...state,
        overlays: state.overlays.map((overlay, index) =>
          index === state.overlays.length - 1 && overlay.kind === 'palette' ? { ...overlay, selected } : overlay
        )
      };
    }
    case 'paletteRun': {
      if (!top || top.kind !== 'palette') return null;
      const items = paletteItems(state);
      const visible = visiblePalette(state, items);
      const item = items[visible[top.selected] ?? visible[0] ?? -1];
      return item ? runCommand(state, item.command) : state;
    }
    case 'openContext': {
      const workspace = selectedWorkspace(state);
      if (!workspace) return toastState(state, 'select a workspace first', 'error');
      const project = action.project ?? (state.focus === 'main' ? state.project ?? undefined : undefined);
      const menu = contextItems(state, project);
      if (menu.items.length === 0) return state;
      return {
        ...state,
        filterActive: false,
        overlays: [
          ...state.overlays,
          { kind: 'context', title: menu.title, items: menu.items, selected: 0, x: action.x, y: action.y }
        ]
      };
    }
    case 'contextMove': {
      if (!top || top.kind !== 'context') return null;
      const selected = Math.min(Math.max(top.selected + action.delta, 0), top.items.length - 1);
      return {
        ...state,
        overlays: state.overlays.map((overlay, index) =>
          index === state.overlays.length - 1 && overlay.kind === 'context' ? { ...overlay, selected } : overlay
        )
      };
    }
    case 'contextRun': {
      if (!top || top.kind !== 'context') return null;
      const item = top.items[top.selected];
      return item ? runCommand(state, item.command) : state;
    }
    case 'confirmToggle': {
      if (!top || top.kind !== 'confirm') return null;
      const confirm = top.confirm;
      const flags = {
        force: action.option === 'force' ? !confirm.force : confirm.force,
        keep: action.option === 'keep' ? !confirm.keep : confirm.keep,
        autostash: action.option === 'autostash' ? !confirm.autostash : confirm.autostash
      };
      return {
        ...state,
        overlays: state.overlays.map((overlay, index) =>
          index === state.overlays.length - 1 && overlay.kind === 'confirm'
            ? { ...overlay, confirm: { ...overlay.confirm, ...flags } }
            : overlay
        )
      };
    }
    case 'confirmRun': {
      if (!top || top.kind !== 'confirm') return null;
      const confirm = top.confirm;
      const action = confirm.action;
      const workspace =
        action.kind === 'cancelJob' || action.kind === 'quit' || action.kind === 'upgrade'
          ? undefined
          : state.workspaces.find((entry) => entry.id === action.workspaceId);
      if (action.kind === 'sync') {
        if (!workspace) return toastState(state, 'workspace is missing', 'error');
        const scoped = action.project ? workspace.projects.filter((item) => item.name === action.project) : workspace.projects;
        if (!confirm.autostash && scoped.some((project) => project.dirty > 0)) {
          return toastState(state, 'dirty projects block sync · press a to autostash', 'error');
        }
        return startJob({ ...state, overlays: [] }, syncJob(workspace, action.project, confirm.autostash));
      }
      if (action.kind === 'removeProject') {
        if (!workspace) return toastState(state, 'workspace is missing', 'error');
        const item = workspace.projects.find((project) => project.name === action.project);
        if (!confirm.force && item && item.dirty > 0) {
          return toastState(state, 'dirty worktree blocks removal · press f to force', 'error');
        }
        return startJob(
          { ...state, overlays: [] },
          removeProjectJob(workspace, action.project, confirm.force, confirm.keep)
        );
      }
      if (action.kind === 'removeWorkspace') {
        if (!workspace) return toastState(state, 'workspace is missing', 'error');
        if (!confirm.force && workspace.projects.some((project) => project.dirty > 0)) {
          return toastState(state, 'dirty worktrees block removal · press f to force', 'error');
        }
        return startJob({ ...state, overlays: [] }, removeWorkspaceJob(workspace, confirm.force, confirm.keep));
      }
      if (action.kind === 'syncAbort') {
        if (!workspace) return toastState(state, 'workspace is missing', 'error');
        return {
          ...state,
          overlays: [],
          view: 'activity',
          focus: 'main',
          workspaces: state.workspaces.map((entry) =>
            entry.id === workspace.id
              ? {
                  ...entry,
                  projects: entry.projects.map((project) =>
                    project.conflicts > 0
                      ? { ...project, conflicts: 0, behind: 0, dirty: Math.max(0, project.dirty - project.conflicts) }
                      : project
                  )
                }
              : entry
          ),
          lines: [
            ...state.lines,
            { text: '$ grazing sync --abort', kind: 'command' },
            { text: '✓ paused rebases discarded · worktrees restored', kind: 'success' }
          ],
          toast: { id: state.seq + 1, text: 'sync aborted · worktrees restored', kind: 'info' },
          seq: state.seq + 1
        };
      }
      if (action.kind === 'land') {
        if (!workspace) return toastState(state, 'workspace is missing', 'error');
        return startJob({ ...state, overlays: [] }, landJob(workspace));
      }
      if (action.kind === 'upgrade') {
        return startJob({ ...state, overlays: [] }, upgradeJob(state.update.current, action.version));
      }
      if (action.kind === 'cancelJob') {
        if (!state.job) return { ...state, overlays: [] };
        return {
          ...state,
          overlays: [],
          job: null,
          lines: [...state.lines, { text: '· job stopped by user', kind: 'dim' }],
          toast: { id: state.seq + 1, text: 'job stopped', kind: 'info' },
          seq: state.seq + 1
        };
      }
      return { ...state, overlays: [], ended: true, job: null };
    }
    case 'modalValue': {
      if (!top) return null;
      if (top.kind === 'input') {
        return {
          ...state,
          overlays: state.overlays.map((overlay, index) =>
            index === state.overlays.length - 1 && overlay.kind === 'input'
              ? { ...overlay, value: action.value, error: undefined }
              : overlay
          )
        };
      }
      if (top.kind === 'picker') {
        return {
          ...state,
          overlays: state.overlays.map((overlay, index) =>
            index === state.overlays.length - 1 && overlay.kind === 'picker'
              ? { ...overlay, value: action.value, selected: 0 }
              : overlay
          )
        };
      }
      return null;
    }
    case 'modalMove': {
      if (!top || top.kind !== 'picker') return null;
      const branches = pickerBranches(top.project, top.value);
      if (branches.length === 0) return null;
      const selected = Math.min(Math.max(top.selected + action.delta, 0), branches.length - 1);
      return {
        ...state,
        overlays: state.overlays.map((overlay, index) =>
          index === state.overlays.length - 1 && overlay.kind === 'picker' ? { ...overlay, selected } : overlay
        )
      };
    }
    case 'modalSubmit': {
      if (!top) return null;
      if (top.kind === 'input') {
        const value = top.value.trim();
        if (!value) {
          return {
            ...state,
            overlays: state.overlays.map((overlay, index) =>
              index === state.overlays.length - 1 && overlay.kind === 'input'
                ? {
                    ...overlay,
                    error: overlay.purpose === 'ship' ? 'commit message cannot be empty' : 'command cannot be empty'
                  }
                : overlay
            )
          };
        }
        const workspace = selectedWorkspace(state);
        if (!workspace) return toastState(state, 'select a workspace first', 'error');
        if (state.job) return toastState(state, 'a job is already running', 'error');
        if (top.purpose === 'ship') {
          return startJob({ ...state, overlays: [] }, shipJob(workspace, value));
        }
        const history = [value, ...state.history.filter((item) => item !== value)].slice(0, 30);
        return startJob({ ...state, lastCommand: value, history, overlays: [] }, runJob(workspace, top.project, value));
      }
      if (top.kind === 'picker') return choosePicker(state);
      if (top.kind === 'palette') {
        const items = paletteItems(state);
        const visible = visiblePalette(state, items);
        const item = items[visible[top.selected] ?? visible[0] ?? -1];
        return item ? runCommand(state, item.command) : state;
      }
      return null;
    }
    case 'history': {
      if (!top || top.kind !== 'input') return null;
      if (top.purpose === 'ship') return state;
      if (state.history.length === 0) return state;
      const index = state.history.indexOf(top.value);
      let next: string;
      if (index < 0) next = action.delta < 0 ? state.history[0] : '';
      else {
        const target = index + action.delta;
        next = target < 0 ? state.history[0] : target >= state.history.length ? '' : state.history[target];
      }
      return {
        ...state,
        overlays: state.overlays.map((overlay, itemIndex) =>
          itemIndex === state.overlays.length - 1 && overlay.kind === 'input'
            ? { ...overlay, value: next, error: undefined }
            : overlay
        )
      };
    }
    case 'agentTools': {
      if (!top || top.kind !== 'agents') return null;
      return updateAgents(state, (overlay) => ({ ...overlay, loading: false, tools: agentTools() }));
    }
    case 'agentMove': {
      if (!top || top.kind !== 'agents' || top.step !== 'tools') return null;
      const rows = top.tools.length + 1;
      const selected = Math.min(Math.max(top.selected + action.delta, 0), rows - 1);
      return updateAgents(state, (overlay) => ({ ...overlay, selected }));
    }
    case 'agentChoose': {
      if (!top || top.kind !== 'agents' || top.step !== 'tools') return null;
      if (top.selected === 0) return { ...state, overlays: state.overlays.slice(0, -1) };
      const tool = top.tools[top.selected - 1];
      if (!tool) return null;
      if (!tool.available) {
        return updateAgents(state, (overlay) => ({ ...overlay, error: tool.reason ?? 'not available' }));
      }
      return updateAgents(state, (overlay) => ({ ...overlay, step: 'name', error: undefined }));
    }
    case 'agentBack':
      if (!top || top.kind !== 'agents') return null;
      return updateAgents(state, (overlay) => ({ ...overlay, step: 'tools', error: undefined }));
    case 'agentValue':
      if (!top || top.kind !== 'agents') return null;
      return updateAgents(state, (overlay) => ({ ...overlay, value: action.value, error: undefined }));
    case 'agentSubmit': {
      if (!top || top.kind !== 'agents' || top.step !== 'name' || top.attaching) return null;
      const tool = top.tools[top.selected - 1];
      if (!tool) return null;
      const name = top.value.trim();
      if (!name) return updateAgents(state, (overlay) => ({ ...overlay, error: 'type a project name' }));
      return {
        ...state,
        overlays: state.overlays.slice(0, -1),
        toast: { id: state.seq + 1, text: `${tool.name} · ${name} · switched to it`, kind: 'success' },
        seq: state.seq + 1
      };
    }
    case 'closeOverlay':
      return { ...state, overlays: state.overlays.slice(0, -1) };
    case 'openCancelJob':
      if (!state.job) return state;
      return {
        ...state,
        overlays: [...state.overlays, { kind: 'confirm', confirm: cancelJobConfirm(state.job.spec.title) }]
      };
    default:
      break;
  }
  return reduceBuild(state, action);
}
