export type CommandGroup = 'workspaces' | 'current' | 'global' | 'hunks' | 'files' | 'fileActions'

export interface CommandItem {
  id: string
  group: CommandGroup
  title: string
  description?: string
  searchText?: string
  shortcut?: string
  shortcutLabel?: string
  disabledReason?: string | null
  badge?: string
  badgeKind?: 'amber' | 'clean' | 'normal'
  dot?: 'green' | 'amber' | 'red' | 'hollow'
  recent?: boolean
  run?: () => void | Promise<void>
  data?: Record<string, string | number | undefined>
}

export const GROUP_ORDER: CommandGroup[] = ['workspaces', 'current', 'global', 'hunks', 'files', 'fileActions']

const CONTEXT_BOOST: Record<CommandGroup, number> = {
  current: 60,
  hunks: 55,
  files: 50,
  fileActions: 48,
  workspaces: 25,
  global: 10
}

function normalize(value: string): string {
  return value.toLowerCase().replace(/\s+/g, ' ').trim()
}

function scoreToken(item: CommandItem, token: string): number {
  const title = normalize(item.title)
  const description = normalize(item.description ?? '')
  const search = normalize(item.searchText ?? '')
  if (title === token) return 120
  if (title.startsWith(token)) return 90
  if (title.includes(token)) return 70
  if (search.includes(token)) return 58
  if (description.includes(token)) return 40
  return 0
}

export interface GroupedCommands {
  group: CommandGroup
  items: CommandItem[]
  score: number
}

export function filterCommands(items: CommandItem[], query: string, recentIds: string[]): GroupedCommands[] {
  const normalizedQuery = normalize(query)
  if (normalizedQuery.length === 0) {
    const groups: GroupedCommands[] = []
    for (const group of GROUP_ORDER) {
      const groupItems = items.filter((item) => item.group === group)
      if (groupItems.length > 0) groups.push({ group, items: groupItems, score: 0 })
    }
    return groups
  }
  const tokens = normalizedQuery.split(' ').filter(Boolean)
  const scored = items
    .map((item, index) => {
      const haystack = normalize(`${item.title} ${item.description ?? ''} ${item.searchText ?? ''}`)
      if (!tokens.every((token) => haystack.includes(token))) return null
      let score = 0
      for (const token of tokens) score += scoreToken(item, token)
      const groupBoost = CONTEXT_BOOST[item.group]
      const recentIndex = recentIds.indexOf(item.id)
      const recentBoost = recentIndex >= 0 ? Math.max(0, 24 - recentIndex * 3) : 0
      return { item, index, score: score + groupBoost + recentBoost }
    })
    .filter((entry): entry is { item: CommandItem; index: number; score: number } => entry !== null)
  const groups: GroupedCommands[] = []
  for (const group of GROUP_ORDER) {
    const entries = scored.filter((entry) => entry.item.group === group)
    if (entries.length === 0) continue
    entries.sort((a, b) => (b.score - a.score) || (a.index - b.index))
    groups.push({ group, items: entries.map((entry) => entry.item), score: entries[0].score })
  }
  groups.sort((a, b) => b.score - a.score)
  return groups
}
