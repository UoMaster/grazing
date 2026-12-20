import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { createMockCore } from './mock-core/server.mjs'

const root = join(fileURLToPath(new URL('.', import.meta.url)), '..')
const args = process.argv.slice(2)
function argValue(name, fallback) {
  const index = args.indexOf(name)
  if (index >= 0 && index + 1 < args.length) return args[index + 1]
  return fallback
}
const port = Number(argValue('--port', '0'))
const registrationPath = argValue('--registration', join(root, 'tests', 'tmp', `mock-service-${process.pid}.json`))
const fixturePath = argValue('--fixture', join(root, 'tests', 'fixtures', 'core-real.json'))
const benchDiff = args.includes('--bench')

const mock = createMockCore({ fixturePath, benchDiff })
const info = await mock.listen(port)
mock.writeRegistration(registrationPath)
console.log(JSON.stringify({ url: info.url, port: info.port, registrationPath, fixturePath, benchDiff }))

const shutdown = async () => {
  await mock.close()
  process.exit(0)
}
process.on('SIGTERM', () => { void shutdown() })
process.on('SIGINT', () => { void shutdown() })
