import type { ParsedPatch } from './types'

export function applyHighlightTokens(target: ParsedPatch, source: ParsedPatch): void {
  const count = Math.min(target.rows.length, source.rows.length)
  for (let index = 0; index < count; index += 1) {
    const sourceRow = source.rows[index]
    const targetRow = target.rows[index]
    if (sourceRow.type !== 'code' || !targetRow || targetRow.type !== 'code') continue
    target.rows[index] = {
      ...targetRow,
      left: { ...targetRow.left, tokens: sourceRow.left.tokens },
      right: { ...targetRow.right, tokens: sourceRow.right.tokens }
    }
  }
}
