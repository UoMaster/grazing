import type { LanguageId } from '../languages'
import type { ParsedPatchResponse } from './types'

interface WorkerResponse {
  ok: boolean
  result?: ParsedPatchResponse
  error?: string
}

async function fallbackParse(patchText: string, language: LanguageId): Promise<ParsedPatchResponse> {
  const module = await import('./parseAndHighlight')
  return module.parseAndHighlight(patchText, language)
}

export function parsePatchAsync(patchText: string, language: LanguageId, signal?: AbortSignal): Promise<ParsedPatchResponse> {
  if (typeof Worker === 'undefined') {
    return fallbackParse(patchText, language)
  }
  return new Promise<ParsedPatchResponse>((resolve, reject) => {
    if (signal?.aborted) {
      reject(Object.assign(new Error('请求已被新的请求取代'), { code: 'request_cancelled' }))
      return
    }
    const worker = new Worker(new URL('./worker.ts', import.meta.url), { type: 'module', name: 'grazing-diff-parser' })
    let settled = false
    const cleanup = (): void => {
      worker.onmessage = null
      worker.onerror = null
      worker.terminate()
      signal?.removeEventListener('abort', onAbort)
    }
    const finish = (error: Error | null, value?: ParsedPatchResponse): void => {
      if (settled) return
      settled = true
      cleanup()
      if (error) reject(error)
      else resolve(value as ParsedPatchResponse)
    }
    const onAbort = (): void => {
      finish(Object.assign(new Error('请求已被新的请求取代'), { code: 'request_cancelled' }))
    }
    signal?.addEventListener('abort', onAbort, { once: true })
    worker.onmessage = (event: MessageEvent<WorkerResponse>) => {
      const data = event.data
      if (!data || data.ok !== true || !data.result) {
        finish(new Error(data?.error ?? 'diff 解析失败'))
        return
      }
      finish(null, data.result)
    }
    worker.onerror = () => {
      void fallbackParse(patchText, language)
        .then((result) => finish(null, result))
        .catch(() => finish(new Error('diff 解析 Worker 出错')))
    }
    worker.postMessage({ patch: patchText, language })
  })
}
