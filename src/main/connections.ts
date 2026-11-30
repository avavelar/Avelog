import { BrowserWindow, dialog, shell, type WebContents } from 'electron'
import crypto from 'node:crypto'
import net from 'node:net'
import path from 'node:path'
import type { AnyAuthMethod, Client, ClientChannel, ConnectConfig } from 'ssh2'
import type {
  ConnectResult,
  ConnectionRequest,
  ConnectionStatus,
  HostKeyRequest,
  LogStateEvent,
  StartLogResult,
  StopLogResult
} from '@shared/types'
import { IPC } from '@shared/ipc'
import { getLogsDir } from './paths'
import { SessionLogger } from './logger'
import { Store } from './store'
import { TelnetParser } from './telnet'

interface ActiveConnection {
  id: string
  request: ConnectionRequest
  sender: WebContents
  label: string
  protocol: 'ssh' | 'telnet'
  address: string
  port: number
  hostId: string | null
  username: string
  authMethod: 'auto' | 'password' | 'key' | 'agent'
  passwordForAuth?: string
  status: ConnectionStatus
  finished: boolean
  startedAt: number
  cols: number
  rows: number
  ssh?: Client
  sshStream?: ClientChannel
  socket?: net.Socket
  telnet?: TelnetParser
  logger?: SessionLogger
  chunks: Buffer[]
  pendingBytes: number
  flushTimer?: NodeJS.Timeout
  hostKeyResolver?: (accept: boolean) => void
  hostKeyTimer?: NodeJS.Timeout
  hostKeyRequestId?: string
}

interface PendingHostKey {
  connectionId: string
  fingerprint: string
}

function clamp(value: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, Math.round(value)))
}

function parseHostKey(key: Buffer): { fingerprint: string; algorithm: string } {
  const fingerprint = `SHA256:${crypto.createHash('sha256').update(key).digest('base64').replace(/=+$/g, '')}`
  let algorithm = 'desconhecida'
  try {
    const length = key.readUInt32BE(0)
    if (length > 0 && length < 128) {
      algorithm = key.subarray(4, 4 + length).toString('ascii')
    }
  } catch {
    // mantém "desconhecida"
  }
  return { fingerprint, algorithm }
}

function humanizeSshError(error: Error): string {
  const message = error?.message || String(error)
  if (/all configured authentication methods failed/i.test(message)) {
    return 'Falha na autenticação. Verifique o usuário, a senha, a chave ou o agente SSH.'
  }
  if (/failed to connect to agent|agent.*(failed|unavailable)|connect.*agent/i.test(message)) {
    return 'Não foi possível autenticar. Verifique as chaves salvas, a senha ou o agente SSH do Windows.'
  }
  if (/host key verification failed/i.test(message)) {
    return 'A chave do host não foi aceita. A conexão foi cancelada.'
  }
  if (/encrypted private.*key|bad passphrase|integrity check failed/i.test(message)) {
    return 'Não foi possível abrir a chave privada. Verifique a passphrase.'
  }
  if (/ENOTFOUND|getaddrinfo/i.test(message)) return 'Host não encontrado. Verifique o endereço.'
  if (/ECONNREFUSED/i.test(message)) return 'Conexão recusada. O host está online e a porta está correta?'
  if (/ETIMEDOUT|timed out/i.test(message)) return 'Tempo esgotado ao tentar conectar.'
  if (/EHOSTUNREACH|ENETUNREACH/i.test(message)) return 'Host inacessível pela rede.'
  if (/no matching (cipher|kex|host key)|handshake failed/i.test(message)) {
    return 'Não foi possível negociar a conexão SSH. O servidor pode usar algoritmos antigos.'
  }
  return message
}

function humanizeSocketError(error: NodeJS.ErrnoException): string {
  if (error.code === 'ECONNREFUSED') return 'Conexão recusada. O host está online e a porta está correta?'
  if (error.code === 'ETIMEDOUT') return 'Tempo esgotado ao tentar conectar.'
  if (error.code === 'ENOTFOUND' || error.code === 'EAI_AGAIN') return 'Host não encontrado. Verifique o endereço.'
  if (error.code === 'EHOSTUNREACH' || error.code === 'ENETUNREACH') return 'Host inacessível pela rede.'
  return error.message || 'Falha na conexão.'
}

export class ConnectionManager {
  private connections = new Map<string, ActiveConnection>()
  private pendingHostKeys = new Map<string, PendingHostKey>()
  private adhocFingerprints = new Map<string, string>()

