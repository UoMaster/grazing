import { Menu, app, type MenuItemConstructorOptions } from 'electron'
import type { LanguageCode } from '@shared/types'
import { sendMenuAction } from './ipc'

interface MenuCopy {
  app: string
  about: string
  settings: string
  quitAndStop: string
  quit: string
  hide: string
  hideOthers: string
  showAll: string
  file: string
  newWorkspace: string
  refresh: string
  fetch: string
  closeWindow: string
  edit: string
  undo: string
  redo: string
  cut: string
  copy: string
  paste: string
  selectAll: string
  view: string
  palette: string
  openChanges: string
  toggleSidebar: string
  workspace: string
  openDetail: string
  addProject: string
  attach: string
  removeWorkspace: string
  window: string
  minimize: string
  zoom: string
  front: string
  help: string
  shortcuts: string
}

const COPY: Record<LanguageCode, MenuCopy> = {
  'zh-CN': {
    app: 'Grazing Desktop',
    about: '关于 Grazing Desktop',
    settings: '设置…',
    quitAndStop: '退出并停止 Core…',
    quit: '退出 Grazing Desktop',
    hide: '隐藏 Grazing Desktop',
    hideOthers: '隐藏其他',
    showAll: '全部显示',
    file: '文件',
    newWorkspace: '新建工作区…',
    refresh: '刷新',
    fetch: '获取远端更新',
    closeWindow: '关闭窗口',
    edit: '编辑',
    undo: '撤销',
    redo: '重做',
    cut: '剪切',
    copy: '拷贝',
    paste: '粘贴',
    selectAll: '全选',
    view: '显示',
    palette: '命令面板…',
    openChanges: '打开改动',
    toggleSidebar: '显示 / 隐藏侧边栏',
    workspace: '工作区',
    openDetail: '工作区详情',
    addProject: '添加项目…',
    attach: '附加到 Orca…',
    removeWorkspace: '移除工作区…',
    window: '窗口',
    minimize: '最小化',
    zoom: '缩放',
    front: '前置全部窗口',
    help: '帮助',
    shortcuts: '键盘快捷键'
  },
  en: {
    app: 'Grazing Desktop',
    about: 'About Grazing Desktop',
    settings: 'Settings…',
    quitAndStop: 'Quit and Stop Core…',
    quit: 'Quit Grazing Desktop',
    hide: 'Hide Grazing Desktop',
    hideOthers: 'Hide Others',
    showAll: 'Show All',
    file: 'File',
    newWorkspace: 'New Workspace…',
    refresh: 'Refresh',
    fetch: 'Fetch Remotes',
    closeWindow: 'Close Window',
    edit: 'Edit',
    undo: 'Undo',
    redo: 'Redo',
    cut: 'Cut',
    copy: 'Copy',
    paste: 'Paste',
    selectAll: 'Select All',
    view: 'View',
    palette: 'Command Palette…',
    openChanges: 'Open Changes',
    toggleSidebar: 'Toggle Sidebar',
    workspace: 'Workspace',
    openDetail: 'Workspace Details',
    addProject: 'Add Project…',
    attach: 'Attach to Orca…',
    removeWorkspace: 'Remove Workspace…',
    window: 'Window',
    minimize: 'Minimize',
    zoom: 'Zoom',
    front: 'Bring All to Front',
    help: 'Help',
    shortcuts: 'Keyboard Shortcuts'
  }
}

let currentLanguage: LanguageCode = 'zh-CN'

export function menuLanguage(): LanguageCode {
  return currentLanguage
}

function action(label: string, id: string, accelerator?: string): MenuItemConstructorOptions {
  return {
    label,
    ...(accelerator ? { accelerator } : {}),
    registerAccelerator: false,
    click: () => sendMenuAction(id)
  }
}

export function installMenu(language: LanguageCode): void {
  currentLanguage = language
  const t = COPY[language]
  const isMac = process.platform === 'darwin'
  const template: MenuItemConstructorOptions[] = []
  if (isMac) {
    template.push({
      label: t.app,
      submenu: [
        { role: 'about', label: t.about },
        action(t.settings, 'settings.open', 'Command+,'),
        { type: 'separator' },
        { role: 'services', label: 'Services' },
        { type: 'separator' },
        { role: 'hide', label: t.hide },
        { role: 'hideOthers', label: t.hideOthers },
        { role: 'unhide', label: t.showAll },
        { type: 'separator' },
        action(t.quitAndStop, 'app.quitAndStopCore'),
        { role: 'quit', label: t.quit }
      ]
    })
  }
  template.push({
    label: t.file,
    submenu: [
      action(t.newWorkspace, 'workspace.new', 'Command+N'),
      action(t.refresh, 'view.refresh', 'Command+R'),
      action(t.fetch, 'workspace.fetch', 'Shift+Command+R'),
      { type: 'separator' },
      { role: 'close', label: t.closeWindow }
    ]
  })
  template.push({
    label: t.edit,
    submenu: [
      { role: 'undo', label: t.undo },
      { role: 'redo', label: t.redo },
      { type: 'separator' },
      { role: 'cut', label: t.cut },
      { role: 'copy', label: t.copy },
      { role: 'paste', label: t.paste },
      { role: 'selectAll', label: t.selectAll }
    ]
  })
  template.push({
    label: t.view,
    submenu: [
      action(t.palette, 'palette.toggle', 'Command+K'),
      action(t.openChanges, 'diff.open', 'Command+D'),
      action(t.toggleSidebar, 'sidebar.toggle', 'Command+\\'),
      { type: 'separator' },
      action(t.settings, 'settings.open', 'Command+,'),
      { type: 'separator' },
      { role: 'togglefullscreen' }
    ]
  })
  template.push({
    label: t.workspace,
    submenu: [
      action(t.openDetail, 'workspace.openDetail'),
      action(t.openChanges, 'diff.open', 'Command+D'),
      action(t.fetch, 'workspace.fetch', 'Shift+Command+R'),
      { type: 'separator' },
      action(t.attach, 'workspace.attach'),
      action(t.addProject, 'workspace.addProject'),
      { type: 'separator' },
      action(t.removeWorkspace, 'workspace.remove')
    ]
  })
  template.push({
    label: t.window,
    submenu: [
      { role: 'minimize', label: t.minimize },
      { role: 'zoom', label: t.zoom },
      ...(isMac ? [{ type: 'separator' as const }, { role: 'front' as const, label: t.front }] : [])
    ]
  })
  template.push({
    label: t.help,
    submenu: [action(t.shortcuts, 'shortcuts.open')]
  })
  const menu = Menu.buildFromTemplate(template)
  Menu.setApplicationMenu(menu)
}

export function setMenuLanguage(language: LanguageCode): void {
  if (language === currentLanguage) return
  installMenu(language)
}

export function appDisplayName(): string {
  return app.name
}
