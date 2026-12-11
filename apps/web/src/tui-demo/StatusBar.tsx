import type { TuiState } from './types';

type Props = {
  state: TuiState;
};

function megabytes(value: number): string {
  return `${value.toFixed(1)} MB`;
}

function gigabytes(value: number): string {
  return `${value.toFixed(2)} GB`;
}

export function StatusBar({ state }: Props) {
  const projects = state.workspaces.reduce((sum, workspace) => sum + workspace.projects.length, 0);
  const memory = 42.8 + state.workspaces.length * 0.62 + (state.job ? 11.4 : 0);
  const disk = 2.84 + state.workspaces.length * 0.137 + projects * 0.029;
  const cpu = state.job ? 18.4 : 1.2;
  return (
    <div className="tui-status" aria-label="runtime status">
      <span className="tui-status-item">
        <b>mem</b> {megabytes(memory)} rss{state.job ? ' (2)' : ''}
      </span>
      <span className="tui-status-sep">·</span>
      <span className="tui-status-item">
        <b>disk</b> {gigabytes(disk)}
      </span>
      <span className="tui-status-sep">·</span>
      <span className={`tui-status-item tui-status-cpu ${cpu >= 40 ? 'is-warn' : 'is-ok'}`}>
        <b>cpu</b> {cpu.toFixed(1)}%
      </span>
      <span className="tui-status-sep">·</span>
      <span className="tui-status-item is-dim">
        {state.workspaces.length} ws · {projects} projects
      </span>
      <span className="tui-status-sep">·</span>
      <span className="tui-status-core">core online</span>
      <span className="tui-status-sys">sys 18.9 GB free</span>
    </div>
  );
}
