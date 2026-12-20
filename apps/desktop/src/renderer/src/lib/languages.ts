export type LanguageId = 'javascript' | 'json' | 'css' | 'python' | 'rust' | 'html' | 'markdown' | 'xml' | 'yaml' | 'plain'

export interface LanguageInfo {
  id: LanguageId
  label: string
}

const EXTENSION_MAP: Record<string, LanguageInfo> = {
  ts: { id: 'javascript', label: 'TypeScript' },
  mts: { id: 'javascript', label: 'TypeScript' },
  cts: { id: 'javascript', label: 'TypeScript' },
  tsx: { id: 'javascript', label: 'TSX' },
  js: { id: 'javascript', label: 'JavaScript' },
  mjs: { id: 'javascript', label: 'JavaScript' },
  cjs: { id: 'javascript', label: 'JavaScript' },
  jsx: { id: 'javascript', label: 'JSX' },
  json: { id: 'json', label: 'JSON' },
  jsonc: { id: 'json', label: 'JSON' },
  css: { id: 'css', label: 'CSS' },
  scss: { id: 'css', label: 'SCSS' },
  less: { id: 'css', label: 'Less' },
  py: { id: 'python', label: 'Python' },
  rs: { id: 'rust', label: 'Rust' },
  html: { id: 'html', label: 'HTML' },
  htm: { id: 'html', label: 'HTML' },
  md: { id: 'markdown', label: 'Markdown' },
  mdx: { id: 'markdown', label: 'MDX' },
  xml: { id: 'xml', label: 'XML' },
  svg: { id: 'xml', label: 'SVG' },
  yml: { id: 'yaml', label: 'YAML' },
  yaml: { id: 'yaml', label: 'YAML' }
}

const PLAIN: LanguageInfo = { id: 'plain', label: 'Text' }

export function languageFromPath(path: string): LanguageInfo {
  const name = path.slice(path.lastIndexOf('/') + 1)
  const dot = name.lastIndexOf('.')
  if (dot <= 0) return PLAIN
  const ext = name.slice(dot + 1).toLowerCase()
  return EXTENSION_MAP[ext] ?? PLAIN
}
