import type { ApiResult } from '@shared/types'
import type { CoreMethod, CoreMethodMap } from '@shared/ipc'

export class ApiError extends Error {
  code: string

  constructor(code: string, message: string) {
    super(message)
    this.name = 'ApiError'
    this.code = code
  }
}

export function unwrap<T>(result: ApiResult<T>): T {
  if (result.ok) return result.data
  throw new ApiError(result.error.code, result.error.message)
}

export async function callCore<M extends CoreMethod>(method: M, params?: CoreMethodMap[M]['params']): Promise<CoreMethodMap[M]['result']> {
  try {
    const result = await window.grazing.call(method, params)
    return unwrap(result)
  } catch (error) {
    if (error instanceof ApiError) throw error
    if (error instanceof Error) throw new ApiError('desktop_error', error.message)
    throw new ApiError('desktop_error', '未知错误')
  }
}

export async function copyToClipboard(text: string): Promise<void> {
  unwrap(await window.grazing.copyText(text))
}

export async function updatePrefs(patch: Parameters<GrazingBridgeUpdate>[0]): Promise<AppPreferences> {
  return unwrap(await window.grazing.updatePrefs(patch))
}

type GrazingBridgeUpdate = typeof window.grazing.updatePrefs
type AppPreferences = Extract<Awaited<ReturnType<GrazingBridgeUpdate>>, { ok: true }>['data']

export function errorParts(error: unknown): { code: string; message: string } {
  if (error instanceof ApiError) return { code: error.code, message: error.message }
  if (error instanceof Error) return { code: 'desktop_error', message: error.message }
  return { code: 'desktop_error', message: '未知错误' }
}

export function isAbortError(error: unknown): boolean {
  return error instanceof ApiError && (error.code === 'request_cancelled' || error.code === 'core_timeout')
}
