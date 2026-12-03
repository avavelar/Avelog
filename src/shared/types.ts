export type Protocol = 'ssh' | 'telnet'
export type ConnectionStatus = 'connecting' | 'connected' | 'disconnected' | 'error'
export const THEME_NAMES = [
  'dark',
  'midnight',
  'graphite',
  'graphite-light',
  'ocean',
  'forest',
  'nebula',
  'sunset',
  'rose',
  'coffee',
  'light',
  'paper'
] as const
export type ThemeName = (typeof THEME_NAMES)[number]
export const ACCENT_NAMES = [
  'violet',
  'blue',
  'sky',
  'cyan',
  'teal',
  'green',
  'lime',
  'yellow',
  'orange',
  'red',
  'rose',
  'pink',
  'indigo',
  'navy',
  'emerald',
  'forest',
  'olive',
  'bronze',
  'maroon',
  'burgundy',
  'plum',
  'slate'
] as const
export type AccentName = (typeof ACCENT_NAMES)[number]
export const ACCENT_COLORS: Record<AccentName, string> = {
  violet: '#8b7cff',
  blue: '#4f8cff',
  sky: '#38bdf8',
  cyan: '#22d3ee',
  teal: '#2dd4bf',
  green: '#3ddc97',
  lime: '#a3e635',
  yellow: '#facc15',
  orange: '#ffa94d',
  red: '#ff6b6b',
  rose: '#ff6b8a',
  pink: '#ff6bb5',
  indigo: '#6366f1',
  navy: '#3b5bdb',
  emerald: '#0e8a63',
  forest: '#2f855a',
  olive: '#6b7f2a',
  bronze: '#a86a1f',
  maroon: '#9b2c2c',
  burgundy: '#9d174d',
  plum: '#7c3aed',
  slate: '#64748b'
}
export const DEFAULT_ACCENT = ACCENT_COLORS.violet
export type CursorStyle = 'block' | 'bar' | 'underline'
export type AuthMethod = 'auto' | 'password' | 'key' | 'agent'
export type TerminalAction = 'copy' | 'paste' | 'selectAll' | 'clear'

export const TERMINAL_COLOR_KEYS = [
  'terminalBackground',
  'terminalForeground',
  'terminalSelection',
  'terminalSelectionText'
] as const
export type TerminalColorKey = (typeof TERMINAL_COLOR_KEYS)[number]
export type TerminalColors = Record<TerminalColorKey, string | null>

export interface Group {
  id: string
  name: string
  color: string
  createdAt: number
}

export interface Host extends TerminalColors {
  id: string
  label: string
  address: string
  port: number
  protocol: Protocol
  username: string
  authMethod: AuthMethod
  groupId: string | null
  color: string
  tags: string[]
  favorite: boolean
  hasPassword: boolean
  keyId: string | null
  fingerprint: string | null
  lastConnectedAt: number | null
  createdAt: number
  updatedAt: number
}

export interface SshKeyInfo {
  id: string
  name: string
  type: string
  hasPassphrase: boolean
  createdAt: number
}

export interface Snippet {
  id: string
  name: string
  command: string
  createdAt: number
}

export interface Settings {
  theme: ThemeName
  accent: string
  fontFamily: string
  fontSize: number
  cursorStyle: CursorStyle
  scrollback: number
  copyOnSelect: boolean
  defaultLogDir: string | null
  terminalBackground: string | null
  terminalForeground: string | null
  terminalSelection: string | null
  terminalSelectionText: string | null
}

export interface PublicState {
  hosts: Host[]
  groups: Group[]
  keys: SshKeyInfo[]
  snippets: Snippet[]
  settings: Settings
}

export interface AppInfo {
  version: string
  dataDir: string
  portable: boolean
  logsDir: string
}

export interface HostInput extends Partial<TerminalColors> {
  id?: string
  label: string
  address: string
  port: number
  protocol: Protocol
  username?: string
  authMethod?: AuthMethod
  password?: string | null
  keyId?: string | null
  groupId?: string | null
  color?: string
  tags?: string[]
  favorite?: boolean
}

