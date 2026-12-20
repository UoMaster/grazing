import { forwardRef, useCallback, useEffect, useImperativeHandle, useMemo, useRef } from 'react'
import { useVirtualizer } from '@tanstack/react-virtual'
import { useTranslation } from 'react-i18next'
import type { DiffRow, ParsedPatch } from '../../lib/diff/types'
import { rowHeight } from '../../lib/diff/types'
import { DiffCodeRow, DiffHunkRow, DiffOmitRow, type DiffViewMode, type RowMatchInfo } from './DiffCodeRow'

export interface DiffVirtualHandle {
  scrollToRow: (index: number, align?: 'start' | 'center' | 'auto') => void
  scrollToHunk: (hunkIndex: number) => void
  scrollToTop: () => void
  focus: () => void
  getScrollElement: () => HTMLDivElement | null
}

interface DiffVirtualProps {
  parsed: ParsedPatch
  viewMode: DiffViewMode
  wrap: boolean
  matchesMap: Map<number, RowMatchInfo>
  onActiveHunk: (hunkIndex: number) => void
  resetKey: string
}

export function rowVisualHeight(row: DiffRow, viewMode: DiffViewMode): number {
  if (row.type === 'hunk') return rowHeight(row)
  if (row.type === 'omit') return rowHeight(row)
  if (viewMode === 'unified') {
    if (!row.changed) return 22
    const lines = (row.left.kind !== 'blank' ? 1 : 0) + (row.right.kind !== 'blank' ? 1 : 0)
    return Math.max(1, lines) * 22
  }
  return 22
}

function hunkIndexMap(rows: DiffRow[]): number[] {
  const map: number[] = []
  let current = 0
  for (const row of rows) {
    if (row.type === 'hunk') current = row.hunkIndex
    map.push(current)
  }
  return map
}

export const DiffVirtual = forwardRef<DiffVirtualHandle, DiffVirtualProps>(function DiffVirtual(props, ref) {
  const { parsed, viewMode, wrap, matchesMap, onActiveHunk, resetKey } = props
  const { t } = useTranslation()
  const scrollRef = useRef<HTMLDivElement>(null)
  const hunkOfRow = useMemo(() => hunkIndexMap(parsed.rows), [parsed.rows])
  const rafRef = useRef<number | null>(null)
  const activeRef = useRef(0)
  const suppressReportUntilRef = useRef(0)

  const virtualizer = useVirtualizer({
    count: parsed.rows.length,
    getScrollElement: () => scrollRef.current,
    estimateSize: (index) => rowVisualHeight(parsed.rows[index], viewMode),
    overscan: 12,
    ...(wrap ? { measureElement: (element: Element) => element.getBoundingClientRect().height } : {})
  })

  const reportActive = useCallback(() => {
    const element = scrollRef.current
    if (!element) return
    const items = virtualizer.getVirtualItems()
    if (items.length === 0) return
    const threshold = element.scrollTop + 14
    let found = items[0].index
    for (const item of items) {
      if (item.start + item.size > threshold) {
        found = item.index
        break
      }
    }
    const hunk = hunkOfRow[found] ?? 0
    if (hunk !== activeRef.current) {
      activeRef.current = hunk
      onActiveHunk(hunk)
    }
  }, [hunkOfRow, onActiveHunk, virtualizer])

  const onScroll = useCallback(() => {
    if (rafRef.current !== null) return
    rafRef.current = window.requestAnimationFrame(() => {
      rafRef.current = null
      if (performance.now() < suppressReportUntilRef.current) return
      reportActive()
    })
  }, [reportActive])

  useEffect(() => {
    const element = scrollRef.current
    if (element) element.scrollTop = 0
    virtualizer.scrollToOffset(0)
    activeRef.current = 0
    onActiveHunk(0)
    virtualizer.measure()
  }, [resetKey, wrap, viewMode])

  useEffect(() => {
    return () => {
      if (rafRef.current !== null) window.cancelAnimationFrame(rafRef.current)
    }
  }, [])

  useImperativeHandle(
    ref,
    () => ({
      scrollToRow: (index, align = 'center') => {
        if (index < 0 || index >= parsed.rows.length) return
        virtualizer.scrollToIndex(index, { align })
      },
      scrollToHunk: (hunkIndex) => {
        const rowIndex = parsed.hunkRows[hunkIndex]
        if (rowIndex === undefined) return
        suppressReportUntilRef.current = performance.now() + 160
        virtualizer.scrollToIndex(rowIndex, { align: 'start' })
        activeRef.current = hunkIndex
        onActiveHunk(hunkIndex)
      },
      scrollToTop: () => {
        const element = scrollRef.current
        if (element) element.scrollTop = 0
        virtualizer.scrollToOffset(0)
      },
      focus: () => scrollRef.current?.focus({ preventScroll: true }),
      getScrollElement: () => scrollRef.current
    }),
    [onActiveHunk, parsed.hunkRows, parsed.rows.length, virtualizer]
  )

  const virtualItems = virtualizer.getVirtualItems()
  const canvasWidth = wrap
    ? undefined
    : viewMode === 'split'
      ? `${Math.round(parsed.maxLineLength * 14.5 + 160)}px`
      : `${Math.round(parsed.maxLineLength * 7.25 + 124)}px`
  const regionLabel = viewMode === 'split' ? t('diff.codeRegionLabel') : t('diff.codeRegionUnifiedLabel')

  return (
    <div
      ref={scrollRef}
      className="diff-scroll"
      tabIndex={0}
      role="region"
      aria-label={regionLabel}
      onScroll={onScroll}
    >
      <div
        className="diff-canvas"
        role="grid"
        aria-label={regionLabel}
        aria-rowcount={parsed.rows.length}
        aria-colcount={viewMode === 'split' ? 2 : 1}
        style={{ height: virtualizer.getTotalSize(), minWidth: '100%', width: wrap ? '100%' : canvasWidth }}
      >
        {virtualItems.map((item) => {
          const row = parsed.rows[item.index]
          const style: React.CSSProperties = {
            transform: `translateY(${item.start}px)`,
            ...(wrap ? {} : { height: item.size })
          }
          if (row.type === 'hunk') {
            return (
              <div
                key={item.key}
                data-index={item.index}
                className="diff-vrow vrow-hunk"
                role="presentation"
                style={style}
              >
                <div role="row" aria-rowindex={item.index + 1}>
                  <DiffHunkRow row={row} />
                </div>
              </div>
            )
          }
          if (row.type === 'omit') {
            return (
              <div
                key={item.key}
                data-index={item.index}
                className="diff-vrow vrow-omit"
                role="presentation"
                style={style}
              >
                <div role="row" aria-rowindex={item.index + 1}>
                  <DiffOmitRow row={row} />
                </div>
              </div>
            )
          }
          return (
            <div
              key={item.key}
              data-index={item.index}
              ref={wrap ? virtualizer.measureElement : undefined}
              className={`diff-vrow vrow-code ${wrap ? 'wrap' : ''}`}
              role="presentation"
              style={style}
            >
              <DiffCodeRow row={row} viewMode={viewMode} wrap={wrap} matchInfo={matchesMap.get(item.index)} rowIndex={item.index + 1} />
            </div>
          )
        })}
      </div>
    </div>
  )
})
