import { applyCommand, contextItems, paletteItems, visiblePalette } from './commands';
import { tuiT, tuiTr } from './copy';
import { cancelJobConfirm, removalBlockers } from './confirms';
import { agentTools } from './data';
import { removeProjectJob, removeWorkspaceJob, runJob, upgradeJob } from './jobs';
import { choosePicker, pickerBranches, reduceBuild } from './reduceBuild';
import { selectedWorkspace, startJob, toastState, topOverlay } from './state';
import { beginRuntimeStop, beginRuntimeSwitch } from './runtime';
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
    case 'openSettings':
      return { ...state, filterActive: false, overlays: [{ kind: 'settings', selected: 0 }] };
    case 'settingsToggle': {
      const next = state.language === 'English' ? '简体中文' : 'English';
      try {
        window.localStorage.setItem('grazing-tui-language', next);
      } catch {
        return { ...state, language: next };
      }
      return {
        ...state,
        language: next,
        toast: { id: state.seq + 1, text: tuiTr(next, 'Language · {language}', { language: next }), kind: 'success' },
        seq: state.seq + 1
      };
    }
    case 'fetchRemotes':
      return {
        ...state,
        refreshedAt: Date.now(),
        toast: { id: state.seq + 1, text: tuiT(state.language, 'Fetch remotes · status refreshed'), kind: 'success' },
        seq: state.seq + 1
      };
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
        toast: { id: state.seq + 1, text: tuiTr(state.language, 'Theme · {name}', { name: state.theme }), kind: 'success' },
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
      if (!workspace) return toastState(state, tuiT(state.language, 'Select a workspace first'), 'error');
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
        forceBranch: action.option === 'forceBranch' ? !confirm.forceBranch : confirm.forceBranch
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
      if (action.kind === 'removeProject') {
        if (!workspace) return toastState(state, tuiT(state.language, 'Workspace is missing'), 'error');
        const blockers = removalBlockers(workspace, action.project, confirm.force, confirm.keep, confirm.forceBranch, state.language);
        if (blockers.length > 0) return toastState(state, tuiTr(state.language, 'Blocked: {reason}', { reason: blockers[0] }), 'error');
        return startJob(
          { ...state, overlays: [] },
          removeProjectJob(workspace, action.project, confirm.force, confirm.keep, confirm.forceBranch)
        );
      }
      if (action.kind === 'removeWorkspace') {
        if (!workspace) return toastState(state, tuiT(state.language, 'Workspace is missing'), 'error');
        const blockers = removalBlockers(workspace, undefined, confirm.force, confirm.keep, confirm.forceBranch, state.language);
        if (blockers.length > 0) return toastState(state, tuiTr(state.language, 'Blocked: {reason}', { reason: blockers[0] }), 'error');
        return startJob(
          { ...state, overlays: [] },
          removeWorkspaceJob(workspace, confirm.force, confirm.keep, confirm.forceBranch)
        );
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
          toast: { id: state.seq + 1, text: tuiT(state.language, 'Job stopped'), kind: 'info' },
          seq: state.seq + 1
        };
      }
      if (action.kind === 'stopRuntime') {
        return beginRuntimeStop({ ...state, overlays: [] }, action.workspaceId, action.reference);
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
                ? { ...overlay, error: tuiT(state.language, 'Enter a command') }
                : overlay
            )
          };
        }
        const workspace = selectedWorkspace(state);
        if (!workspace) return toastState(state, tuiT(state.language, 'Select a workspace first'), 'error');
        if (state.job) return toastState(state, tuiT(state.language, 'A job is already running'), 'error');
        const history = [value, ...state.history.filter((item) => item !== value)].slice(0, 30);
        return startJob({ ...state, lastCommand: value, history, overlays: [] }, runJob(workspace, top.project, value));
      }
      if (top.kind === 'picker') return choosePicker(state);
      if (top.kind === 'runtimeParams') {
        const values = Object.fromEntries(top.fields.map((field) => [field.name, field.value]));
        return beginRuntimeSwitch(state, top.source, top.workspaceId, top.reference, values);
      }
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
        return updateAgents(state, (overlay) => ({ ...overlay, error: tool.reason ?? tuiT(state.language, 'Not available') }));
      }
      return updateAgents(state, (overlay) => ({ ...overlay, step: 'name', previewLoading: true, error: undefined }));
    }
    case 'agentPreview':
      if (!top || top.kind !== 'agents') return null;
      return updateAgents(state, (overlay) => ({ ...overlay, previewLoading: false }));
    case 'agentBack':
      if (!top || top.kind !== 'agents') return null;
      return updateAgents(state, (overlay) => ({ ...overlay, step: 'tools', previewLoading: false, error: undefined }));
    case 'agentValue':
      if (!top || top.kind !== 'agents') return null;
      return updateAgents(state, (overlay) => ({ ...overlay, value: action.value, error: undefined }));
    case 'agentSubmit': {
      if (!top || top.kind !== 'agents' || top.step !== 'name' || top.attaching) return null;
      const tool = top.tools[top.selected - 1];
      if (!tool) return null;
      const name = top.value.trim();
      if (!name) return updateAgents(state, (overlay) => ({ ...overlay, error: tuiT(state.language, 'Type a project name') }));
      return {
        ...state,
        overlays: state.overlays.slice(0, -1),
        toast: { id: state.seq + 1, text: tuiTr(state.language, '{label} · {name} · Attached', { label: tool.name, name }), kind: 'success' },
        seq: state.seq + 1
      };
    }
    case 'runtimeParamValue': {
      if (!top || top.kind !== 'runtimeParams') return null;
      return {
        ...state,
        overlays: state.overlays.map((overlay, index) =>
          index === state.overlays.length - 1 && overlay.kind === 'runtimeParams'
            ? {
                ...overlay,
                error: undefined,
                fields: overlay.fields.map((field, fieldIndex) =>
                  fieldIndex === action.index ? { ...field, value: action.value } : field
                )
              }
            : overlay
        )
      };
    }
    case 'runtimeParamSelect': {
      if (!top || top.kind !== 'runtimeParams') return null;
      const index = Math.min(Math.max(action.index, 0), Math.max(0, top.fields.length - 1));
      return {
        ...state,
        overlays: state.overlays.map((overlay, itemIndex) =>
          itemIndex === state.overlays.length - 1 && overlay.kind === 'runtimeParams' ? { ...overlay, selected: index } : overlay
        )
      };
    }
    case 'runtimeParamMove': {
      if (!top || top.kind !== 'runtimeParams' || top.fields.length === 0) return null;
      const selected = (top.selected + action.delta + top.fields.length) % top.fields.length;
      return {
        ...state,
        overlays: state.overlays.map((overlay, index) =>
          index === state.overlays.length - 1 && overlay.kind === 'runtimeParams' ? { ...overlay, selected } : overlay
        )
      };
    }
    case 'closeOverlay':
      return { ...state, overlays: state.overlays.slice(0, -1) };
    case 'openCancelJob':
      if (!state.job) return state;
      return {
        ...state,
        overlays: [...state.overlays, { kind: 'confirm', confirm: cancelJobConfirm(state.job.spec.title, state.language) }]
      };
    default:
      break;
  }
  return reduceBuild(state, action);
}
