import { app, safeStorage } from 'electron'
import crypto from 'node:crypto'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import type { ParsedKey } from 'ssh2'
import { ACCENT_COLORS, DEFAULT_ACCENT, THEME_NAMES } from '@shared/types'
import type {
  AuthMethod,
  Group,
  GroupInput,
  Host,
  HostInput,
  KeyInput,
  PublicState,
  Settings,
  SettingsInput,
  Snippet,
  SnippetInput,
  SshKeyInfo
} from '@shared/types'

interface StoredHost {
  id: string
  label: string
  address: string
  port: number
  protocol: 'ssh' | 'telnet'
  username: string
  authMethod: AuthMethod
  groupId: string | null
  color: string
  tags: string[]
  favorite: boolean
  keyId: string | null
  fingerprint: string | null
  lastConnectedAt: number | null
  createdAt: number
  updatedAt: number
  passwordEnc?: string
  terminalBackground?: string | null
  terminalForeground?: string | null
  terminalSelection?: string | null
  terminalSelectionText?: string | null
}

interface StoredKey {
  id: string
  name: string
  type: string
  privateKeyEnc: string
  passphraseEnc?: string
  hash?: string
  createdAt: number
}

interface StoredData {
  version: 1
  hosts: StoredHost[]
  groups: Group[]
  keys: StoredKey[]
  snippets: Snippet[]
  settings: Settings
  autoImportedKeys: string[]
}

export interface HostCredentials {
  host: StoredHost
  password?: string
  key?: { privateKey: string; passphrase?: string }
}

const DEFAULT_SETTINGS: Settings = {
  theme: 'dark',
  accent: DEFAULT_ACCENT,
  fontFamily: 'Cascadia Mono',
  fontSize: 14,
  cursorStyle: 'bar',
  scrollback: 5000,
  copyOnSelect: false,
  defaultLogDir: null,
  terminalBackground: null,
  terminalForeground: null,
  terminalSelection: null,
  terminalSelectionText: null
}

const DEFAULT_COLOR = '#7c6cff'

function emptyData(): StoredData {
  return {
    version: 1,
    hosts: [],
    groups: [],
    keys: [],
    snippets: [],
    settings: { ...DEFAULT_SETTINGS },
    autoImportedKeys: []
  }
}

function encrypt(value: string): string {
  if (!safeStorage.isEncryptionAvailable()) {
    throw new Error('A criptografia do Windows (DPAPI) não está disponível nesta máquina.')
  }
  return safeStorage.encryptString(value).toString('base64')
}

function decrypt(value: string): string {
  try {
    return safeStorage.decryptString(Buffer.from(value, 'base64'))
  } catch {
    throw new Error('Não foi possível descriptografar os dados. O arquivo pode ter sido criado por outro usuário do Windows.')
  }
}

function keyHash(privateKey: string): string {
  return crypto.createHash('sha256').update(privateKey).digest('hex')
}

function cleanText(value: unknown, max = 200): string {
  return typeof value === 'string' ? value.trim().slice(0, max) : ''
}

function cleanColor(value: unknown): string | null | undefined {
  if (value === null) return null
  if (typeof value !== 'string') return undefined
  const color = value.trim()
  return /^#[0-9a-f]{6}$/i.test(color) ? color.toLowerCase() : undefined
}

