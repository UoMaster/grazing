import { memo, useMemo } from 'react'
import { MoreHorizontal } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import type { DiffRow, SideLine } from '../../lib/diff/types'
import { wordDiff } from '../../lib/diff/wordDiff'
import { HighlightedText } from '../HighlightedText'

export interface RowMatchInfo {
  left: { from: number; to: number }[]
  right: { from: number; to: number }[]
  currentLeft: { from: number; to: number } | null
  currentRight: { from: number; to: number } | null
}

export type DiffViewMode = 'split' | 'unified'

function sideClass(line: SideLine, side: 'left' | 'right'): string {
  if (line.kind === 'blank') return 'blank'
  if (line.kind === 'del') return 'del'
  if (line.kind === 'add') return 'add'
  return side === 'left' ? 'context' : 'context right-context'
}

function signFor(line: SideLine): string {
  if (line.kind === 'del') return '−'
  if (line.kind === 'add') return '+'
  return ''
}

export function DiffHunkRow({ row }: { row: Extract<DiffRow, { type: 'hunk' }> }): React.JSX.Element {
  const header = row.hunk.header
  return (
    <div className="hunk-row" role="gridcell" aria-colspan={2}>
      <span className="at">@@</span>
      <span>{header.startsWith('@@') ? header.slice(2) : header}</span>
    </div>
  )
}

export function DiffOmitRow({ row }: { row: Extract<DiffRow, { type: 'omit' }> }): React.JSX.Element {
  const { t } = useTranslation()
  const oldRange = row.oldRange.replace('-', '–')
  const newRange = row.newRange.replace('-', '–')
  return (
    <div
      className="collapse-row"
      role="gridcell"
      aria-colspan={2}
      title={t('diff.omitInfo')}
    >
      <span className="dots" aria-hidden="true"><MoreHorizontal size={12} /></span>
      <span>{t('diff.omitLines', { count: row.count })}</span>
      <span className="range" aria-hidden="true">
        {t('diff.omitRangeOld', { range: oldRange })} · {t('diff.omitRangeNew', { range: newRange })}
      </span>
    </div>
  )
}

function SplitSide({
  line,
  side,
  wrap,
  hiddenFromA11y,
  tokens,
  wordRanges,
  wordClass,
  matchRanges,
  currentMatch
}: {
  line: SideLine
  side: 'left' | 'right'
  wrap: boolean
  hiddenFromA11y: boolean
  tokens: SideLine['tokens']
  wordRanges: { from: number; to: number }[]
  wordClass?: 'w-add' | 'w-del'
  matchRanges: { from: number; to: number }[]
  currentMatch: { from: number; to: number } | null
}): React.JSX.Element {
  const blank = line.kind === 'blank'
  return (
    <div
      className={`side ${sideClass(line, side)}`}
      role={hiddenFromA11y ? undefined : 'gridcell'}
      aria-hidden={hiddenFromA11y ? true : undefined}
    >
      <span className="ln">{line.lineNo ?? ''}</span>
      <span className="sign" aria-hidden="true">{signFor(line)}</span>
      <span className={`code-text ${wrap ? 'wrap' : ''}`}>
        <span className="code-inner">
          {blank ? null : (
            <HighlightedText
              text={line.text}
              tokens={tokens}
              wordClass={wordClass}
              wordRanges={wordRanges}
              matches={matchRanges}
              currentMatch={currentMatch}
            />
          )}
        </span>
      </span>
    </div>
  )
}

export const DiffCodeRow = memo(function DiffCodeRow({
  row,
  viewMode,
  wrap,
  matchInfo,
  rowIndex
}: {
  row: Extract<DiffRow, { type: 'code' }>
  viewMode: DiffViewMode
  wrap: boolean
  matchInfo: RowMatchInfo | undefined
  rowIndex: number
}): React.JSX.Element {
  const bothPresent = row.left.kind !== 'blank' && row.right.kind !== 'blank'
  const words = useMemo(() => {
    if (!row.changed || !bothPresent) return { left: [], right: [] }
    return wordDiff(row.left.text, row.right.text)
  }, [row.changed, bothPresent, row.left.text, row.right.text])

  if (viewMode === 'split') {
    return (
      <div className={`code-row ${wrap ? 'wrap' : ''}`} role="row" aria-rowindex={rowIndex}>
        <SplitSide
          line={row.left}
          side="left"
          wrap={wrap}
          hiddenFromA11y={false}
          tokens={row.left.tokens}
          wordRanges={row.changed ? words.left : []}
          wordClass="w-del"
          matchRanges={matchInfo?.left ?? []}
          currentMatch={matchInfo?.currentLeft ?? null}
        />
        <SplitSide
          line={row.right}
          side="right"
          wrap={wrap}
          hiddenFromA11y={row.left.kind === 'context' && row.right.kind === 'context'}
          tokens={row.right.tokens}
          wordRanges={row.changed ? words.right : []}
          wordClass="w-add"
          matchRanges={matchInfo?.right ?? []}
          currentMatch={matchInfo?.currentRight ?? null}
        />
      </div>
    )
  }

  const unifiedLines: Array<{ line: SideLine; side: 'left' | 'right'; kind: 'context' | 'del' | 'add'; tokens: SideLine['tokens'] }> = []
  if (!row.changed) {
    unifiedLines.push({ line: row.left, side: 'left', kind: 'context', tokens: row.left.tokens })
  } else {
    if (row.left.kind === 'del') unifiedLines.push({ line: row.left, side: 'left', kind: 'del', tokens: row.left.tokens })
    if (row.right.kind === 'add') unifiedLines.push({ line: row.right, side: 'right', kind: 'add', tokens: row.right.tokens })
    if (unifiedLines.length === 0 && row.left.kind !== 'blank') {
      unifiedLines.push({ line: row.left, side: 'left', kind: 'context', tokens: row.left.tokens })
    }
  }
  return (
    <div className="code-row unified" role="row" aria-rowindex={rowIndex}>
      <div className="unified-cell" role="gridcell" aria-colspan={2}>
        {unifiedLines.map((entry, index) => {
          const isDel = entry.kind === 'del'
          const isAdd = entry.kind === 'add'
          const side = isDel ? 'del' : isAdd ? 'add' : 'context'
          const oldNo = entry.kind === 'context' ? row.left.lineNo : isDel ? entry.line.lineNo : null
          const newNo = entry.kind === 'context' ? row.right.lineNo : isAdd ? entry.line.lineNo : null
          const rangesLeft = (matchInfo?.left ?? []).filter(() => isDel || entry.kind === 'context')
          const rangesRight = (matchInfo?.right ?? []).filter(() => isAdd || entry.kind === 'context')
          const matchRanges = isAdd ? rangesRight : rangesLeft
          const current = isAdd ? matchInfo?.currentRight : matchInfo?.currentLeft
          return (
            <div key={index} className={`unified-row side ${side}`}>
              <span className="ln old-ln">{oldNo ?? ''}</span>
              <span className="ln new-ln">{newNo ?? ''}</span>
              <span className="sign">{signFor(entry.line)}</span>
              <span className={`code-text ${wrap ? 'wrap' : ''}`}>
                <span className="code-inner">
                  <HighlightedText
                    text={entry.line.text}
                    tokens={entry.tokens}
                    wordClass={isDel ? 'w-del' : isAdd ? 'w-add' : undefined}
                    wordRanges={isDel ? words.left : isAdd ? words.right : []}
                    matches={matchRanges}
                    currentMatch={current}
                  />
                </span>
              </span>
            </div>
          )
        })}
      </div>
    </div>
  )
})
