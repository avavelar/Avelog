import { readFile, writeFile } from 'node:fs/promises'

const [, , action = 'eval', arg = 'document.body.innerText'] = process.argv

const cdpPort = process.env.CDP_PORT || '9222'
const targets = await (await fetch(`http://127.0.0.1:${cdpPort}/json/list`)).json()
const target = targets.find((item) => item.type === 'page')
if (!target) throw new Error('Nenhuma página encontrada no Electron.')

const ws = new WebSocket(target.webSocketDebuggerUrl)
const pending = new Map()
const events = []
let nextId = 1

function send(method, params = {}) {
  const id = nextId++
  return new Promise((resolve, reject) => {
    const timer = setTimeout(() => {
      pending.delete(id)
      reject(new Error(`${method}: tempo esgotado`))
    }, 10000)
    pending.set(id, {
      resolve: (value) => {
        clearTimeout(timer)
        resolve(value)
      },
      reject: (error) => {
        clearTimeout(timer)
        reject(error)
      },
      method
    })
    ws.send(JSON.stringify({ id, method, params }))
  })
}

ws.addEventListener('message', (message) => {
  const payload = JSON.parse(message.data)
  if (payload.id) {
    const entry = pending.get(payload.id)
    if (!entry) return
    pending.delete(payload.id)
    if (payload.error) entry.reject(new Error(`${entry.method}: ${payload.error.message}`))
    else entry.resolve(payload.result)
    return
  }
  if (payload.method === 'Runtime.exceptionThrown') {
    const details = payload.params.exceptionDetails
    events.push(`EXCEPTION: ${details.exception?.description ?? details.text}`)
  }
  if (payload.method === 'Runtime.consoleAPICalled' && ['error', 'warning'].includes(payload.params.type)) {
    const text = payload.params.args.map((item) => item.value ?? item.description ?? '').join(' ')
    events.push(`CONSOLE ${payload.params.type}: ${text}`)
  }
  if (payload.method === 'Log.entryAdded' && payload.params.entry.level !== 'verbose') {
    events.push(`LOG ${payload.params.entry.level}: ${payload.params.entry.text}`)
  }
})

await new Promise((resolve, reject) => {
  ws.addEventListener('open', resolve, { once: true })
  ws.addEventListener('error', reject, { once: true })
})

await send('Runtime.enable')
await send('Log.enable')
await send('Page.enable')

if (action === 'reload') {
  const loaded = new Promise((resolve) => {
    const handler = (message) => {
      const payload = JSON.parse(message.data)
      if (payload.method === 'Page.loadEventFired') {
        ws.removeEventListener('message', handler)
        resolve()
      }
    }
    ws.addEventListener('message', handler)
  })
  await send('Page.reload', { ignoreCache: true })
  await Promise.race([loaded, new Promise((resolve) => setTimeout(resolve, 8000))])
  await new Promise((resolve) => setTimeout(resolve, 1200))
  const result = await send('Runtime.evaluate', {
    expression: arg,
    awaitPromise: true,
    returnByValue: true
  })
  console.log(JSON.stringify(result.result.value, null, 2))
  if (events.length) console.log('\n--- eventos ---\n' + events.join('\n'))
} else if (action === 'eval') {
  const result = await send('Runtime.evaluate', {
    expression: arg,
    awaitPromise: true,
    returnByValue: true,
    userGesture: true
  })
  if (result.exceptionDetails) {
    console.error(result.exceptionDetails.exception?.description ?? result.exceptionDetails.text)
    process.exitCode = 1
  } else {
    console.log(JSON.stringify(result.result.value, null, 2))
  }
  if (events.length) console.error('\n--- eventos ---\n' + events.join('\n'))
} else if (action === 'keyimport') {
  const keyContent = await readFile('.tools/test-user-key', 'utf8')
  const expression = `(async () => {
    const clickTitle = (title) => { const b = [...document.querySelectorAll('button')].find(x => x.title === title); b?.click(); return !!b; };
    const clickText = (text) => { const b = [...document.querySelectorAll('button')].find(x => x.textContent.trim() === text); b?.click(); return !!b; };
    clickTitle('Chaves SSH');
    await new Promise(r => setTimeout(r, 300));
    const set = (id, value) => { const el = document.getElementById(id); const proto = el instanceof HTMLTextAreaElement ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype; Object.getOwnPropertyDescriptor(proto, 'value').set.call(el, value); el.dispatchEvent(new Event('input', { bubbles: true })); };
    set('key-name', 'Chave de teste');
    set('key-content', ${JSON.stringify(keyContent)});
    await new Promise(r => setTimeout(r, 200));
    const add = clickText('Adicionar chave');
    await new Promise(r => setTimeout(r, 900));
    const data = await window.avelog.state.get();
    return { add, keys: data.keys.map(k => ({ name: k.name, type: k.type, hasPassphrase: k.hasPassphrase })), modal: document.querySelector('.modal-heading h2')?.textContent ?? null, error: document.querySelector('.form-error')?.textContent ?? null, keyRows: [...document.querySelectorAll('.key-row')].map(e => e.innerText) };
  })()`
  const result = await send('Runtime.evaluate', {
    expression,
    awaitPromise: true,
    returnByValue: true,
    userGesture: true
  })
  if (result.exceptionDetails) {
    console.error(result.exceptionDetails.exception?.description ?? result.exceptionDetails.text)
    process.exitCode = 1
  } else {
    console.log(JSON.stringify(result.result.value, null, 2))
  }
  if (events.length) console.error('\n--- eventos ---\n' + events.join('\n'))
} else if (action === 'type') {
  await send('Runtime.evaluate', {
    expression: "document.querySelector('.pane.active .xterm-helper-textarea')?.focus()",
    userGesture: true
  })
  await send('Input.insertText', { text: arg })
  await send('Input.dispatchKeyEvent', {
    type: 'keyDown',
    key: 'Enter',
    code: 'Enter',
    text: '\r',
    unmodifiedText: '\r',
    windowsVirtualKeyCode: 13,
    nativeVirtualKeyCode: 13
  })
  await send('Input.dispatchKeyEvent', {
    type: 'keyUp',
    key: 'Enter',
    code: 'Enter',
    windowsVirtualKeyCode: 13,
    nativeVirtualKeyCode: 13
  })
  await new Promise((resolve) => setTimeout(resolve, 800))
  const result = await send('Runtime.evaluate', {
    expression: "document.querySelector('.xterm-rows')?.innerText?.slice(-600)",
    returnByValue: true
  })
  console.log(JSON.stringify(result.result.value ?? '', null, 2))
  if (events.length) console.error('\n--- eventos ---\n' + events.join('\n'))
} else if (action === 'shot') {
  await send('Page.bringToFront')
  const result = await send('Page.captureScreenshot', {
    format: 'png',
    captureBeyondViewport: false,
    fromSurface: false
  })
  const file = arg || 'screenshot.png'
  await writeFile(file, Buffer.from(result.data, 'base64'))
  console.log(`Screenshot salvo em ${file}`)
  if (events.length) console.error('\n--- eventos ---\n' + events.join('\n'))
}

ws.close()
setTimeout(() => process.exit(process.exitCode ?? 0), 100)
