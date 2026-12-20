import { spawnSync } from 'node:child_process'

function sleep(ms) {
  return new Promise((resolve) => setTimeout(resolve, ms))
}

function median(values) {
  const sorted = values.filter((value) => typeof value === 'number' && !Number.isNaN(value)).sort((a, b) => a - b)
  if (sorted.length === 0) return null
  const middle = Math.floor(sorted.length / 2)
  return sorted.length % 2 === 1 ? sorted[middle] : (sorted[middle - 1] + sorted[middle]) / 2
}

function parseProcesses() {
  const output = spawnSync('ps', ['-axo', 'pid=,ppid=,rss=,comm='], { encoding: 'utf8' }).stdout
  const processes = []
  for (const line of output.split('\n')) {
    const match = /^\s*(\d+)\s+(\d+)\s+(\d+)\s+(.*)$/.exec(line)
    if (!match) continue
    processes.push({ pid: Number(match[1]), ppid: Number(match[2]), rssKb: Number(match[3]), comm: match[4] })
  }
  return processes
}

function processTree(rootPid) {
  const all = parseProcesses()
  const children = new Map()
  for (const item of all) {
    const list = children.get(item.ppid) ?? []
    list.push(item)
    children.set(item.ppid, list)
  }
  const result = []
  const queue = [rootPid]
  const seen = new Set()
  while (queue.length > 0) {
    const pid = queue.shift()
    if (seen.has(pid)) continue
    seen.add(pid)
    const item = all.find((entry) => entry.pid === pid)
    if (item) result.push(item)
    for (const child of children.get(pid) ?? []) queue.push(child.pid)
  }
  return result
}

export async function sampleMemory(rootPid, samples = 6, intervalMs = 120) {
  const totals = []
  let processes = []
  for (let index = 0; index < samples; index += 1) {
    const tree = processTree(rootPid)
    processes = tree
    totals.push(tree.reduce((sum, item) => sum + item.rssKb, 0))
    if (index < samples - 1) await sleep(intervalMs)
  }
  const medianKb = median(totals) ?? 0
  return {
    totalRssBytes: Math.round(medianKb * 1024),
    totalRssMiB: Math.round(((medianKb * 1024) / (1024 * 1024)) * 10) / 10,
    samplesKiB: totals,
    processCount: processes.length,
    processes: processes.map((item) => ({ pid: item.pid, ppid: item.ppid, rssMiB: Math.round((item.rssKb / 1024) * 10) / 10, comm: item.comm }))
  }
}
