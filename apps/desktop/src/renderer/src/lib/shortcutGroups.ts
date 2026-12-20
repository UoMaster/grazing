export interface ShortcutItem {
  labelKey: string
  keys: string[]
}

export interface ShortcutGroup {
  titleKey: string
  items: ShortcutItem[]
}

export const SHORTCUT_GROUPS: ShortcutGroup[] = [
  {
    titleKey: 'shortcuts.groupGlobal',
    items: [
      { labelKey: 'shortcuts.palette', keys: ['⌘K'] },
      { labelKey: 'shortcuts.newWorkspace', keys: ['⌘N'] },
      { labelKey: 'shortcuts.refresh', keys: ['⌘R'] },
      { labelKey: 'shortcuts.fetch', keys: ['⇧⌘R'] },
      { labelKey: 'shortcuts.openChanges', keys: ['⌘D'] },
      { labelKey: 'shortcuts.focusDiff', keys: ['⇧⌘D'] },
      { labelKey: 'shortcuts.settings', keys: ['⌘,'] },
      { labelKey: 'shortcuts.toggleSidebar', keys: ['⌘\\'] },
      { labelKey: 'shortcuts.switchWorkspace', keys: ['⌘1…9'] },
      { labelKey: 'shortcuts.help', keys: ['?'] },
      { labelKey: 'shortcuts.closeWindow', keys: ['⌘W'] },
      { labelKey: 'shortcuts.quit', keys: ['⌘Q'] },
      { labelKey: 'shortcuts.esc', keys: ['esc'] }
    ]
  },
  {
    titleKey: 'shortcuts.groupLists',
    items: [
      { labelKey: 'shortcuts.move', keys: ['↑', '↓'] },
      { labelKey: 'shortcuts.moveVim', keys: ['j', 'k'] },
      { labelKey: 'shortcuts.homeEnd', keys: ['Home', 'End'] },
      { labelKey: 'shortcuts.open', keys: ['↵'] },
      { labelKey: 'shortcuts.focusFilter', keys: ['/'] }
    ]
  },
  {
    titleKey: 'shortcuts.groupDiff',
    items: [
      { labelKey: 'shortcuts.modeWorking', keys: ['⌥1'] },
      { labelKey: 'shortcuts.modeStaged', keys: ['⌥2'] },
      { labelKey: 'shortcuts.modeBase', keys: ['⌥3'] },
      { labelKey: 'shortcuts.prevHunk', keys: ['⌥↑'] },
      { labelKey: 'shortcuts.nextHunk', keys: ['⌥↓'] },
      { labelKey: 'shortcuts.find', keys: ['⌘F'] },
      { labelKey: 'shortcuts.wrap', keys: ['⌥W'] },
      { labelKey: 'shortcuts.copy', keys: ['⌘C'] }
    ]
  },
  {
    titleKey: 'shortcuts.groupDialogs',
    items: [
      { labelKey: 'shortcuts.wizardNext', keys: ['⌘↩'] },
      { labelKey: 'shortcuts.wizardCancel', keys: ['esc'] }
    ]
  }
]
