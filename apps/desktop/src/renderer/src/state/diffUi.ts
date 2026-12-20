import { create } from 'zustand'

interface DiffUiState {
  wrap: boolean
  viewMode: 'split' | 'unified'
  setWrap: (wrap: boolean) => void
  toggleWrap: () => void
  setViewMode: (viewMode: 'split' | 'unified') => void
  toggleView: () => void
}

export const useDiffUiStore = create<DiffUiState>((set) => ({
  wrap: false,
  viewMode: 'split',
  setWrap: (wrap) => set({ wrap }),
  toggleWrap: () => set((state) => ({ wrap: !state.wrap })),
  setViewMode: (viewMode) => set({ viewMode }),
  toggleView: () => set((state) => ({ viewMode: state.viewMode === 'split' ? 'unified' : 'split' }))
}))
