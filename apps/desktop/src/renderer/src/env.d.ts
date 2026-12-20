/// <reference types="vite/client" />
import type { GrazingBridge } from '@shared/ipc'

declare global {
  interface Window {
    grazing: GrazingBridge
  }
}

export {}
