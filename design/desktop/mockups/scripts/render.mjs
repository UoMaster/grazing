import { spawn } from 'node:child_process'
import { mkdtempSync, readdirSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import net from 'node:net'

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..')
const chromePath = process.env.CHROME_PATH || '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'
const width = 1512
const height = 982
const scale = 2

const sleep = (ms) => new Promise((r) => setTimeout(r, ms))

const freePort = () =>
  new Promise((res, rej) => {
    const srv = net.createServer()
    srv.listen(0, '127.0.0.1', () => {
      const port = srv.address().port
      srv.close(() => res(port))
    })
    srv.on('error', rej)
  })

const waitFor = async (url, deadline = 15000) => {
  const start = Date.now()
  while (Date.now() - start < deadline) {
    try {
      const res = await fetch(url)
      if (res.ok) return res
    } catch {}
    await sleep(100)
  }
  throw new Error(`timeout waiting for ${url}`)
}

const connect = (wsUrl) =>
  new Promise((res, rej) => {
    const ws = new WebSocket(wsUrl)
    let id = 0
    const pending = new Map()
    const listeners = new Map()
    ws.addEventListener('open', () => {
      res({
        send(method, params = {}) {
          return new Promise((resolve, reject) => {
            const msgId = ++id
            pending.set(msgId, { resolve, reject })
            ws.send(JSON.stringify({ id: msgId, method, params }))
          })
        },
        once(method) {
          return new Promise((resolve) => {
            const arr = listeners.get(method) || []
            arr.push(resolve)
            listeners.set(method, arr)
          })
        },
        close() {
          ws.close()
        },
      })
    })
    ws.addEventListener('error', (e) => rej(e))
    ws.addEventListener('message', (ev) => {
      const msg = JSON.parse(ev.data)
      if (msg.id && pending.has(msg.id)) {
        const { resolve, reject } = pending.get(msg.id)
        pending.delete(msg.id)
        if (msg.error) reject(new Error(`${msg.error.message} (${msg.error.code})`))
        else resolve(msg.result)
        return
      }
      if (msg.method && listeners.has(msg.method)) {
        const arr = listeners.get(msg.method)
        listeners.delete(msg.method)
        for (const fn of arr) fn(msg.params)
      }
    })
  })

const namesArg = process.argv.slice(2).filter((a) => !a.startsWith('--'))
const all = readdirSync(join(root, 'screens')).filter((f) => f.endsWith('.html')).map((f) => f.replace(/\.html$/, ''))
const names = namesArg.length ? namesArg : all

const port = await freePort()
const profile = mkdtempSync(join(tmpdir(), 'grazing-design-'))
const chrome = spawn(
  chromePath,
  [
    '--headless=new',
    '--disable-gpu',
    '--hide-scrollbars',
    '--mute-audio',
    `--remote-debugging-port=${port}`,
    `--user-data-dir=${profile}`,
    '--no-first-run',
    '--no-default-browser-check',
    '--disable-extensions',
    '--disable-background-networking',
    '--force-color-profile=srgb',
    '--allow-file-access-from-files',
    'about:blank',
  ],
  { stdio: 'ignore' },
)

let failed = false

try {
  await waitFor(`http://127.0.0.1:${port}/json/version`)
  const created = await (await fetch(`http://127.0.0.1:${port}/json/new?about:blank`, { method: 'PUT' })).json()
  const client = await connect(created.webSocketDebuggerUrl)
  await client.send('Page.enable')
  await client.send('Runtime.enable')
  await client.send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: scale, mobile: false })

  for (const name of names) {
    const url = pathToFileURL(join(root, 'screens', `${name}.html`)).href
    const loaded = client.once('Page.loadEventFired')
    await client.send('Page.navigate', { url })
    await loaded
    await client.send('Runtime.evaluate', {
      expression: 'document.fonts.ready.then(() => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(() => setTimeout(r, 80)))))',
      awaitPromise: true,
    })
    const diag = await client.send('Runtime.evaluate', {
      returnByValue: true,
      expression: `(() => {
        const vw = innerWidth, vh = innerHeight;
        const all = [...document.querySelectorAll('body *')];
        const overflow = [];
        for (const el of all) {
          const cs = getComputedStyle(el);
          if (cs.display === 'none' || cs.visibility === 'hidden') continue;
          const r = el.getBoundingClientRect();
          if (r.width === 0 || r.height === 0) continue;
          if (r.right > vw + 0.6 || r.bottom > vh + 0.6 || r.left < -0.6 || r.top < -0.6) {
            if (el.closest('.allow-overflow')) continue;
            let clipped = false;
            for (let p = el.parentElement; p && p !== document.body; p = p.parentElement) {
              const ps = getComputedStyle(p);
              if (ps.overflowX !== 'visible' || ps.overflowY !== 'visible') { clipped = true; break; }
            }
            if (clipped) continue;
            overflow.push({ tag: el.tagName.toLowerCase(), cls: (el.className && el.className.baseVal !== undefined ? el.className.baseVal : el.className) || '', text: (el.textContent || '').trim().slice(0, 36), rect: [Math.round(r.left), Math.round(r.top), Math.round(r.right), Math.round(r.bottom)] });
          }
        }
        const clipped = [];
        for (const el of all) {
          const cs = getComputedStyle(el);
          if (cs.display === 'none') continue;
          if (el.children.length > 0) continue;
          if (cs.textOverflow !== 'ellipsis' && cs.overflow !== 'visible' && el.scrollWidth > el.clientWidth + 1 && el.clientWidth > 0) {
            clipped.push({ cls: el.className || '', text: (el.textContent || '').trim().slice(0, 36), sw: el.scrollWidth, cw: el.clientWidth });
          }
        }
        const fonts = [...new Set(all.slice(0, 120).map(el => getComputedStyle(el).fontFamily.split(',')[0]))];
        return { vw, vh, docW: document.documentElement.scrollWidth, docH: document.documentElement.scrollHeight, bodyW: document.body.scrollWidth, bodyH: document.body.scrollHeight, overflow: overflow.slice(0, 12), overflowCount: overflow.length, clipped: clipped.slice(0, 10), fonts };
      })()`,
    })
    const shot = await client.send('Page.captureScreenshot', {
      format: 'png',
      fromSurface: true,
      captureBeyondViewport: false,
      clip: { x: 0, y: 0, width, height, scale: 1 },
    })
    const out = join(root, '..', 'screens', `${name}.png`)
    writeFileSync(out, Buffer.from(shot.data, 'base64'))
    const d = diag.result.value
    const ok = d.docW <= width && d.docH <= height && d.overflowCount === 0
    if (!ok) failed = true
    console.log(`${ok ? 'OK ' : 'WARN'} ${name} -> ${out}`)
    console.log(`   viewport ${d.vw}x${d.vh} doc ${d.docW}x${d.docH} overflow=${d.overflowCount} ${d.overflow.length ? JSON.stringify(d.overflow) : ''}`)
    if (d.clipped.length) console.log(`   clipped: ${JSON.stringify(d.clipped)}`)
  }
  client.close()
} catch (err) {
  failed = true
  console.error(err)
} finally {
  chrome.kill('SIGKILL')
  await sleep(200)
  try {
    rmSync(profile, { recursive: true, force: true })
  } catch {}
}
process.exit(failed ? 1 : 0)