function cleanAccent(value: unknown): string | undefined {
  if (typeof value !== 'string') return undefined
  const accent = value.trim().toLowerCase()
  if (/^#[0-9a-f]{6}$/i.test(accent)) return accent
  return ACCENT_COLORS[accent as keyof typeof ACCENT_COLORS]
}

function normalizeSettings(raw: Partial<Settings> | undefined): Settings {
  const next: Settings = { ...DEFAULT_SETTINGS, ...(raw ?? {}) }

  if ((next.theme as string) === 'arctic') next.theme = 'graphite-light'
  if (!THEME_NAMES.includes(next.theme)) next.theme = DEFAULT_SETTINGS.theme
  next.accent = cleanAccent(next.accent) ?? DEFAULT_SETTINGS.accent

  if (typeof next.fontFamily !== 'string' || !next.fontFamily.trim()) {
    next.fontFamily = DEFAULT_SETTINGS.fontFamily
  } else {
    next.fontFamily = next.fontFamily.trim().slice(0, 80)
  }

  if (typeof next.fontSize !== 'number' || !Number.isFinite(next.fontSize)) {
    next.fontSize = DEFAULT_SETTINGS.fontSize
  } else {
    next.fontSize = Math.min(28, Math.max(10, Math.round(next.fontSize)))
  }

  if (!['block', 'bar', 'underline'].includes(next.cursorStyle)) {
    next.cursorStyle = DEFAULT_SETTINGS.cursorStyle
  }

  if (typeof next.scrollback !== 'number' || !Number.isFinite(next.scrollback)) {
    next.scrollback = DEFAULT_SETTINGS.scrollback
  } else {
    next.scrollback = Math.min(50000, Math.max(500, Math.round(next.scrollback)))
  }

  if (typeof next.copyOnSelect !== 'boolean') next.copyOnSelect = DEFAULT_SETTINGS.copyOnSelect

  if (next.defaultLogDir !== null) {
    if (typeof next.defaultLogDir !== 'string' || !next.defaultLogDir.trim()) {
      next.defaultLogDir = null
    } else {
      next.defaultLogDir = next.defaultLogDir.trim()
    }
  }

  const colors: Array<keyof Pick<
    Settings,
    'terminalBackground' | 'terminalForeground' | 'terminalSelection' | 'terminalSelectionText'
  >> = ['terminalBackground', 'terminalForeground', 'terminalSelection', 'terminalSelectionText']
  for (const key of colors) {
    next[key] = cleanColor(next[key]) ?? null
  }

  return next
}

function sanitizeFilename(value: string): string {
  return value
    .replace(/[<>:"/\\|?*\u0000-\u001f]/g, '')
    .replace(/\s+/g, ' ')
    .trim()
    .replace(/[. ]+$/g, '')
    .slice(0, 60)
}

export class Store {
  readonly file: string
  private data: StoredData = emptyData()

  constructor(private readonly dataDir: string) {
    this.file = path.join(dataDir, 'avelog-data.json')
    this.load()
  }

  private load(): void {
    fs.mkdirSync(this.dataDir, { recursive: true })
    if (!fs.existsSync(this.file)) {
      this.data = emptyData()
      this.save()
      return
    }

    try {
      const raw = JSON.parse(fs.readFileSync(this.file, 'utf8')) as Partial<StoredData>
      this.data = {
        version: 1,
        hosts: Array.isArray(raw.hosts) ? (raw.hosts as StoredHost[]) : [],
        groups: Array.isArray(raw.groups) ? (raw.groups as Group[]) : [],
        keys: Array.isArray(raw.keys) ? (raw.keys as StoredKey[]) : [],
        snippets: Array.isArray(raw.snippets) ? (raw.snippets as Snippet[]) : [],
        settings: normalizeSettings(raw.settings),
        autoImportedKeys: Array.isArray(raw.autoImportedKeys) ? raw.autoImportedKeys : []
      }
      this.data.hosts = this.data.hosts.map((host) => ({
        ...host,
        tags: Array.isArray(host.tags) ? host.tags : [],
        authMethod: host.authMethod ?? 'password',
        favorite: Boolean(host.favorite)
      }))
    } catch (error) {
      const backup = `${this.file}.corrompido-${Date.now()}`
      try {
        fs.copyFileSync(this.file, backup)
      } catch {
        // ignora falha de backup
      }
      this.data = emptyData()
      this.save()
      console.error('Falha ao ler os dados, backup criado em', backup, error)
    }
  }

  private save(): void {
    fs.mkdirSync(this.dataDir, { recursive: true })
    const tmp = `${this.file}.tmp`
    fs.writeFileSync(tmp, JSON.stringify(this.data, null, 2), 'utf8')
    fs.renameSync(tmp, this.file)
  }

  /**
   * Importa automaticamente chaves privadas sem passphrase encontradas em ~/.ssh.
   * Chaves já importadas (ou removidas pelo usuário) não são recriadas.
   */
  importSshKeys(): void {
    // Carrega o ssh2 só quando a importação roda, depois da janela ser criada.
    const ssh2 = require('ssh2') as typeof import('ssh2')
    const sshDir = path.join(os.homedir(), '.ssh')
    let entries: fs.Dirent[]
    try {
      entries = fs.readdirSync(sshDir, { withFileTypes: true })
    } catch {
      return
    }

    const ignored = new Set([
      'config',
      'known_hosts',
      'known_hosts.old',
      'authorized_keys',
      'authorized_keys2',
      'environment'
    ])
    const existingHashes = new Set<string>()
    for (const key of this.data.keys) {
      try {
        existingHashes.add(key.hash ?? keyHash(decrypt(key.privateKeyEnc)))
      } catch {
        // chave ilegível: ignora na deduplicação
      }
    }

    let changed = false
    for (const entry of entries) {
      if (!entry.isFile()) continue
      const fileName = entry.name
      if (fileName.startsWith('.') || fileName.toLowerCase().endsWith('.pub')) continue
      if (ignored.has(fileName.toLowerCase())) continue

      try {
        const filePath = path.join(sshDir, fileName)
        const stat = fs.statSync(filePath)
        if (!stat.isFile() || stat.size === 0 || stat.size > 2_000_000) continue
        const content = fs.readFileSync(filePath, 'utf8')
        if (!content.includes('PRIVATE KEY')) continue

        const hash = keyHash(content)
        if (this.data.autoImportedKeys.includes(hash) || existingHashes.has(hash)) continue

        const parsed = ssh2.utils.parseKey(content)
        if (parsed instanceof Error) continue
        const key = Array.isArray(parsed) ? parsed[0] : parsed
        const type = (key as ParsedKey).type || 'desconhecida'

        this.data.keys.push({
          id: crypto.randomUUID(),
          name: fileName.replace(/\.[^.]+$/, '') || fileName,
          type,
          privateKeyEnc: encrypt(content),
          hash,
          createdAt: Date.now()
        })
        this.data.autoImportedKeys.push(hash)
        existingHashes.add(hash)
        changed = true
      } catch {
        // arquivo inválido ou protegido: ignora
      }
    }

    if (changed) this.save()
  }

  private publicHost(host: StoredHost): Host {
    const { passwordEnc: _passwordEnc, ...rest } = host
    return {
      ...rest,
      terminalBackground: host.terminalBackground ?? null,
      terminalForeground: host.terminalForeground ?? null,
      terminalSelection: host.terminalSelection ?? null,
      terminalSelectionText: host.terminalSelectionText ?? null,
      hasPassword: Boolean(_passwordEnc)
    }
  }

  private publicKey(key: StoredKey): SshKeyInfo {
    return {
      id: key.id,
      name: key.name,
      type: key.type,
      hasPassphrase: Boolean(key.passphraseEnc),
      createdAt: key.createdAt
    }
  }

  getPublicState(): PublicState {
    return {
      hosts: this.data.hosts
        .map((host) => this.publicHost(host))
        .sort((a, b) => a.label.localeCompare(b.label, 'pt-BR')),
      groups: [...this.data.groups].sort((a, b) => a.name.localeCompare(b.name, 'pt-BR')),
      keys: this.data.keys.map((key) => this.publicKey(key)).sort((a, b) => a.name.localeCompare(b.name, 'pt-BR')),
      snippets: [...this.data.snippets].sort((a, b) => a.name.localeCompare(b.name, 'pt-BR')),
      settings: { ...this.data.settings }
    }
  }

  getSettings(): Settings {
    return { ...this.data.settings }
  }

  getLogsDir(): string {
    return this.data.settings.defaultLogDir || app.getPath('documents')
  }

  saveSettings(input: SettingsInput): PublicState {
    const next: Settings = { ...this.data.settings }
    if (input.theme && THEME_NAMES.includes(input.theme)) next.theme = input.theme
    const accent = cleanAccent(input.accent)
    if (accent) next.accent = accent
    if (typeof input.fontFamily === 'string' && input.fontFamily.trim()) {
      next.fontFamily = cleanText(input.fontFamily, 80)
    }
    if (typeof input.fontSize === 'number' && Number.isFinite(input.fontSize)) {
      next.fontSize = Math.min(28, Math.max(10, Math.round(input.fontSize)))
    }
    if (input.cursorStyle && ['block', 'bar', 'underline'].includes(input.cursorStyle)) {
      next.cursorStyle = input.cursorStyle
    }
    if (typeof input.scrollback === 'number' && Number.isFinite(input.scrollback)) {
      next.scrollback = Math.min(50000, Math.max(500, Math.round(input.scrollback)))
    }
    if (typeof input.copyOnSelect === 'boolean') next.copyOnSelect = input.copyOnSelect
    if (input.defaultLogDir === null) next.defaultLogDir = null
    else if (typeof input.defaultLogDir === 'string' && input.defaultLogDir.trim()) {
      next.defaultLogDir = input.defaultLogDir.trim()
    }

    const colors: Array<keyof Pick<
      Settings,
      'terminalBackground' | 'terminalForeground' | 'terminalSelection' | 'terminalSelectionText'
    >> = ['terminalBackground', 'terminalForeground', 'terminalSelection', 'terminalSelectionText']
    for (const key of colors) {
      const value = cleanColor(input[key])
      if (value !== undefined) next[key] = value
    }

    this.data.settings = next
    this.save()
    return this.getPublicState()
  }

  saveHost(input: HostInput): PublicState {
    const label = cleanText(input.label, 120)
    const address = cleanText(input.address, 255)
    if (!label) throw new Error('Informe um nome para o host.')
    if (!address) throw new Error('Informe o endereço do host.')
    if (!['ssh', 'telnet'].includes(input.protocol)) throw new Error('Protocolo inválido.')
    const port = Math.round(Number(input.port))
    if (!Number.isFinite(port) || port < 1 || port > 65535) throw new Error('Porta inválida (1 a 65535).')

    const existing = input.id ? this.data.hosts.find((host) => host.id === input.id) : undefined
    if (input.id && !existing) throw new Error('Host não encontrado.')

    const keyId = input.keyId === null ? null : input.keyId ?? existing?.keyId ?? null
    if (keyId && !this.data.keys.some((key) => key.id === keyId)) {
      throw new Error('A chave SSH selecionada não existe mais.')
    }

    const groupId = input.groupId === null ? null : input.groupId ?? existing?.groupId ?? null
    if (groupId && !this.data.groups.some((group) => group.id === groupId)) {
      throw new Error('O grupo selecionado não existe mais.')
    }

    let passwordEnc = existing?.passwordEnc
    if (input.password === null) passwordEnc = undefined
    else if (typeof input.password === 'string' && input.password.length > 0) {
      passwordEnc = encrypt(input.password)
    }

    const resolveColor = (value: string | null | undefined, current: string | null | undefined): string | null => {
      if (value === null) return null
      const cleaned = cleanColor(value)
      return cleaned !== undefined ? cleaned : current ?? null
    }

    const now = Date.now()
    const host: StoredHost = {
      id: existing?.id ?? crypto.randomUUID(),
      label,
      address,
      port,
      protocol: input.protocol,
      username: cleanText(input.username, 120),
      authMethod: input.authMethod ?? existing?.authMethod ?? 'auto',
      groupId,
      color: cleanText(input.color, 20) || existing?.color || DEFAULT_COLOR,
      tags: Array.isArray(input.tags)
        ? input.tags.map((tag) => cleanText(tag, 32)).filter(Boolean).slice(0, 12)
        : existing?.tags ?? [],
      favorite: input.favorite ?? existing?.favorite ?? false,
      keyId,
      fingerprint: existing?.fingerprint ?? null,
      lastConnectedAt: existing?.lastConnectedAt ?? null,
      createdAt: existing?.createdAt ?? now,
      updatedAt: now,
      passwordEnc,
      terminalBackground: resolveColor(input.terminalBackground, existing?.terminalBackground),
      terminalForeground: resolveColor(input.terminalForeground, existing?.terminalForeground),
      terminalSelection: resolveColor(input.terminalSelection, existing?.terminalSelection),
      terminalSelectionText: resolveColor(input.terminalSelectionText, existing?.terminalSelectionText)
    }

    if (host.protocol === 'ssh' && !host.username) {
      throw new Error('Informe o usuário SSH.')
    }
    if (host.protocol === 'ssh' && host.authMethod === 'key' && !host.keyId) {
      throw new Error('Selecione uma chave SSH ou escolha outro método de autenticação.')
    }

    if (existing) {
      const index = this.data.hosts.findIndex((item) => item.id === existing.id)
      this.data.hosts[index] = host
    } else {
      this.data.hosts.push(host)
    }
    this.save()
    return this.getPublicState()
  }

  removeHost(id: string): PublicState {
    this.data.hosts = this.data.hosts.filter((host) => host.id !== id)
    this.save()
    return this.getPublicState()
  }

  duplicateHost(id: string): PublicState {
    const source = this.data.hosts.find((host) => host.id === id)
    if (!source) throw new Error('Host não encontrado.')
    const now = Date.now()
    const copy: StoredHost = {
      ...source,
      id: crypto.randomUUID(),
      label: `${source.label} (cópia)`,
      favorite: false,
      lastConnectedAt: null,
      fingerprint: null,
      createdAt: now,
      updatedAt: now
    }
    this.data.hosts.push(copy)
    this.save()
    return this.getPublicState()
  }

  touchHost(id: string): PublicState {
    const host = this.data.hosts.find((item) => item.id === id)
    if (host) {
      host.lastConnectedAt = Date.now()
      this.save()
    }
    return this.getPublicState()
  }

  saveGroup(input: GroupInput): PublicState {
    const name = cleanText(input.name, 80)
    if (!name) throw new Error('Informe um nome para o grupo.')
    const existing = input.id ? this.data.groups.find((group) => group.id === input.id) : undefined
    if (input.id && !existing) throw new Error('Grupo não encontrado.')
    const now = Date.now()
    if (existing) {
      existing.name = name
      if (input.color) existing.color = cleanText(input.color, 20)
    } else {
      this.data.groups.push({
        id: crypto.randomUUID(),
        name,
        color: cleanText(input.color, 20) || DEFAULT_COLOR,
        createdAt: now
      })
    }
    this.save()
    return this.getPublicState()
  }

  removeGroup(id: string): PublicState {
    this.data.groups = this.data.groups.filter((group) => group.id !== id)
    for (const host of this.data.hosts) {
      if (host.groupId === id) host.groupId = null
    }
    this.save()
    return this.getPublicState()
  }

  saveKey(input: KeyInput): PublicState {
    const name = cleanText(input.name, 100)
    if (!name) throw new Error('Informe um nome para a chave.')
    const existing = input.id ? this.data.keys.find((key) => key.id === input.id) : undefined
    if (input.id && !existing) throw new Error('Chave não encontrada.')

    const privateKey = typeof input.privateKey === 'string' ? input.privateKey.trim() : ''
    if (!existing && !privateKey) throw new Error('Selecione ou cole o conteúdo da chave privada.')
    if (privateKey.length > 2_000_000) throw new Error('Arquivo de chave muito grande.')

    let type = existing?.type ?? 'desconhecida'
    let passphraseEnc = existing?.passphraseEnc
    let privateKeyEnc = existing?.privateKeyEnc
    let hash = existing?.hash

    if (privateKey) {
      let passphrase: string | undefined
      if (input.passphrase === null) passphrase = undefined
      else if (typeof input.passphrase === 'string' && input.passphrase.length > 0) passphrase = input.passphrase
      else if (existing?.passphraseEnc) passphrase = decrypt(existing.passphraseEnc)

      let parsed: ParsedKey | ParsedKey[] | Error
      try {
        const ssh2 = require('ssh2') as typeof import('ssh2')
        parsed = ssh2.utils.parseKey(privateKey, passphrase)
      } catch (error) {
        throw new Error(`Chave privada inválida: ${(error as Error).message}`)
      }
      if (parsed instanceof Error) {
        throw new Error(`Chave privada inválida: ${parsed.message}`)
      }
      const key = Array.isArray(parsed) ? parsed[0] : parsed
      type = (key as ParsedKey).type || 'desconhecida'
      privateKeyEnc = encrypt(privateKey)
      hash = keyHash(privateKey)

      if (input.passphrase === null) passphraseEnc = undefined
      else if (typeof input.passphrase === 'string' && input.passphrase.length > 0) {
        passphraseEnc = encrypt(input.passphrase)
      } else if (passphrase) {
        passphraseEnc = encrypt(passphrase)
      }
    }

    const now = Date.now()
    if (existing) {
      existing.name = name
      existing.type = type
      if (privateKeyEnc) existing.privateKeyEnc = privateKeyEnc
      existing.passphraseEnc = passphraseEnc
      existing.hash = hash
    } else {
      this.data.keys.push({
        id: crypto.randomUUID(),
        name,
        type,
        privateKeyEnc: privateKeyEnc as string,
        passphraseEnc,
        hash,
        createdAt: now
      })
    }
    this.save()
    return this.getPublicState()
  }

  removeKey(id: string): PublicState {
    this.data.keys = this.data.keys.filter((key) => key.id !== id)
    for (const host of this.data.hosts) {
      if (host.keyId === id) {
        host.keyId = null
        if (host.authMethod === 'key') {
          host.authMethod = host.passwordEnc ? 'password' : 'agent'
        }
      }
    }
    this.save()
    return this.getPublicState()
  }

  saveSnippet(input: SnippetInput): PublicState {
    const name = cleanText(input.name, 100)
    const command = typeof input.command === 'string' ? input.command.slice(0, 20000) : ''
    if (!name) throw new Error('Informe um nome para o snippet.')
    if (!command.trim()) throw new Error('Digite o comando do snippet.')
    const existing = input.id ? this.data.snippets.find((snippet) => snippet.id === input.id) : undefined
    if (input.id && !existing) throw new Error('Snippet não encontrado.')
    if (existing) {
      existing.name = name
      existing.command = command
    } else {
      this.data.snippets.push({
        id: crypto.randomUUID(),
        name,
        command,
        createdAt: Date.now()
      })
    }
    this.save()
    return this.getPublicState()
  }

  removeSnippet(id: string): PublicState {
    this.data.snippets = this.data.snippets.filter((snippet) => snippet.id !== id)
    this.save()
    return this.getPublicState()
  }

  getHostCredentials(hostId: string): HostCredentials {
    const host = this.data.hosts.find((item) => item.id === hostId)
    if (!host) throw new Error('Host não encontrado.')
    const credentials: HostCredentials = { host }
    if (host.passwordEnc) credentials.password = decrypt(host.passwordEnc)
    if (host.keyId) {
      const key = this.data.keys.find((item) => item.id === host.keyId)
      if (key) {
        credentials.key = {
          privateKey: decrypt(key.privateKeyEnc),
          passphrase: key.passphraseEnc ? decrypt(key.passphraseEnc) : undefined
        }
      }
    }
    return credentials
  }

  getAllKeyCredentials(): Array<{ privateKey: string; passphrase?: string }> {
    const result: Array<{ privateKey: string; passphrase?: string }> = []
    for (const key of this.data.keys) {
      try {
        result.push({
          privateKey: decrypt(key.privateKeyEnc),
          passphrase: key.passphraseEnc ? decrypt(key.passphraseEnc) : undefined
        })
      } catch {
        // chave ilegível: ignora na tentativa automática
      }
    }
    return result
  }

  getKeyCredentials(keyId: string): { privateKey: string; passphrase?: string } | null {
    const key = this.data.keys.find((item) => item.id === keyId)
    if (!key) return null
    return {
      privateKey: decrypt(key.privateKeyEnc),
      passphrase: key.passphraseEnc ? decrypt(key.passphraseEnc) : undefined
    }
  }

  updateFingerprint(hostId: string, fingerprint: string): void {
    const host = this.data.hosts.find((item) => item.id === hostId)
    if (host) {
      host.fingerprint = fingerprint
      host.updatedAt = Date.now()
      this.save()
    }
  }

  getSuggestedLogName(label: string): string {
    const stamp = new Date()
    const pad = (value: number): string => String(value).padStart(2, '0')
    const date = `${stamp.getFullYear()}-${pad(stamp.getMonth() + 1)}-${pad(stamp.getDate())}`
    const time = `${pad(stamp.getHours())}-${pad(stamp.getMinutes())}-${pad(stamp.getSeconds())}`
    const name = sanitizeFilename(label) || 'sessao'
    return `${name}_${date}_${time}.txt`
  }
}