export interface GroupInput {
  id?: string
  name: string
  color?: string
}

export interface KeyInput {
  id?: string
  name: string
  privateKey?: string
  passphrase?: string | null
}

export interface SnippetInput {
  id?: string
  name: string
  command: string
}

export type SettingsInput = Partial<Settings>

export interface ConnectionRequest {
  id: string
  hostId?: string | null
  protocol: Protocol
  address: string
  port: number
  username?: string
  authMethod?: AuthMethod
  password?: string | null
  keyId?: string | null
  label: string
  cols: number
  rows: number
}

export interface ConnectionStatusEvent {
  id: string
  status: ConnectionStatus
  message?: string
}

export interface ConnectionDataEvent {
  id: string
  data: Uint8Array
}

export interface ConnectionExitEvent {
  id: string
  code?: number
  message?: string
}

export interface HostKeyRequest {
  requestId: string
  connectionId: string
  host: string
  port: number
  algorithm: string
  fingerprint: string
  changed: boolean
  previousFingerprint: string | null
}

export interface LogStateEvent {
  connectionId: string
  active: boolean
  path?: string
  bytes?: number
  startedAt?: number
  reason?: 'started' | 'stopped' | 'closed' | 'error'
  error?: string
}

export interface StartLogResult {
  ok: boolean
  path?: string
  error?: string
}

export interface StopLogResult {
  ok: boolean
  path?: string
  bytes?: number
  error?: string
}

export interface ReadFileResult {
  name: string
  content: string
}

export interface ConnectResult {
  ok: boolean
  error?: string
}

export interface AvelogApi {
  app: {
    info: () => Promise<AppInfo>
    openExternal: (url: string) => Promise<void>
    showDataFolder: () => Promise<void>
  }
  state: {
    get: () => Promise<PublicState>
    saveSettings: (settings: SettingsInput) => Promise<PublicState>
  }
  hosts: {
    save: (input: HostInput) => Promise<PublicState>
    remove: (id: string) => Promise<PublicState>
    duplicate: (id: string) => Promise<PublicState>
    touch: (id: string) => Promise<PublicState>
  }
  groups: {
    save: (input: GroupInput) => Promise<PublicState>
    remove: (id: string) => Promise<PublicState>
  }
  keys: {
    save: (input: KeyInput) => Promise<PublicState>
    remove: (id: string) => Promise<PublicState>
    readFile: () => Promise<ReadFileResult | null>
  }
  snippets: {
    save: (input: SnippetInput) => Promise<PublicState>
    remove: (id: string) => Promise<PublicState>
  }
  connections: {
    connect: (request: ConnectionRequest) => Promise<ConnectResult>
    write: (id: string, data: string) => void
    resize: (id: string, cols: number, rows: number) => void
    disconnect: (id: string) => void
    respondHostKey: (requestId: string, accept: boolean) => void
  }
  logging: {
    start: (connectionId: string) => Promise<StartLogResult>
    stop: (connectionId: string) => Promise<StopLogResult>
    reveal: (path: string) => void
    chooseDirectory: () => Promise<string | null>
  }
  ui: {
    showTerminalMenu: (hasSelection: boolean) => void
    setTitleBar: (colors: { color: string; symbolColor: string }) => void
  }
  clipboard: {
    write: (text: string) => void
    read: () => Promise<string>
  }
  events: {
    onData: (callback: (event: ConnectionDataEvent) => void) => () => void
    onStatus: (callback: (event: ConnectionStatusEvent) => void) => () => void
    onExit: (callback: (event: ConnectionExitEvent) => void) => () => void
    onHostKey: (callback: (event: HostKeyRequest) => void) => () => void
    onLogState: (callback: (event: LogStateEvent) => void) => () => void
    onTerminalAction: (callback: (action: TerminalAction) => void) => () => void
  }
}