  constructor(
    private readonly store: Store,
    private readonly getWindow: () => BrowserWindow | null
  ) {}

  connect(request: ConnectionRequest, sender: WebContents): ConnectResult {
    try {
      if (!request?.id) throw new Error('Identificador de conexão inválido.')
      if (!['ssh', 'telnet'].includes(request.protocol)) throw new Error('Protocolo inválido.')
      const address = String(request.address ?? '').trim()
      if (!address) throw new Error('Informe o endereço do host.')
      const port = Math.round(Number(request.port))
      if (!Number.isFinite(port) || port < 1 || port > 65535) throw new Error('Porta inválida.')

      const previous = this.connections.get(request.id)
      if (previous) this.disposeSilently(previous)

      const hostCredentials = request.hostId ? this.store.getHostCredentials(request.hostId) : null
      const host = hostCredentials?.host
      const protocol = host?.protocol ?? request.protocol
      const authMethod = (request.authMethod ?? host?.authMethod ?? 'auto') as
        | 'auto'
        | 'password'
        | 'key'
        | 'agent'
      const username = (request.username ?? host?.username ?? '').trim()
      const label = (request.label || host?.label || address).trim()

      const password =
        request.password && request.password.length > 0
          ? request.password
          : hostCredentials?.password ?? undefined

      let key = hostCredentials?.key
      if (request.keyId && request.keyId !== host?.keyId) {
        key = this.store.getKeyCredentials(request.keyId) ?? undefined
      }

      if (protocol === 'ssh' && authMethod === 'key' && !key) {
        throw new Error('Nenhuma chave SSH válida foi configurada para este host.')
      }

      const autoKeys =
        protocol === 'ssh' && (authMethod === 'auto' || (authMethod === 'password' && !password))
          ? this.store.getAllKeyCredentials()
          : []

      const conn: ActiveConnection = {
        id: request.id,
        request,
        sender,
        label,
        protocol,
        address,
        port,
        hostId: host?.id ?? null,
        username,
        authMethod,
        passwordForAuth: password,
        status: 'connecting',
        finished: false,
        startedAt: Date.now(),
        cols: clamp(request.cols || 80, 2, 1000),
        rows: clamp(request.rows || 24, 2, 500),
        chunks: [],
        pendingBytes: 0
      }

      this.connections.set(conn.id, conn)
      this.emitStatus(conn, 'connecting')

      if (protocol === 'ssh') {
        this.startSsh(conn, password, key, autoKeys)
      } else {
        this.startTelnet(conn)
      }
      return { ok: true }
    } catch (error) {
      return { ok: false, error: (error as Error).message }
    }
  }

  private startSsh(
    conn: ActiveConnection,
    password: string | undefined,
    key: { privateKey: string; passphrase?: string } | undefined,
    autoKeys: Array<{ privateKey: string; passphrase?: string }>
  ): void {
    // Carrega o ssh2 apenas na primeira conexão SSH, fora da inicialização.
    const { Client } = require('ssh2') as typeof import('ssh2')
    const client = new Client()
    conn.ssh = client

    const config: ConnectConfig = {
      host: conn.address,
      port: conn.port,
      username: conn.username || undefined,
      readyTimeout: 60000,
      keepaliveInterval: 15000,
      keepaliveCountMax: 3,
      tryKeyboard: true,
      hostVerifier: (keyBuffer: Buffer, verify: (valid: boolean) => void) =>
        this.verifyHostKey(conn, keyBuffer, verify)
    }

    const agentPath = process.env.SSH_AUTH_SOCK || '\\\\.\\pipe\\openssh-ssh-agent'
    const automatic = conn.authMethod === 'auto' || (conn.authMethod === 'password' && !password)

    if (automatic) {
      const username = conn.username || ''
      const methods: AnyAuthMethod[] = [{ type: 'none', username }]
      if (password) {
        methods.push({ type: 'password', username, password })
        methods.push({
          type: 'keyboard-interactive',
          username,
          prompt: (_name, _instructions, _lang, prompts, finish) => {
            finish(prompts.map(() => password))
          }
        })
      }
      for (const item of autoKeys) {
        methods.push({
          type: 'publickey',
          username,
          key: item.privateKey,
          passphrase: item.passphrase
        })
      }
      // O agente é incluído sempre: no Windows o pipe nomeado não é um
      // arquivo comum, então não dá para testar a existência com fs.
      methods.push({ type: 'agent', username, agent: agentPath })
      config.authHandler = methods
    } else if (conn.authMethod === 'password' && password) {
      config.password = password
    } else if (conn.authMethod === 'key' && key) {
      config.privateKey = key.privateKey
      if (key.passphrase) config.passphrase = key.passphrase
    } else if (conn.authMethod === 'agent') {
      config.agent = agentPath
    }

    client.on('keyboard-interactive', (_name, _instructions, _lang, prompts, finish) => {
      finish(prompts.map(() => conn.passwordForAuth ?? ''))
    })

    client.on('ready', () => {
      if (conn.finished) return
      client.shell({ term: 'xterm-256color', cols: conn.cols, rows: conn.rows }, (error, stream) => {
        if (error) {
          this.fail(conn, `Não foi possível abrir o terminal remoto: ${error.message}`)
          return
        }
        if (conn.finished) {
          stream.close()
          return
        }
        conn.sshStream = stream
        conn.status = 'connected'
        this.emitStatus(conn, 'connected')
        stream.on('data', (data: Buffer) => this.handleData(conn, data))
        stream.stderr?.on('data', (data: Buffer) => this.handleData(conn, data))
        stream.on('close', (code?: number) => {
          this.finish(
            conn,
            'disconnected',
            typeof code === 'number' && code !== 0 ? `Sessão encerrada (código ${code}).` : 'Sessão encerrada.',
            code
          )
        })
        stream.on('error', (streamError: Error) => this.fail(conn, streamError.message))
      })
    })

    client.on('error', (error: Error) => this.fail(conn, humanizeSshError(error)))
    client.on('end', () => this.finish(conn, 'disconnected', 'Conexão encerrada pelo servidor.'))
    client.on('close', () => this.finish(conn, 'disconnected', 'Conexão encerrada.'))

    try {
      client.connect(config)
    } catch (error) {
      this.fail(conn, humanizeSshError(error as Error))
    }
  }

