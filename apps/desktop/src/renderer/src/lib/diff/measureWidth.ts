import type { ParsedPatch } from './types'

const FONT = '12px ui-monospace, "SF Mono", SFMono-Regular, Menlo, "PingFang SC", monospace'
const TOP_CANDIDATES = 24

function estimateWidth(text: string): number {
  let score = 0
  for (let index = 0; index < text.length; index += 1) {
    const code = text.charCodeAt(index)
    score += code === 9 ? 8 : code > 0x2e7f ? 1.7 : 1
  }
  return score
}

function insertCandidate(candidates: { text: string; score: number }[], text: string): void {
  if (text.length === 0) return
  const score = estimateWidth(text)
  if (candidates.length < TOP_CANDIDATES) {
    candidates.push({ text, score })
    if (candidates.length === TOP_CANDIDATES) candidates.sort((a, b) => a.score - b.score)
    return
  }
  if (score <= candidates[0].score) return
  candidates[0] = { text, score }
  candidates.sort((a, b) => a.score - b.score)
}

export function measureMaxDiffTextWidth(parsed: ParsedPatch): number {
  const candidates: { text: string; score: number }[] = []
  for (const row of parsed.rows) {
    if (row.type !== 'code') continue
    insertCandidate(candidates, row.left.text)
    insertCandidate(candidates, row.right.text)
  }
  if (candidates.length === 0) return 0
  const fallback = Math.ceil(Math.max(...candidates.map((candidate) => candidate.score)) * 7.25)
  if (typeof document === 'undefined') return fallback
  const context = document.createElement('canvas').getContext('2d')
  if (!context) return fallback
  context.font = FONT
  let max = 0
  for (const candidate of candidates) {
    const text = candidate.text.includes('\t') ? candidate.text.replace(/\t/g, '        ') : candidate.text
    const width = context.measureText(text).width
    if (width > max) max = width
  }
  return Math.ceil(max) + 2
}
