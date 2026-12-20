export type TokenClass = 'tk-k' | 'tk-s' | 'tk-f' | 'tk-t' | 'tk-c' | 'tk-n' | 'tk-p' | 'tk-o'

export interface TokenSpan {
  from: number
  to: number
  cls: TokenClass
}

export type SideKind = 'context' | 'add' | 'del' | 'blank'

export interface SideLine {
  kind: SideKind
  lineNo: number | null
  text: string
  tokens: TokenSpan[] | null
}

export interface HunkInfo {
  header: string
  section: string
  oldStart: number
  oldLines: number
  newStart: number
  newLines: number
}

export type DiffRow =
  | { type: 'hunk'; hunk: HunkInfo; hunkIndex: number }
  | { type: 'omit'; count: number; oldRange: string; newRange: string }
  | { type: 'code'; left: SideLine; right: SideLine; changed: boolean }

export interface ParsedPatch {
  rows: DiffRow[]
  hunkRows: number[]
  additions: number
  deletions: number
  omitted: number
  maxLineLength: number
  oldBlob: string | null
  newBlob: string | null
  oldPath: string | null
  newPath: string | null
  isNewFile: boolean
  isDeletedFile: boolean
}

export interface ParsedPatchResponse {
  parsed: ParsedPatch
  highlightMs: number
  parseMs: number
}

export function rowHeight(row: DiffRow): number {
  if (row.type === 'hunk') return 26
  if (row.type === 'omit') return 24
  return 22
}

export function emptySide(kind: SideKind = 'blank'): SideLine {
  return { kind, lineNo: null, text: '', tokens: null }
}
