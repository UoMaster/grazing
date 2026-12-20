import type { LanguageId } from '../languages'
import { parseAndHighlight } from './parseAndHighlight'

interface WorkerRequest {
  patch: string
  language: LanguageId
}

interface WorkerResponse {
  ok: boolean
  result?: ReturnType<typeof parseAndHighlight>
  error?: string
}

self.onmessage = (event: MessageEvent<WorkerRequest>) => {
  const { patch, language } = event.data
  try {
    const result = parseAndHighlight(patch, language)
    const response: WorkerResponse = { ok: true, result }
    ;(self as unknown as { postMessage(value: unknown): void }).postMessage(response)
  } catch (error) {
    const response: WorkerResponse = { ok: false, error: error instanceof Error ? error.message : 'parse failed' }
    ;(self as unknown as { postMessage(value: unknown): void }).postMessage(response)
  }
}
