import { existsSync, readFileSync } from 'node:fs'
import http from 'node:http'
import https from 'node:https'
import { homedir } from 'node:os'
import { join } from 'node:path'

export interface Registration {
  url: string
  token: string
  version?: string
  pid?: number
  started_at?: number
  executable?: string
}

export interface RequestOptions {
  method: 'GET' | 'POST' | 'PUT'
  body?: unknown
  timeoutMs?: number
  signal?: AbortSignal
}

const MAX_RESPONSE_BYTES = 128 * 1024 * 1024

export class CoreClientError extends Error {
  code: string
  status: number

  constructor(code: string, message: string, status = 0) {
    super(message)
    this.name = 'CoreClientError'
    this.code = code
    this.status = status
  }
}

export interface CoreTelemetry {
  lastError: { code: string; message: string } | null
  lastResponseAt: number | null
  lastAttemptAt: number | null
  lastRequest: string
  retryAttempt: number
  lastStatus: number | null
}

export const telemetry: CoreTelemetry = {
  lastError: null,
  lastResponseAt: null,
  lastAttemptAt: null,
  lastRequest: 'GET /api/snapshot',
  retryAttempt: 0,
  lastStatus: null
}
export function registrationPath(): string {
  const override = process.env.GRAZING_SERVICE_JSON
  if (override && override.length > 0) return override
  return join(homedir(), '.grazing', 'service.json')
}

export function displayRegistrationPath(): string {
  const override = process.env.GRAZING_SERVICE_JSON
  if (override && override.length > 0) return override
  return '~/.grazing/service.json'
}

export function readRegistration(): Registration {
  let raw: string
  try {
    raw = readFileSync(registrationPath(), 'utf8')
  } catch {
    throw new CoreClientError('core_not_registered', 'grazing Core 尚未运行：找不到 ~/.grazing/service.json')
  }
  let value: unknown
  try {
    value = JSON.parse(raw)
  } catch {
    throw new CoreClientError('core_registration_invalid', '~/.grazing/service.json 内容无效')
  }
  if (typeof value !== 'object' || value === null) {
    throw new CoreClientError('core_registration_invalid', '~/.grazing/service.json 内容无效')
  }
  const record = value as Record<string, unknown>
  const url = record.url
  const token = record.token
  if (typeof url !== 'string' || typeof token !== 'string' || token.length === 0) {
    throw new CoreClientError('core_registration_invalid', '~/.grazing/service.json 缺少连接信息')
  }
  let parsed: URL
  try {
    parsed = new URL(url)
  } catch {
    throw new CoreClientError('core_registration_invalid', '~/.grazing/service.json 中的地址无效')
  }
  if (parsed.protocol !== 'http:' && parsed.protocol !== 'https:') {
    throw new CoreClientError('core_registration_invalid', '~/.grazing/service.json 中的地址协议不受支持')
  }
  return {
    url: url.replace(/\/+$/, ''),
    token,
    version: typeof record.version === 'string' ? record.version : undefined,
    pid: typeof record.pid === 'number' ? record.pid : undefined,
    started_at: typeof record.started_at === 'number' ? record.started_at : undefined,
    executable: typeof record.executable === 'string' ? record.executable : undefined
  }
}

export function registrationSummary(): {
  exists: boolean
  pid?: number
  version?: string
  url?: string
  executable?: string
} {
  const path = registrationPath()
  if (!existsSync(path)) return { exists: false }
  try {
    const registration = readRegistration()
    return {
      exists: true,
      pid: registration.pid,
      version: registration.version,
      url: registration.url,
      executable: registration.executable
    }
  } catch {
    return { exists: true }
  }
}
function describeNetworkError(error: NodeJS.ErrnoException, url: URL): string {
  if (error.code === 'ECONNREFUSED') return `连接被拒绝 ${url.host}`
  if (error.code === 'ECONNRESET') return `连接被重置 ${url.host}`
  if (error.code === 'ENOTFOUND') return `无法解析主机 ${url.host}`
  if (error.code === 'ETIMEDOUT') return `连接超时 ${url.host}`
  return `无法连接 grazing Core（${url.host}）`
}

