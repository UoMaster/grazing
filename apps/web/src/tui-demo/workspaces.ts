import type { LogLine, Project, Workspace } from './types';

const project = (overrides: Partial<Project> & Pick<Project, 'name'>): Project => ({
  branch: 'checkout',
  base: 'main',
  dirty: 0,
  staged: 0,
  unstaged: 0,
  untracked: 0,
  ahead: 0,
  behind: 0,
  unpushed: 0,
  conflicts: 0,
  last: null,
  present: true,
  ...overrides
});

export function initialWorkspaces(): Workspace[] {
  return [
    {
      id: 'ws-checkout',
      group: 'apps',
      name: 'checkout',
      reference: 'apps/checkout',
      branch: 'checkout',
      intent: 'add passkey login',
      source: '~/Code/apps',
      path: '~/.grazing/workspace/apps/checkout',
      agents: true,
      pulls: [
        { project: 'api', number: 41, url: 'https://github.com/acme/api/pull/41', checks: 'passing', merge: 'clean', ready: true },
        { project: 'web', number: 42, url: 'https://github.com/acme/web/pull/42', checks: 'pending', merge: 'unstable', ready: false },
        { project: 'docs', number: 43, url: 'https://github.com/acme/docs/pull/43', checks: 'failing', merge: 'blocked', ready: false }
      ],
      projects: [
        project({
          name: 'api',
          ahead: 3,
          behind: 1,
          unpushed: 2,
          last: { hash: '8f3a1c2', subject: 'wire passkey routes', when: '12m' }
        }),
        project({
          name: 'web',
          base: 'dev',
          dirty: 3,
          staged: 1,
          unstaged: 1,
          untracked: 1,
          ahead: 1,
          unpushed: 1,
          conflicts: 1,
          last: { hash: 'c41d98e', subject: 'drop legacy session', when: '4m' }
        }),
        project({
          name: 'db',
          last: { hash: 'a90b311', subject: 'add passkey index', when: '1h' }
        }),
        project({
          name: 'worker',
          last: { hash: 'db2a11f', subject: 'add passkey worker', when: '45m' }
        }),
        project({
          name: 'docs',
          dirty: 1,
          unstaged: 1,
          last: { hash: '3a9f0d1', subject: 'document passkey flow', when: '2h' }
        })
      ]
    },
    {
      id: 'ws-hotfix',
      group: 'apps',
      name: 'hotfix',
      reference: 'apps/hotfix',
      branch: 'hotfix-auth',
      source: '~/Code/apps',
      path: '~/.grazing/workspace/apps/hotfix',
      agents: true,
      pulls: [
        { project: 'api', number: 44, url: 'https://github.com/acme/api/pull/44', checks: 'passing', merge: 'clean', ready: true },
        { project: 'web', number: 45, url: 'https://github.com/acme/web/pull/45', checks: 'passing', merge: 'clean', ready: true }
      ],
      projects: [
        project({
          name: 'api',
          branch: 'hotfix-auth',
          ahead: 2,
          last: { hash: '7d2f4a1', subject: 'guard token refresh', when: '3h' }
        }),
        project({
          name: 'web',
          branch: 'hotfix-auth',
          dirty: 1,
          unstaged: 1,
          behind: 2,
          last: { hash: '11aa9c0', subject: 'bump auth sdk', when: '5h' }
        }),
        project({
          name: 'db',
          branch: 'hotfix-auth',
          last: { hash: '0a1b2c3', subject: 'pin session migration', when: '6h' }
        })
      ]
    },
    {
      id: 'ws-billing',
      group: 'apps',
      name: 'billing-split',
      reference: 'apps/billing-split',
      branch: 'billing-split',
      intent: 'split invoices from plans',
      source: '~/Code/apps',
      path: '~/.grazing/workspace/apps/billing-split',
      agents: true,
      projects: [
        project({
          name: 'api',
          branch: 'billing-split',
          dirty: 2,
          staged: 1,
          unstaged: 1,
          last: { hash: '45d11a0', subject: 'add invoice model', when: '28m' }
        }),
        project({
          name: 'web',
          branch: 'billing-split',
          base: 'dev',
          ahead: 1,
          unpushed: 1,
          last: { hash: 'e09b7c1', subject: 'invoice list route', when: '26m' }
        }),
        project({
          name: 'db',
          branch: 'billing-split',
          dirty: 1,
          untracked: 1,
          last: { hash: 'c7710aa', subject: 'invoice tables', when: '31m' }
        }),
        project({
          name: 'worker',
          branch: 'billing-split',
          dirty: 2,
          staged: 1,
          unstaged: 1,
          ahead: 1,
          last: { hash: 'f1c2d3e', subject: 'queue invoice runs', when: '24m' }
        })
      ]
    },
    {
      id: 'ws-design',
      group: 'apps',
      name: 'design-system',
      reference: 'apps/design-system',
      branch: 'design-system',
      intent: 'unify auth screens',
      source: '~/Code/apps',
      path: '~/.grazing/workspace/apps/design-system',
      agents: true,
      projects: [
        project({
          name: 'web',
          branch: 'design-system',
          base: 'dev',
          ahead: 3,
          unpushed: 2,
          last: { hash: '55aa0f2', subject: 'add auth screen kit', when: '18m' }
        }),
        project({
          name: 'docs',
          branch: 'design-system',
          last: { hash: '77c1d20', subject: 'document auth patterns', when: '1h' }
        })
      ]
    },
    {
      id: 'ws-vector',
      group: 'labs',
      name: 'vector-search',
      reference: 'labs/vector-search',
      branch: 'vector-search',
      source: '~/Code/labs',
      path: '~/.grazing/workspace/labs/vector-search',
      agents: false,
      projects: [
        project({
          name: 'search',
          branch: 'vector-search',
          ahead: 1,
          last: { hash: '9ab33f0', subject: 'tune hnsw params', when: '20m' }
        }),
        project({
          name: 'worker',
          branch: 'vector-search',
          dirty: 1,
          unstaged: 1,
          behind: 1,
          last: { hash: '0d7e5b2', subject: 'batch embed queue', when: '24m' }
        }),
        project({
          name: 'indexer',
          branch: 'vector-search',
          behind: 2,
          last: { hash: '2c4b8a0', subject: 'stream rebuild jobs', when: '1h' }
        })
      ]
    },
    {
      id: 'ws-infra',
      group: 'labs',
      name: 'infra-cache',
      reference: 'labs/infra-cache',
      branch: 'infra-cache',
      intent: 'move session cache to redis',
      source: '~/Code/labs',
      path: '~/.grazing/workspace/labs/infra-cache',
      agents: false,
      projects: [
        project({
          name: 'db',
          branch: 'infra-cache',
          ahead: 1,
          last: { hash: '8f00a12', subject: 'add session cache table', when: '2h' }
        }),
        project({
          name: 'worker',
          branch: 'infra-cache',
          dirty: 1,
          staged: 1,
          last: { hash: '0e9d1c4', subject: 'cache warmup job', when: '2h' }
        }),
        project({
          name: 'search',
          branch: 'infra-cache',
          last: { hash: '4b7c2e1', subject: 'read sessions from cache', when: '3h' }
        })
      ]
    }
  ];
}

export function initialLines(): LogLine[] {
  return [
    { text: '$ grazing sync --workspace apps/checkout', kind: 'command' },
    { text: 'fetch origin', kind: 'dim' },
    { text: 'api    checkout -> main        up to date', kind: 'output' },
    { text: 'web    checkout -> dev         rebased (2 commits)', kind: 'output' },
    { text: 'db     checkout -> main        up to date', kind: 'output' },
    { text: 'worker checkout -> main        up to date', kind: 'output' },
    { text: 'docs   checkout -> main        up to date', kind: 'output' },
    { text: '✓ sync complete · 5 projects · 2.1s', kind: 'success' }
  ];
}

