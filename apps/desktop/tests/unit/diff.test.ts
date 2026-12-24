import { describe, expect, it } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { parseUnifiedPatch, parseUnifiedPatchDetailed } from '../../src/renderer/src/lib/diff/parsePatch'
import { parseAndHighlight } from '../../src/renderer/src/lib/diff/parseAndHighlight'
import { wordDiff } from '../../src/renderer/src/lib/diff/wordDiff'
import { buildLargePatch } from '../../scripts/mock-core/fixture.mjs'

const fixture = JSON.parse(readFileSync(join(process.cwd(), 'tests/fixtures/core-real.json'), 'utf8'))
const nuxtPatch = fixture.workspaces['143d44c22c2d'].patches['working|web-table-ssr|nuxt.config.ts'] as string
const appConfigPatch = fixture.workspaces['693e009474e7'].patches['working|web-table-ssr|src/config/base/appConfig.ts'] as string

describe('parseUnifiedPatch', () => {
  it('parses the real nuxt.config.ts patch with three hunks and omitted counts', () => {
    const parsed = parseUnifiedPatch(nuxtPatch)
    expect(parsed.hunkRows).toHaveLength(3)
    expect(parsed.additions).toBe(8)
    expect(parsed.deletions).toBe(1)
    expect(parsed.omitted).toBe(361)
    expect(parsed.oldBlob).toBe('e88b76e111')
    expect(parsed.newBlob).toBe('e461ede771')
    const omits = parsed.rows.filter((row) => row.type === 'omit')
    expect(omits.map((row) => (row.type === 'omit' ? row.count : 0))).toEqual([27, 334])
    const firstOmit = omits[0]
    expect(firstOmit.type === 'omit' && firstOmit.oldRange).toBe('6-32')
  })

  it('keeps removed and added lines with original line numbers', () => {
    const parsed = parseUnifiedPatch(appConfigPatch)
    const codeRows = parsed.rows.filter((row) => row.type === 'code')
    const removed = codeRows.filter((row) => row.type === 'code' && row.left.kind === 'del')
    const added = codeRows.filter((row) => row.type === 'code' && row.right.kind === 'add')
    expect(removed.map((row) => (row.type === 'code' ? row.left.lineNo : 0))).toEqual([5, 6, 7, 8, 10])
    expect(added.map((row) => (row.type === 'code' ? row.right.lineNo : 0))).toEqual([6, 7])
    expect(parsed.additions).toBe(2)
    expect(parsed.deletions).toBe(5)
    expect(parsed.oldPath).toBe('src/config/base/appConfig.ts')
  })

  it('handles pure additions, pure deletions and new files', () => {
    const insertion = 'diff --git a/a.txt b/a.txt\n--- a/a.txt\n+++ b/a.txt\n@@ -3,0 +4,2 @@\n+one\n+two\n'
    const inserted = parseUnifiedPatch(insertion)
    expect(inserted.additions).toBe(2)
    expect(inserted.deletions).toBe(0)
    expect(inserted.omitted).toBe(3)
    const deletion = 'diff --git a/a.txt b/a.txt\n--- a/a.txt\n+++ b/a.txt\n@@ -1,2 +0,0 @@\n-one\n-two\n'
    const deleted = parseUnifiedPatch(deletion)
    expect(deleted.deletions).toBe(2)
    expect(deleted.isDeletedFile).toBe(false)
    const newFile = 'diff --git a/new.ts b/new.ts\nnew file mode 100644\nindex 0000000000..1234567890\n--- /dev/null\n+++ b/new.ts\n@@ -0,0 +1,2 @@\n+const a = 1\n+const b = 2\n'
    const created = parseUnifiedPatch(newFile)
    expect(created.isNewFile).toBe(true)
    expect(created.oldBlob).toBeNull()
    expect(created.newBlob).toBe('1234567890')
    expect(created.additions).toBe(2)
    expect(created.rows.filter((row) => row.type === 'code')).toHaveLength(2)
  })

  it('returns an empty result for empty or header-only patches', () => {
    expect(parseUnifiedPatch('').rows).toEqual([])
    expect(parseUnifiedPatch('diff --git a/a b/a\n--- a/a\n+++ b/a\n').hunkRows).toEqual([])
  })

  it('parses the synthetic 13k-line patch without dropping paired rows', () => {
    const patch = buildLargePatch('src/services/cloud-browser/session-manager.ts')
    const start = performance.now()
    const parsed = parseUnifiedPatch(patch)
    const elapsed = performance.now() - start
    expect(parsed.hunkRows).toHaveLength(1)
    expect(parsed.additions).toBe(6670)
    expect(parsed.deletions).toBe(6670)
    expect(parsed.rows.filter((row) => row.type === 'code')).toHaveLength(6670)
    expect(elapsed).toBeLessThan(600)
  })

  it('highlights TypeScript tokens and attaches them to code rows', () => {
    const result = parseAndHighlight(appConfigPatch, 'javascript')
    const code = result.parsed.rows.find((row) => row.type === 'code' && row.changed && row.left.kind === 'del')
    expect(code && code.type === 'code' ? code.left.tokens?.some((span) => span.cls === 'tk-s') : false).toBe(true)
    const plain = parseAndHighlight(appConfigPatch, 'plain')
    const plainCode = plain.parsed.rows.find((row) => row.type === 'code')
    expect(plainCode && plainCode.type === 'code' ? plainCode.left.tokens : null).toBeNull()
    const detailed = parseUnifiedPatchDetailed(appConfigPatch)
    expect(detailed.parsed.rows.length).toBeGreaterThan(0)
  })


  it('preserves carriage returns inside patch content lines', () => {
    const patch = 'diff --git a/a.txt b/a.txt\nindex 1111111..2222222 100644\n--- a/a.txt\n+++ b/a.txt\n@@ -1 +1 @@\n-old\r\n+new\r\n'
    const parsed = parseUnifiedPatch(patch)
    const code = parsed.rows.filter((row) => row.type === 'code')
    expect(code).toHaveLength(1)
    expect(code[0].type === 'code' && code[0].left.text).toBe('old\r')
    expect(code[0].type === 'code' && code[0].right.text).toBe('new\r')
  })

  it('parses both diff --git sections of a type change', () => {
    const patch = [
      'diff --git a/thing.txt b/thing.txt',
      'deleted file mode 100644',
      'index 1111111..0000000',
      '--- a/thing.txt',
      '+++ /dev/null',
      '@@ -1 +0,0 @@',
      '-data',
      'diff --git a/thing.txt b/thing.txt',
      'new file mode 120000',
      'index 0000000..2222222',
      '--- /dev/null',
      '+++ b/thing.txt',
      '@@ -0,0 +1 @@',
      '+base.txt',
      '\\ No newline at end of file',
      ''
    ].join('\n')
    const parsed = parseUnifiedPatch(patch)
    expect(parsed.hunkRows).toHaveLength(2)
    expect(parsed.deletions).toBe(1)
    expect(parsed.additions).toBe(1)
    const texts = parsed.rows.filter((row) => row.type === 'code').flatMap((row) => row.type === 'code' ? [row.left.text, row.right.text] : [])
    expect(texts).toContain('data')
    expect(texts).toContain('base.txt')
  })

  it('parses combined diff hunks during conflicts', () => {
    const patch = [
      'diff --cc conf.txt',
      'index aaa,bbb..0000000',
      '--- a/conf.txt',
      '+++ b/conf.txt',
      '@@@ -1,2 -1,2 +1,6 @@@',
      '  1',
      '++<<<<<<< HEAD',
      ' +FEATURE',
      '++=======',
      '+ MAIN',
      '++>>>>>>> main',
      ''
    ].join('\n')
    const parsed = parseUnifiedPatch(patch)
    expect(parsed.hunkRows).toHaveLength(1)
    expect(parsed.additions).toBeGreaterThanOrEqual(4)
    const texts = parsed.rows.filter((row) => row.type === 'code').flatMap((row) => row.type === 'code' ? [row.left.text, row.right.text] : [])
    expect(texts).toContain('FEATURE')
    expect(texts).toContain('MAIN')
    expect(texts).toContain('1')
  })

  it('unquotes C-quoted paths in patch headers', () => {
    const patch = [
      'diff --git "a/old\\tname.txt" "b/new\\tname.txt"',
      'similarity index 100%',
      'rename from "old\\tname.txt"',
      'rename to "new\\tname.txt"',
      '--- "a/old\\tname.txt"',
      '+++ "b/new\\tname.txt"',
      ''
    ].join('\n')
    const parsed = parseUnifiedPatch(patch)
    expect(parsed.oldPath).toBe('old\tname.txt')
    expect(parsed.newPath).toBe('new\tname.txt')
  })

  it('computes bounded word-level spans only for differing lines', () => {
    const diff = wordDiff('const value = alpha', 'const value = beta')
    expect(diff.left.length).toBeGreaterThan(0)
    expect(diff.right.length).toBeGreaterThan(0)
    expect(diff.left.every((range) => range.from >= 0 && range.to <= 20)).toBe(true)
    expect(wordDiff('const a = 1', 'const a = 2').right.length).toBeGreaterThan(0)
    expect(wordDiff('same', 'same')).toEqual({ left: [], right: [] })
  })
})
