import { diffArrays } from 'diff'
import type { DiffRow, HunkInfo, ParsedPatch, SideLine } from './types'
import { emptySide } from './types'

interface RawHunk {
  info: HunkInfo
  body: string[]
}

interface NumberedLine {
  lineNo: number
  text: string
}

interface CoreResult {
  parsed: ParsedPatch
  sideLines: { leftLines: string[]; rightLines: string[]; rowSides: { left: number; right: number }[] }
}

const HUNK_RE = /^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@(.*)$/
const INDEX_RE = /^index ([0-9a-fA-F]+)\.\.([0-9a-fA-F]+)(?:\s|$)/

function parseHeader(line: string): { info: HunkInfo } | null {
  const match = HUNK_RE.exec(line)
  if (!match) return null
  const oldStart = Number(match[1])
  const oldLines = match[2] === undefined ? 1 : Number(match[2])
  const newStart = Number(match[3])
  const newLines = match[4] === undefined ? 1 : Number(match[4])
  const section = (match[5] ?? '').trim()
  return {
    info: {
      header: line,
      section,
      oldStart,
      oldLines,
      newStart,
      newLines
    }
  }
}

function normalizePath(raw: string): string {
  const trimmed = raw.trim().split('\t')[0]
  if (trimmed === '/dev/null') return '/dev/null'
  return trimmed.replace(/^[ab]\//, '')
}

function extractBlob(hash: string): string | null {
  if (/^0+$/.test(hash)) return null
  return hash.slice(0, 10)
}

function readRawHunks(lines: string[]): {
  hunks: RawHunk[]
  oldBlob: string | null
  newBlob: string | null
  oldPath: string | null
  newPath: string | null
  isNewFile: boolean
  isDeletedFile: boolean
} {
  const hunks: RawHunk[] = []
  let current: RawHunk | null = null
  let oldBlob: string | null = null
  let newBlob: string | null = null
  let oldPath: string | null = null
  let newPath: string | null = null
  let isNewFile = false
  let isDeletedFile = false
  let seenHunk = false
  for (const rawLine of lines) {
    const line = rawLine.endsWith('\r') ? rawLine.slice(0, -1) : rawLine
    if (!seenHunk) {
      const indexMatch = INDEX_RE.exec(line)
      if (indexMatch) {
        oldBlob = extractBlob(indexMatch[1])
        newBlob = extractBlob(indexMatch[2])
        continue
      }
      if (line.startsWith('new file mode')) {
        isNewFile = true
        continue
      }
      if (line.startsWith('deleted file mode')) {
        isDeletedFile = true
        continue
      }
      if (line.startsWith('--- ')) {
        oldPath = normalizePath(line.slice(4))
        if (oldPath === '/dev/null') isNewFile = true
        continue
      }
      if (line.startsWith('+++ ')) {
        newPath = normalizePath(line.slice(4))
        if (newPath === '/dev/null') isDeletedFile = true
        continue
      }
      if (line.startsWith('@@')) {
        const parsed = parseHeader(line)
        if (parsed) {
          current = { info: parsed.info, body: [] }
          hunks.push(current)
          seenHunk = true
        }
      }
      continue
    }
    if (line.startsWith('diff --git ')) {
      current = null
      break
    }
    if (line.startsWith('@@')) {
      const parsed = parseHeader(line)
      if (parsed) {
        current = { info: parsed.info, body: [] }
        hunks.push(current)
      }
      continue
    }
    if (current) current.body.push(line)
  }
  return { hunks, oldBlob, newBlob, oldPath, newPath, isNewFile, isDeletedFile }
}

function pairChangeBlock(
  pendingDel: NumberedLine[],
  pendingAdd: NumberedLine[],
  pushRow: (left: SideLine, right: SideLine, changed: boolean) => void
): void {
  const delEntries = [...pendingDel]
  const addEntries = [...pendingAdd]
  pendingDel.length = 0
  pendingAdd.length = 0
  if (delEntries.length === 0 && addEntries.length === 0) return
  if (delEntries.length === 0) {
    for (const entry of addEntries) pushRow(emptySide('blank'), { kind: 'add', lineNo: entry.lineNo, text: entry.text, tokens: null }, true)
    return
  }
  if (addEntries.length === 0) {
    for (const entry of delEntries) pushRow({ kind: 'del', lineNo: entry.lineNo, text: entry.text, tokens: null }, emptySide('blank'), true)
    return
  }
  if (delEntries.length + addEntries.length > 400) {
    const count = Math.max(delEntries.length, addEntries.length)
    for (let index = 0; index < count; index += 1) {
      const del = delEntries[index]
      const add = addEntries[index]
      pushRow(
        del ? { kind: 'del', lineNo: del.lineNo, text: del.text, tokens: null } : emptySide('blank'),
        add ? { kind: 'add', lineNo: add.lineNo, text: add.text, tokens: null } : emptySide('blank'),
        true
      )
    }
    return
  }
  const delTexts = delEntries.map((entry) => entry.text)
  const addTexts = addEntries.map((entry) => entry.text)
  const changes = diffArrays(delTexts, addTexts, { maxEditLength: 900 })
  if (!changes) {
    const count = Math.max(delEntries.length, addEntries.length)
    for (let index = 0; index < count; index += 1) {
      const del = delEntries[index]
      const add = addEntries[index]
      pushRow(
        del ? { kind: 'del', lineNo: del.lineNo, text: del.text, tokens: null } : emptySide('blank'),
        add ? { kind: 'add', lineNo: add.lineNo, text: add.text, tokens: null } : emptySide('blank'),
        true
      )
    }
    return
  }
  let di = 0
  let ai = 0
  let removed: NumberedLine[] = []
  let added: NumberedLine[] = []
  const flushPairs = (): void => {
    const count = Math.max(removed.length, added.length)
    for (let index = 0; index < count; index += 1) {
      const del = removed[index]
      const add = added[index]
      const left: SideLine = del
        ? { kind: 'del', lineNo: del.lineNo, text: del.text, tokens: null }
        : emptySide('blank')
      const right: SideLine = add
        ? { kind: 'add', lineNo: add.lineNo, text: add.text, tokens: null }
        : emptySide('blank')
      pushRow(left, right, true)
    }
    removed = []
    added = []
  }
  for (const change of changes) {
    const count = Array.isArray(change.value) ? change.value.length : change.count ?? 0
    if (change.removed) {
      removed.push(...delEntries.slice(di, di + count))
      di += count
    } else if (change.added) {
      added.push(...addEntries.slice(ai, ai + count))
      ai += count
    } else {
      flushPairs()
      for (let offset = 0; offset < count; offset += 1) {
        const del = delEntries[di + offset]
        const add = addEntries[ai + offset]
        const left: SideLine = del
          ? { kind: 'context', lineNo: del.lineNo, text: del.text, tokens: null }
          : emptySide('blank')
        const right: SideLine = add
          ? { kind: 'context', lineNo: add.lineNo, text: add.text, tokens: null }
          : emptySide('blank')
        pushRow(left, right, false)
      }
      di += count
      ai += count
    }
  }
  flushPairs()
}

function effectiveEnd(start: number, count: number): number {
  return count > 0 ? start + count - 1 : start
}

function firstLine(start: number, count: number): number {
  return count > 0 ? start : start + 1
}

export function parseUnifiedPatchDetailed(patchText: string): CoreResult {
  const normalized = patchText.replace(/\r\n/g, '\n')
  const rawLines = normalized.split('\n')
  if (rawLines.length > 0 && rawLines[rawLines.length - 1] === '') rawLines.pop()
  const header = readRawHunks(rawLines)
  const rows: DiffRow[] = []
  const hunkRows: number[] = []
  const rowSides: { left: number; right: number }[] = []
  const leftLines: string[] = []
  const rightLines: string[] = []
  let additions = 0
  let deletions = 0
  let omitted = 0
  let maxLineLength = 0
  let prevOldEnd = 0
  let prevNewEnd = 0

  const pushSideText = (side: SideLine, bucket: string[]): number => {
    if (side.kind === 'blank') return -1
    const index = bucket.length
    bucket.push(side.text)
    if (side.text.length > maxLineLength) maxLineLength = side.text.length
    return index
  }

  for (let hunkIndex = 0; hunkIndex < header.hunks.length; hunkIndex += 1) {
    const hunk = header.hunks[hunkIndex]
    const info = hunk.info
    const firstOld = firstLine(info.oldStart, info.oldLines)
    const firstNew = firstLine(info.newStart, info.newLines)
    const gapOld = Math.max(0, firstOld - 1 - prevOldEnd)
    const gapNew = Math.max(0, firstNew - 1 - prevNewEnd)
    const gap = Math.min(gapOld, gapNew)
    if (gap > 0) {
      const oldRange = gap === 1 ? `${prevOldEnd + 1}` : `${prevOldEnd + 1}-${prevOldEnd + gap}`
      const newRange = gap === 1 ? `${prevNewEnd + 1}` : `${prevNewEnd + 1}-${prevNewEnd + gap}`
      rows.push({ type: 'omit', count: gap, oldRange, newRange })
      rowSides.push({ left: -1, right: -1 })
      omitted += gap
    }
    const hunkRowIndex = rows.length
    rows.push({ type: 'hunk', hunk: info, hunkIndex })
    hunkRows.push(hunkRowIndex)
    rowSides.push({ left: -1, right: -1 })

    let oldCur = info.oldStart
    let newCur = info.newStart
    const pendingDel: NumberedLine[] = []
    const pendingAdd: NumberedLine[] = []
    const pushRow = (left: SideLine, right: SideLine, changed: boolean): void => {
      const leftIndex = pushSideText(left, leftLines)
      const rightIndex = pushSideText(right, rightLines)
      rows.push({ type: 'code', left, right, changed })
      rowSides.push({ left: leftIndex, right: rightIndex })
    }
    const flush = (): void => {
      pairChangeBlock(pendingDel, pendingAdd, pushRow)
    }
    for (const rawLine of hunk.body) {
      if (rawLine.startsWith('\\')) continue
      if (rawLine.startsWith('+')) {
        pendingAdd.push({ lineNo: newCur, text: rawLine.slice(1) })
        newCur += 1
        additions += 1
        continue
      }
      if (rawLine.startsWith('-')) {
        pendingDel.push({ lineNo: oldCur, text: rawLine.slice(1) })
        oldCur += 1
        deletions += 1
        continue
      }
      flush()
      const text = rawLine.startsWith(' ') ? rawLine.slice(1) : rawLine
      pushRow(
        { kind: 'context', lineNo: oldCur, text, tokens: null },
        { kind: 'context', lineNo: newCur, text, tokens: null },
        false
      )
      oldCur += 1
      newCur += 1
    }
    flush()
    prevOldEnd = effectiveEnd(info.oldStart, info.oldLines)
    prevNewEnd = effectiveEnd(info.newStart, info.newLines)
  }

  const parsed: ParsedPatch = {
    rows,
    hunkRows,
    additions,
    deletions,
    omitted,
    maxLineLength,
    oldBlob: header.oldBlob,
    newBlob: header.newBlob,
    oldPath: header.oldPath,
    newPath: header.newPath,
    isNewFile: header.isNewFile,
    isDeletedFile: header.isDeletedFile
  }
  return { parsed, sideLines: { leftLines, rightLines, rowSides } }
}

export function parseUnifiedPatch(patchText: string): ParsedPatch {
  return parseUnifiedPatchDetailed(patchText).parsed
}