  private startTelnet(conn: ActiveConnection): void {
    const socket = net.createConnection({ host: conn.address, port: conn.port })
    conn.socket = socket
    socket.setNoDelay(true)
    socket.setKeepAlive(true, 30000)

    const parser = new TelnetParser(
      (data) => {
        if (!socket.destroyed && socket.writable) socket.write(data)
      },
      () => ({ cols: conn.cols, rows: conn.rows })
    )
    conn.telnet = parser

    socket.on('connect', () => {
      if (conn.finished) return
      parser.start()
      conn.status = 'connected'
      this.emitStatus(conn, 'connected')
    })

    socket.on('data', (chunk: Buffer) => {
      if (conn.finished) return
      const output = parser.push(chunk)
      if (output.length) this.handleData(conn, output)
    })

    socket.on('error', (error: NodeJS.ErrnoException) => this.fail(conn, humanizeSocketError(error)))
    socket.on('close', () => this.finish(conn, 'disconnected', 'Conexão Telnet encerrada.'))
  }

  private verifyHostKey(conn: ActiveConnection, keyBuffer: Buffer, verify: (valid: boolean) => void): void {
    if (conn.finished) {
      verify(false)
      return
    }

    const { fingerprint, algorithm } = parseHostKey(keyBuffer)
    const cacheKey = `${conn.address.toLowerCase()}:${conn.port}`
    const storedHost = conn.hostId ? this.store.getPublicState().hosts.find((host) => host.id === conn.hostId) : null
    const expected = storedHost?.fingerprint ?? this.adhocFingerprints.get(cacheKey) ?? null

    if (expected && expected === fingerprint) {
      verify(true)
      return
    }

    const requestId = crypto.randomUUID()
    conn.hostKeyResolver = verify
    conn.hostKeyRequestId = requestId
    this.pendingHostKeys.set(requestId, { connectionId: conn.id, fingerprint })

    const request: HostKeyRequest = {
      requestId,
      connectionId: conn.id,
      host: conn.address,
      port: conn.port,
      algorithm,
      fingerprint,
      changed: Boolean(expected),
      previousFingerprint: expected
    }

    this.send(conn, IPC.evtHostKey, request)

    conn.hostKeyTimer = setTimeout(() => {
      if (this.pendingHostKeys.delete(requestId)) {
        conn.hostKeyResolver = undefined
        conn.hostKeyRequestId = undefined
        verify(false)
      }
    }, 90000)
  }

