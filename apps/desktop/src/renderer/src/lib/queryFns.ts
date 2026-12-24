import type { DiffMode, StatusOutput } from '@shared/types'
import { ApiError, callCore } from './api'
import { languageFromPath, type LanguageInfo } from './languages'
import { parsePatchAsync } from './diff/workerClient'
import { parseUnifiedPatchDetailed } from './diff/parsePatch'
import { formatBytes } from './format'

export const queryKeys = {
  snapshot: ['core', 'snapshot'] as const,
  info: ['core', 'info'] as const,
  usage: ['core', 'usage'] as const,
  settings: ['core', 'settings'] as const,
  agentTools: ['core', 'agentTools'] as const,
  jobs: ['core', 'jobs'] as const,
  updateStatus: ['core', 'updateStatus'] as const,
  status: (id: string) => ['core', 'status', id] as const,
  diffFiles: (id: string, mode: DiffMode) => ['core', 'diffFiles', id, mode] as const,
  patch: (id: string, project: string, path: string, mode: DiffMode, oldPath: string | null = null) => ['core', 'patch', id, project, path, mode, oldPath] as const,
  removalPlan: (id: string) => ['core', 'removalPlan', id] as const,
  job: (id: string) => ['core', 'job', id] as const,
  jobLog: (id: string) => ['core', 'jobLog', id] as const
}

export interface Semaphore {
  run<T>(task: () => Promise<T>): Promise<T>
  activeCount(): number
}

export function createSemaphore(limit: number): Semaphore {
  let active = 0
  const waiting: (() => void)[] = []
  const next = (): void => {
    if (active >= limit) return
    const resume = waiting.shift()
    if (!resume) return
    active += 1
    resume()
  }
  return {
    run<T>(task: () => Promise<T>): Promise<T> {
      return new Promise<T>((resolve, reject) => {
        const start = (): void => {
          task()
            .then(resolve, reject)
            .finally(() => {
              active -= 1
              next()
            })
        }
        if (active < limit) {
          active += 1
          start()
        } else {
          waiting.push(start)
        }
      })
    },
    activeCount: () => active
  }
}

export const statusLimiter = createSemaphore(4)

export function statusQueryFn(id: string): () => Promise<StatusOutput> {
  return () => statusLimiter.run(() => callCore('workspaceStatus', { id }))
}

export function countTextMetrics(text: string): { bytes: number; lines: number } {
  let bytes = 0
  let lines = 1
  for (let index = 0; index < text.length; index += 1) {
    const code = text.charCodeAt(index)
    if (code === 10) lines += 1
    if (code < 0x80) bytes += 1
    else if (code < 0x800) bytes += 2
    else if (code >= 0xd800 && code <= 0xdbff) {
      bytes += 4
      index += 1
    } else bytes += 3
  }
  return { bytes, lines }
}

export interface PatchQueryResult {
  parsed: import('./diff/types').ParsedPatch
  language: LanguageInfo
  bytes: number
  lines: number
  truncated: boolean
  escaped: boolean
  limit: number
  parseMs: number
  highlightMs: number
  progressive?: boolean
  highlightPromise?: Promise<import('./diff/types').ParsedPatchResponse | null> | null
}

export async function loadParsedPatch(
  params: { id: string; project: string; path: string; mode: DiffMode; oldPath?: string | null },
  signal?: AbortSignal
): Promise<PatchQueryResult> {
  const language = languageFromPath(params.path)
  const fetchAt = performance.now()
  const patch = await callCore('diffPatch', params)
  const fetchedAt = performance.now()
  if (signal?.aborted) throw new ApiError('request_cancelled', '请求已被新的请求取代')
  const metrics = countTextMetrics(patch.text)
  const bytes = patch.bytes > 0 ? patch.bytes : metrics.bytes
  const parseStart = performance.now()
  const core = parseUnifiedPatchDetailed(patch.text)
  const parsedAt = performance.now()
  const parseMs = Math.round((parsedAt - parseStart) * 100) / 100
  const totalLines = core.sideLines.leftLines.length + core.sideLines.rightLines.length
  const progressive = language.id !== 'plain' && totalLines > 2000
  if (!progressive) {
    try {
      const parsed = await parsePatchAsync(patch.text, language.id, signal)
      const completedAt = performance.now()
      if (typeof window !== 'undefined' && typeof window.grazing?.perfMark === 'function') {
        void window.grazing.perfMark({
          name: 'patch-timing',
          data: {
            fetchStartAt: Math.round(fetchAt),
            fetchMs: Math.round(fetchedAt - fetchAt),
            clientParseMs: Math.round(completedAt - fetchedAt),
            workerParseMs: parsed.parseMs,
            workerHighlightMs: parsed.highlightMs,
            at: Math.round(completedAt)
          }
        })
      }
      return { parsed: parsed.parsed, language, bytes, lines: metrics.lines, truncated: patch.truncated, escaped: patch.escaped, limit: patch.limit, parseMs: parsed.parseMs, highlightMs: parsed.highlightMs }
    } catch (error) {
      if (error && typeof error === 'object' && 'code' in error && (error as { code?: string }).code === 'request_cancelled') {
        throw new ApiError('request_cancelled', '请求已被新的请求取代')
      }
      throw new ApiError('patch_parse_failed', error instanceof Error ? error.message : 'diff 解析失败')
    }
  }
  const highlightPromise = parsePatchAsync(patch.text, language.id, signal).catch(() => null)
  if (typeof window !== 'undefined' && typeof window.grazing?.perfMark === 'function') {
    void window.grazing.perfMark({
      name: 'patch-timing',
      data: {
        fetchStartAt: Math.round(fetchAt),
        fetchMs: Math.round(fetchedAt - fetchAt),
        clientParseMs: Math.round(parsedAt - fetchedAt),
        workerParseMs: parseMs,
        workerHighlightMs: 0,
        at: Math.round(parsedAt)
      }
    })
  }
  return { parsed: core.parsed, language, bytes, lines: metrics.lines, truncated: patch.truncated, escaped: patch.escaped, limit: patch.limit, parseMs, highlightMs: 0, progressive: true, highlightPromise }
}

export function patchTooLargeMessage(error: unknown): { bytes: number; lines: number } | null {
  if (!(error instanceof ApiError) || error.code !== 'patch_too_large') return null
  const [bytesText, linesText] = error.message.split('|')
  const bytes = Number(bytesText)
  const lines = Number(linesText)
  if (!Number.isFinite(bytes) || !Number.isFinite(lines)) return null
  return { bytes, lines }
}

export function formatTooLargeMeta(meta: { bytes: number; lines: number }): string {
  return `${formatBytes(meta.bytes, 2)} / ${meta.lines.toLocaleString()} 行`
}
