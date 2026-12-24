import { z } from 'zod'

export const diffModeSchema = z.enum(['working', 'staged', 'base'])
export const languageCodeSchema = z.enum(['en', 'zh-CN'])
export const themeSchema = z.enum(['system', 'light', 'dark'])

const idSchema = z.string().min(1).max(128).regex(/^[A-Za-z0-9_-]+$/)
const nameSchema = z.string().min(1).max(512)
const pathSchema = z.string().min(1).max(4096)
const textSchema = z.string().min(1).max(200000)
const optionalText = z.string().max(4096).optional().nullable()

export const emptyParamsSchema = z.undefined().or(z.null()).optional()

export const methodParamsSchemas = {
  info: emptyParamsSchema,
  snapshot: emptyParamsSchema,
  usage: emptyParamsSchema,
  settings: emptyParamsSchema,
  updateSettings: z.object({ language: languageCodeSchema }),
  workspaceStatus: z.object({ id: idSchema, fetch: z.boolean().optional() }),
  diffFiles: z.object({ id: idSchema, mode: diffModeSchema }),
  diffPatch: z.object({ id: idSchema, project: nameSchema, path: pathSchema, mode: diffModeSchema, oldPath: optionalText }),
  removalPlan: z.object({ id: idSchema }),
  scan: z.object({ directory: pathSchema }),
  branches: z.object({ directory: pathSchema, projects: z.array(nameSchema).min(1).max(200) }),
  suggest: z.object({
    description: z.string().min(1).max(4000),
    projects: z.array(nameSchema).max(200),
    avoid: z.array(z.string().max(512)).max(200)
  }),
  buildPreview: z.object({
    mode: z.enum(['create', 'add']),
    directory: pathSchema,
    workspace: optionalText,
    name: optionalText,
    intent: optionalText,
    projects: z
      .array(z.object({ name: nameSchema, base: nameSchema }))
      .min(1)
      .max(200)
  }),
  agentTools: emptyParamsSchema,
  agentPreview: z.object({ tool: nameSchema, path: pathSchema, name: z.string().max(512) }),
  agentAttach: z.object({ tool: nameSchema, path: pathSchema, name: z.string().min(1).max(512) }),
  agentOpen: z.object({ tool: nameSchema, path: pathSchema }),
  createJob: z.object({
    workspace: z.string().max(512).nullable(),
    title: z.string().min(1).max(512),
    client_id: z.number().int().positive(),
    args: z.array(z.string().min(1).max(4096)).min(1).max(64)
  }),
  jobs: emptyParamsSchema,
  job: z.object({ id: z.string().min(1).max(128) }),
  jobLog: z.object({ id: z.string().min(1).max(128) }),
  cancelJob: z.object({ id: z.string().min(1).max(128) }),
  updateStatus: emptyParamsSchema,
  ensureCore: emptyParamsSchema,
  diagnostics: emptyParamsSchema,
  streamStatus: emptyParamsSchema
} as const

export type MethodName = keyof typeof methodParamsSchemas

export const coreMethodSchema = z.enum(Object.keys(methodParamsSchemas) as [MethodName, ...MethodName[]])
export const callEnvelopeSchema = z.object({
  method: coreMethodSchema,
  params: z.unknown().optional()
})

export const persistedViewSchema = z.discriminatedUnion('kind', [
  z.object({ kind: z.literal('overview') }),
  z.object({
    kind: z.literal('workspace'),
    workspaceId: z.string().min(1).max(128),
    tab: z.enum(['overview', 'changes', 'activity'])
  }),
  z.object({ kind: z.literal('diff'), workspaceId: z.string().min(1).max(128), mode: diffModeSchema }),
  z.object({
    kind: z.literal('settings'),
    section: z.enum(['appearance', 'general', 'language', 'agents', 'shortcuts', 'about'])
  })
])

export const preferencesPatchSchema = z
  .object({
    theme: themeSchema.optional(),
    reduceMotion: z.boolean().optional(),
    restoreWindow: z.boolean().optional(),
    sidebarWidth: z.number().finite().min(200).max(320).optional(),
    sidebarCollapsed: z.boolean().optional(),
    lastView: persistedViewSchema.optional(),
    lastWorkspaceId: z.string().max(128).nullable().optional(),
    recentCommands: z.array(z.string().min(1).max(128)).max(12).optional(),
    lastLanguage: languageCodeSchema.nullable().optional()
  })
  .strip()

export const copyTextSchema = z.string().min(1).max(20000)

export const perfMarkSchema = z.object({
  name: z.string().min(1).max(128),
  data: z.record(z.string(), z.unknown()).optional()
})

export const windowBoundsSchema = z.object({
  x: z.number().finite().optional(),
  y: z.number().finite().optional(),
  width: z.number().finite().min(800).max(8000),
  height: z.number().finite().min(600).max(6000),
  maximized: z.boolean().optional()
})

export const preferencesSchema = z.object({
  version: z.literal(1),
  theme: themeSchema,
  reduceMotion: z.boolean(),
  restoreWindow: z.boolean(),
  sidebarWidth: z.number().min(200).max(320),
  sidebarCollapsed: z.boolean(),
  windowBounds: windowBoundsSchema.nullable(),
  lastView: persistedViewSchema,
  lastWorkspaceId: z.string().max(128).nullable(),
  recentCommands: z.array(z.string().max(128)).max(12),
  lastLanguage: languageCodeSchema.nullable()
})

export function parseMethodParams<M extends MethodName>(method: M, params: unknown): z.infer<(typeof methodParamsSchemas)[M]> {
  const schema = methodParamsSchemas[method] as z.ZodType
  const parsed = schema.safeParse(params)
  if (!parsed.success) {
    const issue = parsed.error.issues[0]
    throw Object.assign(new Error(`参数校验失败：${issue ? `${issue.path.join('.') || 'params'} ${issue.message}` : '无效参数'}`), {
      code: 'invalid_argument'
    })
  }
  return parsed.data as z.infer<(typeof methodParamsSchemas)[M]>
}

export const ipcTextResult = textSchema
