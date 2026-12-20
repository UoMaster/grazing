export const EMPTY_DIFF = () => ({ files: [], errors: [], untracked: 0 })

export const DEFAULT_OPTIONS = {
  settingsFail: false,
  attachFail: false,
  attachReuse: false,
  jobDelayMs: 320,
  jobFail: false,
  failNextJob: false,
  buildConflicts: [],
  snapshotEmpty: false,
  statusErrorId: null,
  removalVariant: 'default',
  removalPlanError: false,
  diffError: null,
  patchError: null,
  fetchDelayMs: 0,
  orcaUnavailable: false,
  openFail: false,
  outage: false,
  warnings: [],
  binaryPath: null,
  oversizePath: null,
  infoPid: null,
  infoVersion: null,
  branchesError: false
}

export function sendJson(res, status, body) {
  const text = JSON.stringify(body)
  res.writeHead(status, { 'Content-Type': 'application/json', 'Content-Length': Buffer.byteLength(text) })
  res.end(text)
}

export function sendError(res, status, code, message) {
  sendJson(res, status, { error: { code, message } })
}

export async function readBody(req) {
  const chunks = []
  let total = 0
  for await (const chunk of req) {
    total += chunk.length
    if (total > 2 * 1024 * 1024) throw Object.assign(new Error('body too large'), { status: 413, code: 'body_too_large' })
    chunks.push(chunk)
  }
  if (chunks.length === 0) return null
  const text = Buffer.concat(chunks).toString('utf8')
  if (text.trim().length === 0) return null
  try {
    return JSON.parse(text)
  } catch {
    throw Object.assign(new Error('invalid JSON body'), { status: 400, code: 'invalid_json' })
  }
}

export function originAllowed(req) {
  const origin = req.headers.origin
  if (!origin) return true
  try {
    const parsed = new URL(origin)
    return ['127.0.0.1', 'localhost', '::1'].includes(parsed.hostname)
  } catch {
    return false
  }
}
