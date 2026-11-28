import net from 'node:net'
import { appendFileSync, mkdirSync, writeFileSync } from 'node:fs'
import { resolve } from 'node:path'
import ssh2 from 'ssh2'

const { Server, utils } = ssh2
const root = resolve(import.meta.dirname, '..')
mkdirSync(resolve(root, '.tools'), { recursive: true })

const hostKey = utils.generateKeyPairSync('ed25519')
const userKey = utils.generateKeyPairSync('ed25519')
writeFileSync(resolve(root, '.tools', 'test-user-key'), userKey.private)
writeFileSync(resolve(root, '.tools', 'test-user-key.pub'), userKey.public)

const ssh = new Server({ hostKeys: [hostKey.private] }, (client) => {
  client.on('authentication', (ctx) => {
    appendFileSync(resolve(root, '.tools', 'ssh-auth.log'), `${ctx.method} ${ctx.username}\n`)
    if (ctx.method === 'password' && ctx.username === 'demo' && ctx.password === 'demo123') {
      ctx.accept()
      return
    }
    if (ctx.method === 'publickey' && ctx.username === 'demo') {
      ctx.accept()
      return
    }
    if (ctx.method === 'none') {
      ctx.reject(['password', 'publickey'])
      return
    }
    ctx.reject(['password', 'publickey'])
  })

  client.on('ready', () => {
    client.on('session', (accept) => {
      const session = accept()
      session.on('pty', (acceptPty) => acceptPty())
      session.on('window-change', (acceptWindow) => acceptWindow?.())
      session.on('shell', (acceptShell) => {
        const stream = acceptShell()
        stream.write('\x1b[1;32mSSH de teste do Avelog\x1b[0m\r\n')
        stream.write('Usuário autenticado. Digite "exit" para encerrar.\r\n')
        stream.write('\x1b[36m$ \x1b[0m')
        stream.on('data', (data) => {
          const text = data.toString('utf8')
          stream.write(text)
          if (text.includes('exit')) {
            stream.write('\r\nTchau!\r\n')
            setTimeout(() => {
              stream.exit(0)
              stream.end()
            }, 60)
          } else if (text.includes('\r') || text.includes('\n')) {
            stream.write('\x1b[36m$ \x1b[0m')
          }
        })
      })
    })
  })

  client.on('error', () => undefined)
})

ssh.listen(2222, '127.0.0.1', () => {
  console.log('SSH de teste em 127.0.0.1:2222 (demo / demo123)')
})

function stripTelnet(chunk) {
  const output = Buffer.alloc(chunk.length)
  let length = 0
  let state = 0
  for (const byte of chunk) {
    if (state === 0) {
      if (byte === 255) state = 1
      else output[length++] = byte
    } else if (state === 1) {
      if (byte === 255) {
        output[length++] = 255
        state = 0
      } else if (byte >= 251 && byte <= 254) {
        state = 2
      } else {
        state = 0
      }
    } else {
      state = 0
    }
  }
  return output.subarray(0, length)
}

const telnet = net.createServer((socket) => {
  socket.write('\x1b[1;35mTelnet de teste do Avelog\x1b[0m\r\n')
  socket.write('Digite qualquer coisa. "exit" encerra.\r\nlogin: ')
  let buffer = ''
  socket.on('data', (chunk) => {
    appendFileSync(resolve(root, '.tools', 'telnet-received.log'), `${chunk.toString('hex')}\n`)
    const text = stripTelnet(chunk).toString('utf8')
    for (const char of text) {
      if (char === '\r') continue
      if (char === '\n') {
        socket.write('\r\n')
        if (buffer.trim() === 'exit') {
          socket.write('Tchau!\r\n')
          socket.end()
          return
        }
        socket.write(`recebido: ${buffer}\r\nlogin: `)
        buffer = ''
      } else {
        buffer += char
        socket.write(char)
      }
    }
  })
  socket.on('error', () => undefined)
})

telnet.listen(2323, '127.0.0.1', () => {
  console.log('Telnet de teste em 127.0.0.1:2323')
})

process.on('SIGINT', () => {
  ssh.close()
  telnet.close()
  process.exit(0)
})
