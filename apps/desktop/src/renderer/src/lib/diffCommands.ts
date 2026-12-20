export const diffCommandEvent = 'grazing:diff-command'

export type DiffCommandDetail =
  | { type: 'prev-hunk' }
  | { type: 'next-hunk' }
  | { type: 'goto-hunk'; index: number }
  | { type: 'toggle-wrap' }
  | { type: 'toggle-view' }
  | { type: 'open-find' }
  | { type: 'copy-path' }
  | { type: 'copy-patch' }
  | { type: 'open-text' }

export function dispatchDiffCommand(detail: DiffCommandDetail): void {
  window.dispatchEvent(new CustomEvent<DiffCommandDetail>(diffCommandEvent, { detail }))
}
