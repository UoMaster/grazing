import fastDiff from 'fast-diff'

export interface WordRange {
  from: number
  to: number
}

export interface WordDiff {
  left: WordRange[]
  right: WordRange[]
}

const cache = new Map<string, WordDiff>()
const MAX_CACHE = 600
const MAX_TEXT_LENGTH = 6000

export function wordDiff(leftText: string, rightText: string): WordDiff {
  if (!leftText || !rightText || leftText === rightText) return { left: [], right: [] }
  if (leftText.length + rightText.length > MAX_TEXT_LENGTH) return { left: [], right: [] }
  const key = `${leftText.length}:${leftText}\u0000${rightText}`
  const cached = cache.get(key)
  if (cached) return cached
  const parts = fastDiff(leftText, rightText)
  if (parts.length > 800) return { left: [], right: [] }
  const left: WordRange[] = []
  const right: WordRange[] = []
  let leftCol = 0
  let rightCol = 0
  for (const [op, text] of parts) {
    const length = text.length
    if (op === 0) {
      leftCol += length
      rightCol += length
    } else if (op === -1) {
      if (length > 0) left.push({ from: leftCol, to: leftCol + length })
      leftCol += length
    } else {
      if (length > 0) right.push({ from: rightCol, to: rightCol + length })
      rightCol += length
    }
  }
  const result = { left, right }
  if (cache.size >= MAX_CACHE) {
    const oldest = cache.keys().next().value
    if (oldest !== undefined) cache.delete(oldest)
  }
  cache.set(key, result)
  return result
}

export function mergeRanges(ranges: { from: number; to: number }[]): { from: number; to: number }[] {
  if (ranges.length <= 1) return ranges
  const sorted = [...ranges].sort((a, b) => a.from - b.from)
  const merged: { from: number; to: number }[] = [{ ...sorted[0] }]
  for (let index = 1; index < sorted.length; index += 1) {
    const current = sorted[index]
    const last = merged[merged.length - 1]
    if (current.from <= last.to) last.to = Math.max(last.to, current.to)
    else merged.push({ ...current })
  }
  return merged
}
