let homeDir = ''

export function setHomeDir(value: string): void {
  homeDir = value.replace(/\/+$/, '')
}

export function getHomeDir(): string {
  return homeDir
}

export function displayPath(path: string): string {
  if (!path) return path
  if (homeDir && (path === homeDir || path.startsWith(`${homeDir}/`))) {
    return `~${path.slice(homeDir.length)}`
  }
  return path
}

export function basename(path: string): string {
  const trimmed = path.replace(/\/+$/, '')
  const index = trimmed.lastIndexOf('/')
  return index >= 0 ? trimmed.slice(index + 1) : trimmed
}

export function dirname(path: string): string {
  const trimmed = path.replace(/\/+$/, '')
  const index = trimmed.lastIndexOf('/')
  if (index <= 0) return index === 0 ? '/' : ''
  return trimmed.slice(0, index)
}

export function baseNameNoExt(path: string): string {
  const name = basename(path)
  const dot = name.lastIndexOf('.')
  return dot > 0 ? name.slice(0, dot) : name
}

export function middlePath(path: string, max = 64): string {
  if (path.length <= max) return path
  const keep = Math.floor((max - 1) / 2)
  return `${path.slice(0, keep)}…${path.slice(path.length - (max - keep - 1))}`
}

export function compactPath(path: string, keepSegments = 4): string {
  const shown = displayPath(path)
  const parts = shown.split('/')
  if (parts.length <= keepSegments + 1) return shown
  return `${parts.slice(0, keepSegments).join('/')}/…/${parts.slice(-1)[0]}`
}
