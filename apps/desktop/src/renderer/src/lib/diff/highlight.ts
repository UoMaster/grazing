import { parser as jsParser } from '@lezer/javascript'
import { parser as jsonParser } from '@lezer/json'
import { parser as cssParser } from '@lezer/css'
import { parser as pythonParser } from '@lezer/python'
import { parser as rustParser } from '@lezer/rust'
import { parser as htmlParser } from '@lezer/html'
import { parser as markdownParser } from '@lezer/markdown'
import { parser as xmlParser } from '@lezer/xml'
import { parser as yamlParser } from '@lezer/yaml'
import { highlightTree, tagHighlighter, tags } from '@lezer/highlight'
import type { Parser } from '@lezer/common'
import type { LanguageId } from '../languages'
import type { TokenClass, TokenSpan } from './types'

const highlighter = tagHighlighter([
  { tag: [tags.keyword, tags.controlKeyword, tags.operatorKeyword, tags.definitionKeyword, tags.moduleKeyword, tags.modifier], class: 'tk-k' },
  { tag: [tags.string, tags.special(tags.string), tags.regexp, tags.escape, tags.character, tags.docString, tags.attributeValue], class: 'tk-s' },
  { tag: [tags.function(tags.variableName), tags.function(tags.propertyName), tags.definition(tags.function(tags.variableName)), tags.labelName], class: 'tk-f' },
  { tag: [tags.typeName, tags.className, tags.namespace, tags.standard(tags.typeName)], class: 'tk-t' },
  { tag: [tags.comment, tags.lineComment, tags.blockComment, tags.docComment], class: 'tk-c' },
  { tag: [tags.number, tags.integer, tags.float, tags.bool, tags.atom, tags.null, tags.literal, tags.unit], class: 'tk-n' },
  { tag: [tags.meta, tags.annotation, tags.processingInstruction, tags.documentMeta], class: 'tk-o' },
  { tag: [tags.operator, tags.punctuation, tags.bracket, tags.separator, tags.angleBracket], class: 'tk-p' }
])

const TS_PARSER = jsParser.configure({ dialect: 'ts jsx' })

const PARSERS: Record<Exclude<LanguageId, 'plain'>, Parser> = {
  javascript: TS_PARSER,
  json: jsonParser,
  css: cssParser,
  python: pythonParser,
  rust: rustParser,
  html: htmlParser,
  markdown: markdownParser,
  xml: xmlParser,
  yaml: yamlParser
}

const CLASS_SET = new Set<TokenClass>(['tk-k', 'tk-s', 'tk-f', 'tk-t', 'tk-c', 'tk-n', 'tk-p', 'tk-o'])

function pickClass(classes: string): TokenClass | null {
  for (const part of classes.split(' ')) {
    if (CLASS_SET.has(part as TokenClass)) return part as TokenClass
  }
  return null
}

function highlightText(text: string, parser: Parser, lineCount: number): TokenSpan[][] | null {
  if (text.length === 0) return Array.from({ length: lineCount }, () => [])
  const tree = parser.parse(text)
  const ranges: { from: number; to: number; cls: TokenClass }[] = []
  highlightTree(tree, highlighter, (from, to, classes) => {
    const cls = pickClass(classes)
    if (cls) ranges.push({ from, to, cls })
  })
  const lineStarts: number[] = [0]
  for (let i = 0; i < text.length; i += 1) {
    if (text.charCodeAt(i) === 10) lineStarts.push(i + 1)
  }
  const result: TokenSpan[][] = []
  let rangeIndex = 0
  for (let line = 0; line < lineStarts.length; line += 1) {
    const start = lineStarts[line]
    const end = line + 1 < lineStarts.length ? lineStarts[line + 1] - 1 : text.length
    while (rangeIndex < ranges.length && ranges[rangeIndex].to <= start) rangeIndex += 1
    const spans: TokenSpan[] = []
    let cursor = rangeIndex
    while (cursor < ranges.length && ranges[cursor].from < end) {
      const range = ranges[cursor]
      const from = Math.max(range.from, start) - start
      const to = Math.min(range.to, end) - start
      if (to > from) {
        const last = spans[spans.length - 1]
        if (last && last.cls === range.cls && last.to === from) last.to = to
        else spans.push({ from, to, cls: range.cls })
      }
      if (range.to > end) break
      cursor += 1
    }
    result.push(spans)
  }
  return result
}

export function highlightSideLines(lines: string[], language: LanguageId): TokenSpan[][] | null {
  if (language === 'plain') return null
  const parser = PARSERS[language]
  if (!parser) return null
  const text = lines.join('\n')
  return highlightText(text, parser, lines.length)
}