export function requestRaw(url: URL, token: string, options: RequestOptions): Promise<{ status: number; text: string }> {
  return new Promise((resolve, reject) => {
    const transport = url.protocol === 'https:' ? https : http
    const timeoutMs = options.timeoutMs ?? 20000
    const bodyText = options.body === undefined ? null : JSON.stringify(options.body)
    let settled = false
    const finish = (error: Error | null, value?: { status: number; text: string }): void => {
      if (settled) return
      settled = true
      options.signal?.removeEventListener('abort', onAbort)
      if (error) reject(error)
      else resolve(value as { status: number; text: string })
    }
    const onAbort = (): void => {
      request.destroy()
      finish(new CoreClientError('request_cancelled', '请求已被新的请求取代'))
    }
    const request = transport.request(
      url,
      {
        method: options.method,
        headers: {
          Authorization: `Bearer ${token}`,
          Accept: 'application/json',
          ...(bodyText === null
            ? {}
            : {
                'Content-Type': 'application/json',
                'Content-Length': Buffer.byteLength(bodyText)
              })
        },
        timeout: timeoutMs
      },
      (response) => {
        const chunks: Buffer[] = []
        let total = 0
        response.on('data', (chunk: Buffer) => {
          total += chunk.length
          if (total > MAX_RESPONSE_BYTES) {
            request.destroy()
            finish(new CoreClientError('core_response_too_large', 'Core 响应超过本机客户端上限'))
            return
          }
          chunks.push(chunk)
        })
        response.on('end', () => {
          finish(null, { status: response.statusCode ?? 0, text: Buffer.concat(chunks).toString('utf8') })
        })
        response.on('error', () => finish(new CoreClientError('core_unavailable', '与 grazing Core 的连接中断')))
      }
    )
    request.on('timeout', () => {
      request.destroy()
      finish(new CoreClientError('core_timeout', '请求 grazing Core 超时'))
    })
    request.on('error', (error: NodeJS.ErrnoException) => {
      finish(new CoreClientError('core_unavailable', describeNetworkError(error, url)))
    })
    if (options.signal) {
      if (options.signal.aborted) {
        onAbort()
        return
      }
      options.signal.addEventListener('abort', onAbort, { once: true })
    }
    if (bodyText !== null) request.write(bodyText)
    request.end()
  })
}

export async function coreRequest<T>(method: RequestOptions['method'], path: string, options: Omit<RequestOptions, 'method'> = {}): Promise<T> {
  const requestPath = path.split('?')[0]
  telemetry.lastRequest = `${method} ${requestPath}`
  telemetry.lastAttemptAt = Date.now()
  try {
    const registration = readRegistration()
    const url = new URL(path, `${registration.url}/`)
    const response = await requestRaw(url, registration.token, { ...options, method })
    let parsed: unknown = null
    if (response.text.length > 0) {
      try {
        parsed = JSON.parse(response.text)
      } catch {
        if (response.status >= 400) {
          throw new CoreClientError('core_http_error', `Core 返回 HTTP ${response.status}`, response.status)
        }
        throw new CoreClientError('core_invalid_response', 'Core 返回了无法解析的响应')
      }
    }
    if (response.status >= 400) {
      const errorRecord =
        typeof parsed === 'object' && parsed !== null ? (parsed as Record<string, unknown>).error : undefined
      const record = typeof errorRecord === 'object' && errorRecord !== null ? (errorRecord as Record<string, unknown>) : {}
      const code = typeof record.code === 'string' ? record.code : 'core_http_error'
      const message = typeof record.message === 'string' ? record.message : `Core 返回 HTTP ${response.status}`
      throw new CoreClientError(code, message, response.status)
    }
    telemetry.lastResponseAt = Date.now()
    telemetry.lastError = null
    telemetry.lastStatus = response.status
    if (parsed === null || typeof parsed !== 'object') {
      throw new CoreClientError('core_invalid_response', 'Core 返回了空响应')
    }
    return parsed as T
  } catch (error) {
    const normalized =
      error instanceof CoreClientError
        ? error
        : new CoreClientError('desktop_error', error instanceof Error ? error.message : '未知错误')
    if (normalized.code !== 'request_cancelled') {
      telemetry.lastError = { code: normalized.code, message: normalized.message }
      if (normalized.status > 0) telemetry.lastStatus = normalized.status
    }
    throw normalized
  }
}
