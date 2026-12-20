import type { TokenSpan } from '../lib/diff/types'

interface Range {
  from: number
  to: number
}

export function HighlightedText({
  text,
  tokens,
  wordClass,
  wordRanges,
  matches,
  currentMatch
}: {
  text: string
  tokens?: TokenSpan[] | null
  wordClass?: 'w-add' | 'w-del'
  wordRanges?: Range[]
  matches?: Range[]
  currentMatch?: Range | null
}): React.JSX.Element {
  const tokenList = tokens && tokens.length > 0 ? tokens : null
  const wordList = wordRanges && wordRanges.length > 0 ? wordRanges : null
  const matchList = matches && matches.length > 0 ? matches : null
  if (!tokenList && !wordList && !matchList) return <>{text.length > 0 ? text : '\u200b'}</>
  const boundaries = new Set<number>([0, text.length])
  const add = (spans: { from: number; to: number }[] | null): void => {
    if (!spans) return
    for (const span of spans) {
      if (span.from > 0 && span.from < text.length) boundaries.add(span.from)
      if (span.to > 0 && span.to < text.length) boundaries.add(span.to)
    }
  }
  add(tokenList)
  add(wordList)
  add(matchList)
  if (currentMatch) add([currentMatch])
  const points = [...boundaries].sort((a, b) => a - b)
  const nodes: React.ReactNode[] = []
  for (let index = 0; index < points.length - 1; index += 1) {
    const from = points[index]
    const to = points[index + 1]
    if (to <= from) continue
    const classes: string[] = []
    if (tokenList) {
      const token = tokenList.find((span) => span.from <= from && span.to >= to)
      if (token) classes.push(token.cls)
    }
    if (wordClass && wordList) {
      if (wordList.some((span) => span.from <= from && span.to >= to)) classes.push(wordClass)
    }
    if (matchList && matchList.some((span) => span.from <= from && span.to >= to)) classes.push('f-match')
    if (currentMatch && currentMatch.from <= from && currentMatch.to >= to) classes.push('current')
    const piece = text.slice(from, to)
    if (classes.length === 0) nodes.push(piece)
    else
      nodes.push(
        <span key={`${from}-${to}`} className={classes.join(' ')}>
          {piece}
        </span>
      )
  }
  return <>{nodes}</>
}
