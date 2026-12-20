import type { LanguageId } from '../languages'
import { highlightSideLines } from './highlight'
import { parseUnifiedPatchDetailed } from './parsePatch'
import type { ParsedPatchResponse } from './types'

export function parseAndHighlight(patchText: string, language: LanguageId): ParsedPatchResponse {
  const start = performance.now()
  const core = parseUnifiedPatchDetailed(patchText)
  const parsedAt = performance.now()
  if (language !== 'plain' && core.sideLines.leftLines.length + core.sideLines.rightLines.length > 0) {
    const leftTokens = highlightSideLines(core.sideLines.leftLines, language)
    const rightTokens = highlightSideLines(core.sideLines.rightLines, language)
    core.parsed.rows.forEach((row, index) => {
      if (row.type !== 'code') return
      const sides = core.sideLines.rowSides[index]
      if (sides.left >= 0 && leftTokens) {
        const spans = leftTokens[sides.left]
        row.left.tokens = spans && spans.length > 0 ? spans : null
      }
      if (sides.right >= 0 && rightTokens) {
        const spans = rightTokens[sides.right]
        row.right.tokens = spans && spans.length > 0 ? spans : null
      }
    })
  }
  const end = performance.now()
  return { parsed: core.parsed, parseMs: Math.round((parsedAt - start) * 100) / 100, highlightMs: Math.round((end - parsedAt) * 100) / 100 }
}
