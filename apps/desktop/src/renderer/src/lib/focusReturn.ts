let pending = false

export function markFocusReturn(): void {
  pending = true
}

export function consumeFocusReturn(): boolean {
  const value = pending
  pending = false
  return value
}