  respondHostKey(requestId: string, accept: boolean): void {
    const pending = this.pendingHostKeys.get(requestId)
    if (!pending) return
    this.pendingHostKeys.delete(requestId)
    const conn = this.connections.get(pending.connectionId)
    if (!conn || !conn.hostKeyResolver) return

    if (conn.hostKeyTimer) {
      clearTimeout(conn.hostKeyTimer)
      conn.hostKeyTimer = undefined
    }

    const resolve = conn.hostKeyResolver
    conn.hostKeyResolver = undefined
    conn.hostKeyRequestId = undefined

    if (accept) {
      try {
        if (conn.hostId) this.store.updateFingerprint(conn.hostId, pending.fingerprint)
        else this.adhocFingerprints.set(`${conn.address.toLowerCase()}:${conn.port}`, pending.fingerprint)
      } catch (error) {
        console.error('Falha ao salvar o fingerprint do host:', error)
      }
      resolve(true)
    } else {
      resolve(false)
    }
  }

  private handleData(conn: ActiveConnection, data: Buffer): void {
    if (conn.finished || !data.length) return
    conn.logger?.write(data)
    conn.chunks.push(data)
    conn.pendingBytes += data.length

    if (conn.pendingBytes >= 512 * 1024) {
      this.flushData(conn)
      return
    }
    if (!conn.flushTimer) {
      conn.flushTimer = setTimeout(() => this.flushData(conn), 8)
    }
  }

  private flushData(conn: ActiveConnection): void {
    if (conn.flushTimer) {
      clearTimeout(conn.flushTimer)
      conn.flushTimer = undefined
    }
    if (!conn.chunks.length) return
    const merged = Buffer.concat(conn.chunks)
    conn.chunks = []
    conn.pendingBytes = 0
    this.send(conn, IPC.evtData, { id: conn.id, data: new Uint8Array(merged) })
  }

  private emitStatus(conn: ActiveConnection, status: ConnectionStatus, message?: string): void {
    this.send(conn, IPC.evtStatus, { id: conn.id, status, message })
  }

  private send(conn: ActiveConnection, channel: string, payload: unknown): void {
    if (!conn.sender.isDestroyed()) {
      conn.sender.send(channel, payload)
    }
  }

  private fail(conn: ActiveConnection, message: string): void {
    this.finish(conn, 'error', message)
  }

  private finish(conn: ActiveConnection, status: ConnectionStatus, message?: string, code?: number): void {
    if (conn.finished) return
    conn.finished = true

    if (conn.flushTimer) {
      clearTimeout(conn.flushTimer)
      conn.flushTimer = undefined
    }
    this.flushData(conn)

    if (conn.hostKeyTimer) {
      clearTimeout(conn.hostKeyTimer)
      conn.hostKeyTimer = undefined
    }
    if (conn.hostKeyRequestId) {
      this.pendingHostKeys.delete(conn.hostKeyRequestId)
      conn.hostKeyRequestId = undefined
    }
    if (conn.hostKeyResolver) {
      conn.hostKeyResolver(false)
      conn.hostKeyResolver = undefined
    }

    if (conn.logger) {
      const info = conn.logger.stop('closed')
      const event: LogStateEvent = {
        connectionId: conn.id,
        active: false,
        path: info.path,
        bytes: info.bytes,
        startedAt: info.startedAt,
        reason: 'closed'
      }
      conn.logger = undefined
      this.send(conn, IPC.evtLogState, event)
    }

    this.connections.delete(conn.id)
    this.emitStatus(conn, status, message)
    this.send(conn, IPC.evtExit, { id: conn.id, code, message })

    try {
      conn.sshStream?.close()
    } catch {
      // ignora
    }
    try {
      conn.ssh?.destroy()
    } catch {
      // ignora
    }
    try {
      conn.socket?.destroy()
    } catch {
      // ignora
    }
  }

  private disposeSilently(conn: ActiveConnection): void {
    conn.finished = true
    if (conn.flushTimer) clearTimeout(conn.flushTimer)
    if (conn.hostKeyTimer) clearTimeout(conn.hostKeyTimer)
    if (conn.hostKeyRequestId) {
      this.pendingHostKeys.delete(conn.hostKeyRequestId)
    }
    if (conn.hostKeyResolver) conn.hostKeyResolver(false)
    if (conn.logger) {
      conn.logger.stop('closed')
      conn.logger = undefined
    }
    this.connections.delete(conn.id)
    try {
      conn.sshStream?.close()
    } catch {
      // ignora
    }
    try {
      conn.ssh?.destroy()
    } catch {
      // ignora
    }
    try {
      conn.socket?.destroy()
    } catch {
      // ignora
    }
  }

  write(id: string, data: string): void {
    const conn = this.connections.get(id)
    if (!conn || conn.finished) return
    if (conn.sshStream) {
      conn.sshStream.write(data)
    } else if (conn.socket && conn.socket.writable) {
      conn.socket.write(conn.telnet ? conn.telnet.encode(data) : data)
    }
  }

