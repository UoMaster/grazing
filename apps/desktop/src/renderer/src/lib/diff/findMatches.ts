import type { ParsedPatch } from './types'

export interface FindMatch {
  rowIndex: number
  from: number
  to: number
  sides: ('left' | 'right')[]
}

export interface MatchRange {
  from: number
  to: number
}

export interface RowMatches {
  left: MatchRange[]
  right: MatchRange[]
  currentLeft: MatchRange | null
  currentRight: MatchRange | null
}

export function findMatches(parsed: ParsedPatch | undefined, query: string): FindMatch[] {
  if (!query || !parsed) return []
  const result: FindMatch[] = []
  const cap = 4000
  for (let rowIndex = 0; rowIndex < parsed.rows.length && result.length < cap; rowIndex += 1) {
    const row = parsed.rows[rowIndex]
    if (row.type !== 'code') continue
    const scan = (text: string, sides: ('left' | 'right')[]): void => {
      if (!text) return
      const haystack = text.toLowerCase()
      let position = haystack.indexOf(query)
      while (position >= 0 && result.length < cap) {
        result.push({ rowIndex, from: position, to: position + query.length, sides })
        position = haystack.indexOf(query, position + query.length)
      }
    }
    const isContext = row.left.kind === 'context' && row.right.kind === 'context'
    if (isContext) {
      scan(row.left.text, ['left', 'right'])
    } else {
      if (row.left.kind === 'del' || row.left.kind === 'context') scan(row.left.text, ['left'])
      if (row.right.kind === 'add' || row.right.kind === 'context') scan(row.right.text, ['right'])
    }
  }
  return result
}

export function buildMatchesMap(matches: FindMatch[], currentMatch: number): Map<number, RowMatches> {
  const map = new Map<number, RowMatches>()
  const ensure = (rowIndex: number): RowMatches => {
    let info = map.get(rowIndex)
    if (!info) {
      info = { left: [], right: [], currentLeft: null, currentRight: null }
      map.set(rowIndex, info)
    }
    return info
  }
  matches.forEach((match, index) => {
    const info = ensure(match.rowIndex)
    const range = { from: match.from, to: match.to }
    if (match.sides.includes('left')) {
      info.left.push(range)
      if (index === currentMatch) info.currentLeft = range
    }
    if (match.sides.includes('right')) {
      info.right.push(range)
      if (index === currentMatch) info.currentRight = range
    }
  })
  return map
}
