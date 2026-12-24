import type { FileEntry, Workspace } from './types';

const untrackedFiles: Record<string, { path: string; additions: number }> = {
  web: { path: 'src/auth/passkey.test.ts', additions: 14 },
  db: { path: 'migrations/0022_invoice_items.sql', additions: 9 }
};

const files = {
  api: [
    { path: 'src/routes/auth.rs', additions: 18, deletions: 6 },
    { path: 'src/models/passkey.rs', additions: 9, deletions: 0 }
  ],
  web: [
    { path: 'src/auth/passkey.ts', additions: 12, deletions: 2 },
    { path: 'src/auth/session.ts', additions: 4, deletions: 3 },
    { path: 'src/auth/webauthn.ts', additions: 2, deletions: 1 }
  ],
  db: [{ path: 'migrations/0021_passkey.sql', additions: 7, deletions: 0 }],
  worker: [{ path: 'src/jobs/auth.ts', additions: 6, deletions: 1 }],
  search: [{ path: 'src/index/vector.rs', additions: 14, deletions: 5 }],
  docs: [{ path: 'docs/auth/passkey.mdx', additions: 8, deletions: 1 }],
  indexer: [{ path: 'src/index/pipeline.rs', additions: 11, deletions: 4 }]
};

export function diffFiles(workspace: Workspace, mode: 'working' | 'staged' | 'base', scope?: string): FileEntry[] {
  const result: FileEntry[] = [];
  for (const item of workspace.projects) {
    if (scope && item.name !== scope) continue;
    const entries = files[item.name as keyof typeof files] ?? [
      { path: `src/${item.name}.ts`, additions: 5, deletions: 2 }
    ];
    if (mode === 'base') {
      const baseCount = Math.min(entries.length, Math.max(item.dirty, (item.ahead ?? 0) > 0 ? 2 : 0));
      for (const entry of entries.slice(0, baseCount)) result.push({ project: item.name, ...entry });
      if (item.untracked > 0) {
        const added = untrackedFiles[item.name] ?? { path: `src/${item.name}.new.ts`, additions: 6 };
        result.push({ project: item.name, path: added.path, additions: added.additions, deletions: 0 });
      }
      continue;
    }
    if (mode === 'staged') {
      if (item.staged > 0) result.push({ project: item.name, ...entries[0] });
      continue;
    }
    const count = Math.min(item.dirty, entries.length);
    for (const entry of entries.slice(0, count)) result.push({ project: item.name, ...entry });
    if (item.untracked > 0) {
      const added = untrackedFiles[item.name] ?? { path: `src/${item.name}.new.ts`, additions: 6 };
      result.push({ project: item.name, path: added.path, additions: added.additions, deletions: 0 });
    }
  }
  return result;
}

export function patchFor(file: FileEntry): string[] {
  const header = [
    `diff --git a/${file.path} b/${file.path}`,
    'index 3f2a1c8..8b41d2e 100644',
    `--- a/${file.path}`,
    `+++ b/${file.path}`
  ];
  if (file.path.endsWith('passkey.ts')) {
    return header.concat([
      '@@ -12,7 +12,17 @@ export async function beginLogin(',
      ' export async function beginLogin(',
      '   userId: string,',
      ' ) {',
      '+  const challenge = await passkey.challenge(userId)',
      '+  const credential = await navigator.credentials.get({',
      '+    publicKey: challenge.options,',
      '+  })',
      '+  if (!credential) {',
      '+    throw new Error("passkey cancelled")',
      '+  }',
      '+  return finishLogin(userId, credential)',
      '-  return verify(userId, await challenge(userId))',
      ' }'
    ]);
  }
  if (file.path.endsWith('passkey.test.ts')) {
    return header.concat([
      '@@ -0,0 +1,6 @@',
      "+import { test } from 'node:test'",
      "+import { beginLogin } from './passkey'",
      '+',
      "+test('passkey login uses a single-use challenge', async () => {",
      '+  await beginLogin("user-1")',
      '+})'
    ]);
  }
  if (file.path.endsWith('session.ts')) {
    return header.concat([
      '@@ -4,9 +4,10 @@',
      ' export function sessionFor(userId: string) {',
      '-  const legacy = readLegacyCookie(userId)',
      '-  return legacy ?? null',
      '+  const credential = readPasskeyCookie(userId)',
      '+  return credential ? refreshSession(credential) : null',
      ' }'
    ]);
  }
  if (file.path.endsWith('webauthn.ts')) {
    return header.concat([
      '@@ -1,4 +1,5 @@',
      "+import { passkey } from './passkey'",
      ' export const webauthn = {',
      '-  enabled: false,',
      '+  enabled: passkey.supported(),',
      ' }'
    ]);
  }
  if (file.path.endsWith('auth.rs')) {
    return header.concat([
      '@@ -24,8 +24,14 @@ pub async fn login(',
      ' pub async fn login(',
      '     user_id: &str,',
      ' ) -> Result<Session> {',
      '+    let challenge = passkey::challenge(user_id).await?;',
      '+    let credential = passkey::verify(&challenge).await?;',
      '+    let session = Session::issue(user_id, credential)?;',
      '-    let session = Session::issue(user_id)?;',
      '     Ok(session)',
      ' }'
    ]);
  }
  if (file.path.endsWith('passkey.rs')) {
    return header.concat([
      '@@ -0,0 +1,14 @@',
      '+use crate::model::Credential;',
      '+',
      '+pub async fn challenge(user_id: &str) -> Result<Challenge> {',
      '+    let options = Challenge::new(user_id)?;',
      '+    store.save(&options).await?;',
      '+    Ok(options)',
      '+}',
      '+',
      '+pub async fn verify(challenge: &Challenge) -> Result<Credential> {',
      '+    let credential = store.take(challenge)?;',
      '+    Credential::validate(credential)',
      '+}'
    ]);
  }
  if (file.path.endsWith('.sql')) {
    return header.concat([
      '@@ -0,0 +1,7 @@',
      '+create table passkeys (',
      '+  id uuid primary key,',
      '+  user_id uuid not null,',
      '+  credential jsonb not null,',
      '+  created_at timestamptz not null default now()',
      '+);',
      '+create index passkeys_user_id on passkeys (user_id);'
    ]);
  }
  if (file.path.endsWith('vector.rs')) {
    return header.concat([
      '@@ -31,9 +31,18 @@ impl Index {',
      ' pub fn search(&self, query: &[f32], limit: usize) -> Vec<Hit> {',
      '-    self.walk(query, limit, 16)',
      '+    let candidates = self.walk(query, limit * 4, 64);',
      '+    candidates',
      '+        .into_iter()',
      '+        .sorted_by(|a, b| b.score.total_cmp(&a.score))',
      '+        .take(limit)',
      '+        .collect()',
      ' }'
    ]);
  }
  return header.concat([
    '@@ -10,6 +10,9 @@',
    ' export async function run() {',
    '-  return legacyPath()',
    '+  const batch = await queue.next()',
    '+  return processBatch(batch)',
    ' }'
  ]);
}

