// T173 real run: drives the Scheduled screen in headless Chrome through the DevTools protocol (no Playwright on the machine).
// Usage: node T173_drive.mjs <devtools port> <app url with #token> <screenshot dir> <width>. It never prints the token.
import { writeFileSync } from 'node:fs'

const [port, url, dir, widthText] = process.argv.slice(2)
const width = Number(widthText)
const sleep = (ms) => new Promise((r) => setTimeout(r, ms))

const targets = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json()
const page = targets.find((t) => t.type === 'page')
const ws = new WebSocket(page.webSocketDebuggerUrl)
await new Promise((r) => ws.addEventListener('open', r, { once: true }))
let seq = 0
const waiting = new Map()
ws.addEventListener('message', (e) => {
  const msg = JSON.parse(e.data)
  if (msg.id && waiting.has(msg.id)) {
    waiting.get(msg.id)(msg)
    waiting.delete(msg.id)
  }
})
const send = (method, params = {}) =>
  new Promise((resolve, reject) => {
    const id = ++seq
    waiting.set(id, (msg) => (msg.error ? reject(new Error(`${method}: ${msg.error.message}`)) : resolve(msg.result)))
    ws.send(JSON.stringify({ id, method, params }))
  })
const evaluate = async (expression) => {
  const r = await send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true })
  if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text)
  return r.result.value
}
/** Wait until a page expression is truthy. */
async function until(expression, what) {
  for (let i = 0; i < 60; i++) {
    if (await evaluate(expression)) return
    await sleep(100)
  }
  throw new Error(`timed out waiting for: ${what}`)
}
const log = []
const note = (line) => {
  log.push(line)
  console.log(line)
}
async function shoot(name) {
  const { cssContentSize } = await send('Page.getLayoutMetrics')
  const height = Math.max(800, Math.ceil(cssContentSize.height))
  await send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: width < 500 })
  await sleep(200)
  const { data } = await send('Page.captureScreenshot', { format: 'png' })
  writeFileSync(`${dir}/${name}-${width}.png`, Buffer.from(data, 'base64'))
  const scroll = await evaluate('document.documentElement.scrollWidth > document.documentElement.clientWidth')
  note(`shot ${name}-${width}.png (sideways scroll: ${scroll})`)
}

/** B-d: the buttons, radios (with their label) and fields of the Jobs screen under 44 px high or wide at this width. */
const small = () =>
  evaluate(`[...document.querySelectorAll('main.jobs :is(button, select, input:not([type=radio]), textarea, label:has(input[type=radio]))')]
    .map((el) => [el.getAttribute('aria-label') ?? el.textContent.trim().slice(0, 30) ?? el.tagName, el.getBoundingClientRect()])
    .filter(([, r]) => r.width > 0 && (r.height < 44 || r.width < 44)).map(([n, r]) => n + ' ' + Math.round(r.width) + 'x' + Math.round(r.height)).join('; ') || 'none'`)
// helpers that run in the page: click a button by its accessible text or label, set a React field
await send('Page.enable')
await send('Runtime.enable')
await send('Emulation.setDeviceMetricsOverride', { width, height: 900, deviceScaleFactor: 1, mobile: width < 500 })
await send('Page.navigate', { url })
await until(`document.readyState === 'complete' && !!document.querySelector('nav, .rail, button')`, 'the app')
const helpers = `
  window.__btn = (name) => [...document.querySelectorAll('button, a')].find((b) => (b.getAttribute('aria-label') ?? b.textContent.trim()) === name);
  window.__click = (name) => { const b = window.__btn(name); if (!b) throw new Error('no button ' + name); b.click(); return true };
  window.__field = (label) => { const l = [...document.querySelectorAll('label')].find((x) => x.textContent.trim() === label); return l && document.getElementById(l.htmlFor) };
  window.__set = (label, value) => {
    const el = window.__field(label); if (!el) throw new Error('no field ' + label);
    const proto = el.tagName === 'SELECT' ? HTMLSelectElement.prototype : el.tagName === 'TEXTAREA' ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype;
    Object.getOwnPropertyDescriptor(proto, 'value').set.call(el, value);
    el.dispatchEvent(new Event(el.tagName === 'SELECT' ? 'change' : 'input', { bubbles: true })); return true };
  window.__radio = (text) => { const l = [...document.querySelectorAll('label')].find((x) => x.textContent.trim().startsWith(text)); l.querySelector('input').click(); return true };
  true`
await evaluate(helpers)
await evaluate(`__click('Scheduled')`)
await until(`!!__btn('New job')`, 'New job')
await shoot('empty')

await evaluate(`__click('New job')`)
await until(`!!document.querySelector('form.job-editor')`, 'the form')
await evaluate(`__set('Name', 'Morning check')`)
await evaluate(`__radio('Ask Claude')`)
await until(`__field('Repo').options.length > 1`, 'repos')
await evaluate(`__set('Repo', __field('Repo').options[1].value)`)
await evaluate(`__set('Prompt', 'Summarise yesterday\\'s sessions')`)
await evaluate(`__radio('Daily at')`)
await evaluate(`__set('Time', '08:00')`)
await until(`!!document.querySelector('.job-next li')`, 'next runs')
note(`next runs: ${await evaluate(`[...document.querySelectorAll('.job-next li')].map((l) => l.textContent).join(' | ')`)}`)
await shoot('form')
note(`under 44px in the form: ${await small()}`)

await evaluate(`__radio('Custom')`)
await evaluate(`__set('Calendar', 'every blue moon')`)
await until(`!!document.querySelector('.job-editor .field-error')`, 'the calendar error')
note(`custom refused: ${await evaluate(`document.querySelector('.job-editor .field-error').textContent`)}`)
await shoot('form-bad')
await evaluate(`__radio('Daily at')`)
await until(`!document.querySelector('.job-editor .field-error')`, 'the error to go')

await evaluate(`__click('Save job')`)
await until(`!!__btn('Edit: Morning check')`, 'the saved job')
note(`focus after save: ${await evaluate(`document.activeElement.getAttribute('aria-label')`)}`)
await shoot('list')
note(`under 44px in the list: ${await small()}`)

await evaluate(`__click('Output: Morning check')`)
await until(`!!document.querySelector('.job-output pre')`, 'output')
note(`output: ${await evaluate(`document.querySelector('.job-output').textContent`)}`)
await shoot('output')

await evaluate(`__click('Pause: Morning check')`)
await until(`!!__btn('Resume: Morning check')`, 'paused')
note(`after pause: focus ${await evaluate(`document.activeElement.getAttribute('aria-label')`)}; status ${await evaluate(`document.querySelector('main.jobs [role=status]')?.textContent`)}`)
await shoot('paused')

await evaluate(`__click('Run now: Morning check')`)
await until(`/started/.test(document.querySelector('main.jobs [role=status]')?.textContent ?? '')`, 'started')
note(`after run now: ${await evaluate(`document.querySelector('main.jobs [role=status]').textContent`)}`)

await evaluate(`__click('Delete: Morning check')`)
await until(`!!__btn('Keep it')`, 'the confirm')
await shoot('confirm')
await evaluate(`__click('Delete job')`)
await until(`![...document.querySelectorAll('main.jobs h3')].some((h) => h.textContent === 'Morning check')`, 'deleted')
note(`after delete: focus ${await evaluate(`document.activeElement.textContent.trim().slice(0, 40)`)}; status ${await evaluate(`document.querySelector('main.jobs [role=status]')?.textContent`)}`)
await shoot('deleted')
ws.close()
