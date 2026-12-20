import http from 'node:http'
import https from 'node:https'
import type { CoreStreamEvent, StreamStatus } from '@shared/types'
import { CoreClientError, readRegistration, telemetry } from './core'

interface StreamCallbacks {
  onEvent(event: CoreStreamEvent): void
  onStatus(status: StreamStatus): void
}

function retryDelay(attempt: number): number {
  if (attempt <= 1) return 2000
  if (attempt === 2) return 4000
  if (attempt === 3) return 8000
  return 15000
}

export class CoreEventStream {
  private callbacks: StreamCallbacks
  private request: http.ClientRequest | null = null
  private timer: NodeJS.Timeout | null = null
  private stopped = false
  private attempt = 0

  constructor(callbacks: StreamCallbacks) {
    this.callbacks = callbacks
  }

  start(): void {
    this.stopped = false
    this.connect()
  }

  stop(): void {
    this.stopped = true
    if (this.timer) clearTimeout(this.timer)
    this.timer = null
    this.request?.destroy()
    this.request = null
  }

  private emitStatus(state: StreamStatus['state'], error: StreamStatus['error'], attempt = this.attempt): void {
    this.callbacks.onStatus({
      state,
      attempt,
      lastResponseAt: telemetry.lastResponseAt,
      error
    })
  }

  private connect(): void {
    if (this.stopped) return
    let url: URL
    let token: string
    try {
      const registration = readRegistration()
      url = new URL('/api/events', `${registration.url}/`)
      token = registration.token
    } catch (error) {
      const normalized =
        error instanceof CoreClientError
          ? { code: error.code, message: error.message }
          : { code: 'core_unavailable', message: '无法读取 Core 连接信息' }
      this.handleDisconnect(normalized)
      return
    }
    const transport = url.protocol === 'https:' ? https : http
    let closed = false
    const request = transport.request(
      url,
      {
        method: 'GET',
        headers: {
          Authorization: `Bearer ${token}`,
          Accept: 'text/event-stream',
          'Cache-Control': 'no-cache',
          Connection: 'keep-alive'
        }
      },
      (response) => {
        if (response.statusCode !== 200) {
          response.resume()
          closeWith({ code: 'core_stream_failed', message: `Core 事件流返回 HTTP ${response.statusCode ?? 0}` })
          return
        }
        telemetry.lastResponseAt = Date.now()
        telemetry.lastError = null
        this.attempt = 0
        this.emitStatus('connected', null, 0)
        let buffer = ''
        let eventName = 'message'
        let dataLines: string[] = []
        const dispatch = (): void => {
          if (dataLines.length === 0) {
            eventName = 'message'
            return
          }
          const raw = dataLines.join('\n')
          let data: unknown = raw
          try {
            data = raw.length > 0 ? JSON.parse(raw) : null
          } catch {
            data = raw
          }
          const event: CoreStreamEvent = { type: eventName || 'message', data }
          eventName = 'message'
          dataLines = []
          telemetry.lastResponseAt = Date.now()
          this.callbacks.onEvent(event)
        }
        response.setEncoding('utf8')
        response.on('data', (chunk: string) => {
          buffer += chunk
          let boundary = buffer.indexOf('\n')
          while (boundary >= 0) {
            const rawLine = buffer.slice(0, boundary)
            buffer = buffer.slice(boundary + 1)
            const line = rawLine.endsWith('\r') ? rawLine.slice(0, -1) : rawLine
            if (line.length === 0) {
              dispatch()
            } else if (line.startsWith(':')) {
              telemetry.lastResponseAt = Date.now()
            } else if (line.startsWith('event:')) {
              eventName = line.slice(6).trim()
            } else if (line.startsWith('data:')) {
              dataLines.push(line.slice(5).trimStart())
            }
            boundary = buffer.indexOf('\n')
          }
        })
        response.on('end', () => closeWith({ code: 'core_stream_closed', message: 'Core 事件流已关闭' }))
        response.on('error', () => closeWith({ code: 'core_unavailable', message: 'Core 事件流连接中断' }))
      }
    )
    const closeWith = (error: { code: string; message: string }): void => {
      if (closed) return
      closed = true
      if (this.request === request) this.request = null
      try {
        request.destroy()
      } catch {
        void 0
      }
      this.handleDisconnect(error)
    }
    this.request = request
    request.on('error', (error: NodeJS.ErrnoException) => {
      const host = url.host
      const message =
        error.code === 'ECONNREFUSED'
          ? `连接被拒绝 ${host}`
          : error.code === 'ENOENT'
            ? `无法连接 ${host}`
            : '无法连接 grazing Core'
      closeWith({ code: 'core_unavailable', message })
    })
    request.end()
  }

  private handleDisconnect(error: { code: string; message: string }): void {
    if (this.stopped) return
    this.attempt += 1
    telemetry.lastError = error
    telemetry.retryAttempt = this.attempt
    telemetry.lastAttemptAt = Date.now()
    this.emitStatus('disconnected', error, this.attempt)
    if (this.timer) clearTimeout(this.timer)
    this.timer = setTimeout(() => {
      this.timer = null
      this.connect()
    }, retryDelay(this.attempt))
  }
}
