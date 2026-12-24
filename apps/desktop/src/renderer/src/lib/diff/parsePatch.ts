import { diffArrays } from 'diff'
import type { DiffRow, HunkInfo, ParsedPatch, SideLine } from './types'
import { emptySide } from './types'

interface RawHunk {
  info: HunkInfo
  body: string[]
  section: number
  combined: boolean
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

function parseRange(token: string): { start: number; lines: number } | null {
  const parts = token.split(',')
  const start = Number(parts[0])
  if (!Number.isFinite(start)) return null
  const lines = parts[1] === undefined ? 1 : Number(parts[1])
  return { start, lines: Number.isFinite(lines) ? lines : 1 }
}

function parseHeader(line: string): { info: HunkInfo; combined: boolean } | null {
  const cleaned = line.endsWith('\r') ? line.slice(0, -1) : line
  const match = HUNK_RE.exec(cleaned)
  if (match) {
    const oldStart = Number(match[1])
    const oldLines = match[2] === undefined ? 1 : Number(match[2])
    const newStart = Number(match[3])
    const newLines = match[4] === undefined ? 1 : Number(match[4])
    return {
      info: {
        header: cleaned,
        section: (match[5] ?? '').trim(),
        oldStart,
        oldLines,
        newStart,
        newLines
      },
      combined: false
    }
  }
  if (!cleaned.startsWith('@@@')) return null
  const tokens = cleaned.split(' ')
  let old: { start: number; lines: number } | null = null
  let fresh: { start: number; lines: number } | null = null
  let close = 1
  for (; close < tokens.length; close += 1) {
    const token = tokens[close]
    if (token.startsWith('@@')) break
    if (token.startsWith('-') && old === null) old = parseRange(token.slice(1))
    else if (token.startsWith('+') && fresh === null) fresh = parseRange(token.slice(1))
  }
  if (!old || !fresh) return null
  return {
    info: {
      header: cleaned,
      section: tokens.slice(close + 1).join(' ').trim(),
      oldStart: old.start,
      oldLines: old.lines,
      newStart: fresh.start,
      newLines: fresh.lines
    },
    combined: true
  }
}

function unquotePath(input: string): string {
  if (!input.startsWith('"')) return input
  let out = ''
  let index = 1
  while (index < input.length) {
    const ch = input[index]
    if (ch === '"') break
    if (ch === '\\' && index + 1 < input.length) {
      const next = input[index + 1]
      if (next >= '0' && next <= '7') {
        let digits = ''
        let cursor = index + 1
        while (cursor < input.length && digits.length < 3 && input[cursor] >= '0' && input[cursor] <= '7') {
          digits += input[cursor]
          cursor += 1
        }
        out += String.fromCharCode(parseInt(digits, 8))
        index = cursor
        continue
      }
      const map: Record<string, string> = { t: '\t', n: '\n', r: '\r', a: '\x07', b: '\b', f: '\f', v: '\v', '\\': '\\', '"': '"' }
      out += next in map ? map[next] : next
      index += 2
      continue
    }
    out += ch
    index += 1
  }
  return out
}

function normalizePath(raw: string): string {
  const text = raw.trimStart()
  let pathText: string
  if (text.startsWith('"')) {
    const end = findClosingQuote(text)
    pathText = unquotePath(end >= 0 ? text.slice(0, end + 1) : text)
  } else {
    const tab = text.indexOf('\t')
    pathText = tab >= 0 ? text.slice(0, tab) : text
  }
  if (pathText === '/dev/null') return pathText
  return pathText.replace(/^[ab]\//, '')
}

function findClosingQuote(text: string): number {
  let escaped = false
  for (let index = 1; index < text.length; index += 1) {
    const ch = text[index]
    if (escaped) {
      escaped = false
      continue
    }
    if (ch === '\\') {
      escaped = true
      continue
    }
    if (ch === '"') return index
  }
  return -1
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
  let section = -1
  let seenHunk = false
  let sectionOldPath: string | null = null
  let sectionNewPath: string | null = null
  for (const rawLine of lines) {
    const line = rawLine.endsWith('\r') ? rawLine.slice(0, -1) : rawLine
    if (line.startsWith('diff --git ') || line.startsWith('diff --cc ')) {
      if (sectionOldPath !== null && oldPath === null) oldPath = sectionOldPath
      if (sectionNewPath !== null) newPath = sectionNewPath
      section += 1
      seenHunk = false
      current = null
      sectionOldPath = null
      sectionNewPath = null
      continue
    }
    if (!seenHunk) {
      const indexMatch = INDEX_RE.exec(line)
      if (indexMatch) {
        const beforeOld = extractBlob(indexMatch[1])
        const beforeNew = extractBlob(indexMatch[2])
        if (oldBlob === null && beforeOld !== null) oldBlob = beforeOld
        if (newBlob === null && beforeNew !== null) newBlob = beforeNew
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
        sectionOldPath = normalizePath(line.slice(4))
        if (sectionOldPath === '/dev/null') isNewFile = true
        continue
      }
      if (line.startsWith('+++ ')) {
        sectionNewPath = normalizePath(line.slice(4))
        if (sectionNewPath === '/dev/null') isDeletedFile = true
        continue
      }
      if (line.startsWith('@@')) {
        const parsed = parseHeader(line)
        if (parsed) {
          current = { info: parsed.info, body: [], section, combined: parsed.combined }
          hunks.push(current)
          seenHunk = true
        }
      }
      continue
    }
    if (line.startsWith('@@')) {
      const parsed = parseHeader(line)
      if (parsed) {
        current = { info: parsed.info, body: [], section, combined: parsed.combined }
        hunks.push(current)
      }
      continue
    }
    if (current && !line.startsWith('diff --git ') && !line.startsWith('diff --cc ')) {
      current.body.push(rawLine)
    }
  }
  if (sectionOldPath !== null && oldPath === null) oldPath = sectionOldPath
  if (sectionNewPath !== null) newPath = sectionNewPath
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
  const rawLines = patchText.split('\n')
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
  let prevSection = -2

  const pushSideText = (side: SideLine, bucket: string[]): number => {
    if (side.kind === 'blank') return -1
    const index = bucket.length
    bucket.push(side.text)
    if (side.text.length > maxLineLength) maxLineLength = side.text.length
    return index
  }

  for (let hunkIndex = 0; hunkIndex < header.hunks.length; hunkIndex += 1) {
    const hunk = header.hunks[hunkIndex]
    if (hunk.section !== prevSection) {
      prevSection = hunk.section
      prevOldEnd = 0
      prevNewEnd = 0
    }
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
    const pushRow = (left: SideLine, right: SideLine, changed: boolean): void => {
      const leftIndex = pushSideText(left, leftLines)
      const rightIndex = pushSideText(right, rightLines)
      rows.push({ type: 'code', left, right, changed })
      rowSides.push({ left: leftIndex, right: rightIndex })
    }
    if (hunk.combined) {
      for (const rawLine of hunk.body) {
        if (rawLine.startsWith('\\') || rawLine.length === 0) continue
        const prefix = rawLine.slice(0, 2).padEnd(2, ' ')
        const text = rawLine.slice(2)
        const hasPlus = prefix.includes('+')
        const hasMinus = prefix.includes('-')
        if (hasPlus && hasMinus) {
          pushRow(
            { kind: 'del', lineNo: oldCur, text, tokens: null },
            { kind: 'add', lineNo: newCur, text, tokens: null },
            true
          )
          oldCur += 1
          newCur += 1
          additions += 1
          deletions += 1
        } else if (hasPlus) {
          pushRow(emptySide('blank'), { kind: 'add', lineNo: newCur, text, tokens: null }, true)
          newCur += 1
          additions += 1
        } else if (hasMinus) {
          pushRow({ kind: 'del', lineNo: oldCur, text, tokens: null }, emptySide('blank'), true)
          oldCur += 1
          deletions += 1
        } else {
          pushRow(
            { kind: 'context', lineNo: oldCur, text, tokens: null },
            { kind: 'context', lineNo: newCur, text, tokens: null },
            false
          )
          oldCur += 1
          newCur += 1
        }
      }
    } else {
      const pendingDel: NumberedLine[] = []
      const pendingAdd: NumberedLine[] = []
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
    }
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
