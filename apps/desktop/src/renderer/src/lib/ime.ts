let composing = false
let listenersInstalled = false

function install(): void {
  if (listenersInstalled || typeof window === 'undefined') return
  listenersInstalled = true
  window.addEventListener('compositionstart', () => {
    composing = true
  }, true)
  window.addEventListener('compositionend', () => {
    composing = false
  }, true)
  window.addEventListener('blur', () => {
    composing = false
  })
}

export function trackComposition(): void {
  install()
}

export function isComposingEvent(event: Event | KeyboardEvent): boolean {
  const keyEvent = event as KeyboardEvent
  if (composing) return true
  if ('isComposing' in keyEvent && keyEvent.isComposing) return true
  if ('keyCode' in keyEvent && keyEvent.keyCode === 229) return true
  return false
}

export function isTextEntryTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false
  if (target.isContentEditable) return true
  const tag = target.tagName
  if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return true
  return target.closest('[role="combobox"]') !== null
}

export function isModKey(event: KeyboardEvent, key: string): boolean {
  if (event.key.toLowerCase() !== key.toLowerCase()) return false
  const mod = navigator.platform.startsWith('Mac') ? event.metaKey : event.ctrlKey
  return mod && !event.altKey
}

export function hasMod(event: KeyboardEvent): boolean {
  return navigator.platform.startsWith('Mac') ? event.metaKey : event.ctrlKey
}