  resize(id: string, cols: number, rows: number): void {
    const conn = this.connections.get(id)
    if (!conn || conn.finished) return
    conn.cols = clamp(cols, 2, 1000)
    conn.rows = clamp(rows, 2, 500)
    if (conn.sshStream) {
      conn.sshStream.setWindow(conn.rows, conn.cols, 0, 0)
    } else if (conn.telnet) {
      conn.telnet.resize()
    }
  }

  disconnect(id: string): void {
    const conn = this.connections.get(id)
    if (!conn) return
    this.finish(conn, 'disconnected', 'Desconectado pelo usuário.')
  }

  async startLog(connectionId: string): Promise<StartLogResult> {
    const conn = this.connections.get(connectionId)
    if (!conn) return { ok: false, error: 'Conexão não encontrada.' }
    if (conn.logger) return { ok: false, error: 'A gravação já está ativa.' }

    const win = BrowserWindow.fromWebContents(conn.sender) ?? this.getWindow()
    const defaultPath = path.join(
      getLogsDir(this.store.getSettings().defaultLogDir),
      this.store.getSuggestedLogName(conn.label)
    )

    const options: Electron.SaveDialogOptions = {
      title: 'Salvar log da sessão',
      buttonLabel: 'Iniciar gravação',
      defaultPath,
      filters: [{ name: 'Arquivo de texto', extensions: ['txt'] }],
      properties: ['createDirectory', 'showOverwriteConfirmation']
    }

    const result = win ? await dialog.showSaveDialog(win, options) : await dialog.showSaveDialog(options)

    if (result.canceled || !result.filePath) return { ok: false }
    if (conn.finished || this.connections.get(connectionId) !== conn) {
      return { ok: false, error: 'A conexão foi encerrada antes de iniciar a gravação.' }
    }

    let filePath = result.filePath
    if (!path.extname(filePath)) filePath += '.txt'

    try {
      const logger = new SessionLogger(
        filePath,
        {
          label: conn.label,
          address: conn.address,
          port: conn.port,
          protocol: conn.protocol
        },
        (message) => {
          if (conn.logger) {
            const info = conn.logger.stop('error')
            conn.logger = undefined
            const event: LogStateEvent = {
              connectionId: conn.id,
              active: false,
              path: info.path,
              bytes: info.bytes,
              startedAt: info.startedAt,
              reason: 'error',
              error: message
            }
            this.send(conn, IPC.evtLogState, event)
          }
        }
      )
      conn.logger = logger
      const event: LogStateEvent = {
        connectionId: conn.id,
        active: true,
        path: filePath,
        bytes: 0,
        startedAt: logger.startedAt.getTime(),
        reason: 'started'
      }
      this.send(conn, IPC.evtLogState, event)
      return { ok: true, path: filePath }
    } catch (error) {
      return { ok: false, error: (error as Error).message }
    }
  }

  stopLog(connectionId: string): StopLogResult {
    const conn = this.connections.get(connectionId)
    if (!conn?.logger) return { ok: false, error: 'A gravação não está ativa.' }
    const info = conn.logger.stop('stopped')
    conn.logger = undefined
    const event: LogStateEvent = {
      connectionId: conn.id,
      active: false,
      path: info.path,
      bytes: info.bytes,
      startedAt: info.startedAt,
      reason: 'stopped'
    }
    this.send(conn, IPC.evtLogState, event)
    return { ok: true, path: info.path, bytes: info.bytes }
  }

  async chooseLogDirectory(): Promise<string | null> {
    const win = this.getWindow()
    const options: Electron.OpenDialogOptions = {
      title: 'Escolher pasta padrão dos logs',
      buttonLabel: 'Usar esta pasta',
      properties: ['openDirectory', 'createDirectory']
    }
    const result = win ? await dialog.showOpenDialog(win, options) : await dialog.showOpenDialog(options)
    if (result.canceled || !result.filePaths[0]) return null
    return result.filePaths[0]
  }

  revealLog(filePath: string): void {
    shell.showItemInFolder(filePath)
  }

  disconnectBySender(senderId: number, message: string): void {
    for (const conn of [...this.connections.values()]) {
      if (conn.sender.id === senderId) this.finish(conn, 'disconnected', message)
    }
  }

  shutdown(): void {
    for (const conn of [...this.connections.values()]) {
      this.finish(conn, 'disconnected', 'Aplicativo encerrado.')
    }
  }
}
