import type { ITheme } from '@xterm/xterm'
import type { AccentName, ConnectionStatus, Host, HostInput, Settings, ThemeName } from '@shared/types'
import { ACCENT_COLORS, DEFAULT_ACCENT } from '@shared/types'
import { api } from './api'

export function cn(...values: Array<string | false | null | undefined>): string {
  return values.filter(Boolean).join(' ')
}

export const HOST_COLORS = [
  '#8b7cff',
  '#4f8cff',
  '#2dd4bf',
  '#3ddc97',
  '#ffa94d',
  '#ff6b8a',
  '#c792ea',
  '#8d97ab'
]

export const THEMES: Array<{ id: ThemeName; label: string; description: string; preview: string[] }> = [
  { id: 'dark', label: 'Escuro', description: 'Padrão do Avelog', preview: ['#0b0e14', '#151b25', '#8b7cff'] },
  { id: 'midnight', label: 'Meia-noite', description: 'Preto profundo', preview: ['#05070c', '#10141c', '#4f8cff'] },
  { id: 'graphite', label: 'Grafite', description: 'Cinza escuro neutro', preview: ['#060606', '#121212', '#9aa0a6'] },
  { id: 'ocean', label: 'Oceano', description: 'Azul profundo', preview: ['#061018', '#0d2030', '#4f8cff'] },
  { id: 'forest', label: 'Floresta', description: 'Verde profundo', preview: ['#071009', '#0f2114', '#3ddc97'] },
  { id: 'light', label: 'Claro', description: 'Para ambientes claros', preview: ['#eef1f7', '#ffffff', '#6d5cff'] }
]

export const FONTS: Array<{ id: string; label: string; stack: string }> = [
  { id: 'Cascadia Mono', label: 'Cascadia Mono', stack: '"Cascadia Mono", "Cascadia Code", Consolas, monospace' },
  { id: 'Consolas', label: 'Consolas', stack: 'Consolas, "Courier New", monospace' },
  { id: 'JetBrains Mono', label: 'JetBrains Mono', stack: '"JetBrains Mono", Consolas, monospace' },
  { id: 'Fira Code', label: 'Fira Code', stack: '"Fira Code", Consolas, monospace' },
  { id: 'Lucida Console', label: 'Lucida Console', stack: '"Lucida Console", Monaco, monospace' },
  { id: 'Courier New', label: 'Courier New', stack: '"Courier New", monospace' }
]

export function fontStack(family: string): string {
  return FONTS.find((font) => font.id === family)?.stack ?? `"${family}", Consolas, monospace`
}

function parseHex(hex: string): [number, number, number] | null {
  const value = hex.replace('#', '')
  if (!/^[0-9a-f]{6}$/i.test(value)) return null
  return [
    Number.parseInt(value.slice(0, 2), 16),
    Number.parseInt(value.slice(2, 4), 16),
    Number.parseInt(value.slice(4, 6), 16)
  ]
}

/** Aceita tanto um hexadecimal quanto os nomes antigos salvos no cofre. */
export function accentColor(accent: string): string {
  const value = (accent ?? '').trim().toLowerCase()
  if (/^#[0-9a-f]{6}$/i.test(value)) return value
  return ACCENT_COLORS[value as AccentName] ?? DEFAULT_ACCENT
}

function shadeHex(hex: string, amount: number): string {
  const rgb = parseHex(hex)
  if (!rgb) return hex
  const target = amount < 0 ? 0 : 255
  const ratio = Math.min(1, Math.abs(amount))
  return `#${rgb
    .map((channel) =>
      Math.round(channel + (target - channel) * ratio)
        .toString(16)
        .padStart(2, '0')
    )
    .join('')}`
}

function relativeLuminance(hex: string): number {
  const rgb = parseHex(hex)
  if (!rgb) return 0
  const [red, green, blue] = rgb.map((channel) => {
    const value = channel / 255
    return value <= 0.03928 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4
  })
  return 0.2126 * red + 0.7152 * green + 0.0722 * blue
}

/** Escolhe o texto com maior contraste sobre a cor de destaque. */
function contrastColor(hex: string): string {
  const luminance = relativeLuminance(hex)
  const dark = '#0b1220'
  const darkLuminance = relativeLuminance(dark)
  const whiteContrast = 1.05 / (luminance + 0.05)
  const darkContrast = (luminance + 0.05) / (darkLuminance + 0.05)
  return darkContrast > whiteContrast ? dark : '#ffffff'
}

function hexToRgba(hex: string, alpha: number): string {
  const rgb = parseHex(hex) ?? [139, 124, 255]
  return `rgba(${rgb[0]}, ${rgb[1]}, ${rgb[2]}, ${alpha})`
}

function blendHex(foreground: string, background: string, alpha: number): string {
  const foregroundRgb = parseHex(foreground) ?? [139, 124, 255]
  const backgroundRgb = parseHex(background) ?? [8, 11, 16]
  const mix = (foregroundChannel: number, backgroundChannel: number): string =>
    Math.round(foregroundChannel * alpha + backgroundChannel * (1 - alpha))
      .toString(16)
      .padStart(2, '0')
  return `#${mix(foregroundRgb[0], backgroundRgb[0])}${mix(foregroundRgb[1], backgroundRgb[1])}${mix(
    foregroundRgb[2],
    backgroundRgb[2]
  )}`
}

/** Cores padrão do terminal para o tema, antes das personalizações. */
export function terminalBaseTheme(theme: ThemeName, accentName: string = DEFAULT_ACCENT): ITheme {
  const accent = accentColor(accentName)

  if (theme === 'light') {
    return {
      background: '#fbfcfe',
      foreground: '#24292f',
      cursor: accent,
      cursorAccent: '#fbfcfe',
      selectionBackground: hexToRgba(accent, 0.24),
      black: '#24292f',
      red: '#cf222e',
      green: '#5f7d5a',
      yellow: '#9a6700',
      blue: '#0969da',
      magenta: '#8250df',
      cyan: '#1b7c83',
      white: '#6e7781',
      brightBlack: '#57606a',
      brightRed: '#a40e26',
      brightGreen: '#5f7d5a',
      brightYellow: '#bf8700',
      brightBlue: '#218bff',
      brightMagenta: '#a475f9',
      brightCyan: '#3192aa',
      brightWhite: '#8c959f'
    }
  }

  const backgrounds: Record<Exclude<ThemeName, 'light'>, string> = {
    dark: '#080b10',
    midnight: '#030509',
    graphite: '#020202',
    ocean: '#030b12',
    forest: '#030a05'
  }
  const foregrounds: Record<Exclude<ThemeName, 'light'>, string> = {
    dark: '#d7dce6',
    midnight: '#d7dce6',
    graphite: '#dedede',
    ocean: '#d6e4ef',
    forest: '#d8e6dc'
  }
  const background = backgrounds[theme]
  return {
    background,
    foreground: foregrounds[theme],
    cursor: accent,
    cursorAccent: background,
    selectionBackground: hexToRgba(accent, 0.32),
    black: '#1b2230',
    red: '#ff6b6b',
    green: '#9db38f',
    yellow: '#ffd166',
    blue: '#5b9dff',
    magenta: '#c792ea',
    cyan: '#4dd0e1',
    white: '#e6e9ef',
    brightBlack: '#5c667a',
    brightRed: '#ff8a8a',
    brightGreen: '#9db38f',
    brightYellow: '#ffe08a',
    brightBlue: '#82b6ff',
    brightMagenta: '#dbb3ff',
    brightCyan: '#7be0ec',
    brightWhite: '#ffffff'
  }
}

/** Cor opaca que representa a seleção translúcida padrão do tema. */
export function selectionFallbackColor(theme: ThemeName, accent: string): string {
  const base = terminalBaseTheme(theme, accent)
  return blendHex(accentColor(accent), base.background ?? '#080b10', theme === 'light' ? 0.24 : 0.32)
}

export function terminalTheme(settings: Settings): ITheme {
  const base = terminalBaseTheme(settings.theme, settings.accent)
  const background = settings.terminalBackground ?? base.background
  return {
    ...base,
    background,
    foreground: settings.terminalForeground ?? base.foreground,
    selectionBackground: settings.terminalSelection ?? base.selectionBackground,
    selectionForeground: settings.terminalSelectionText ?? undefined,
    cursorAccent: background
  }
}

export function applyAppearance(settings: Settings): void {
  const root = document.documentElement
  const accent = accentColor(settings.accent)
  root.dataset.theme = settings.theme
  root.dataset.accent = 'custom'
  root.style.setProperty('--accent', accent)
  root.style.setProperty('--accent-2', shadeHex(accent, -0.16))
  root.style.setProperty('--accent-contrast', contrastColor(accent))
  root.style.setProperty(
    '--accent-text',
    settings.theme === 'light'
      ? `color-mix(in srgb, ${accent} 45%, #0b1220)`
      : relativeLuminance(accent) < 0.2
        ? `color-mix(in srgb, ${accent} 68%, white)`
        : accent
  )
  if (settings.terminalBackground) root.style.setProperty('--terminal-bg', settings.terminalBackground)
  else root.style.removeProperty('--terminal-bg')

  const overlays: Record<ThemeName, { color: string; symbolColor: string }> = {
    dark: { color: '#0b0e14', symbolColor: '#c3c9d4' },
    midnight: { color: '#05070c', symbolColor: '#b8c0cf' },
    graphite: { color: '#060606', symbolColor: '#cfcfcf' },
    ocean: { color: '#061018', symbolColor: '#bcd1e0' },
    forest: { color: '#071009', symbolColor: '#bfd4c5' },
    light: { color: '#eef1f7', symbolColor: '#3b4252' }
  }
  api.ui.setTitleBar(overlays[settings.theme] ?? overlays.dark)
}

export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return '0 KB'
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`
}

export function formatDuration(ms: number): string {
  const total = Math.max(0, Math.floor(ms / 1000))
  const hours = Math.floor(total / 3600)
  const minutes = Math.floor((total % 3600) / 60)
  const seconds = total % 60
  const pad = (value: number): string => String(value).padStart(2, '0')
  return hours > 0 ? `${pad(hours)}:${pad(minutes)}:${pad(seconds)}` : `${pad(minutes)}:${pad(seconds)}`
}

export function formatRelative(timestamp: number | null): string {
  if (!timestamp) return 'nunca'
  const diff = Date.now() - timestamp
  if (diff < 60_000) return 'agora'
  if (diff < 3_600_000) return `há ${Math.floor(diff / 60_000)} min`
  if (diff < 86_400_000) return `há ${Math.floor(diff / 3_600_000)} h`
  if (diff < 172_800_000) return 'ontem'
  return new Intl.DateTimeFormat('pt-BR', { day: '2-digit', month: 'short' }).format(timestamp)
}

export function protocolLabel(protocol: 'ssh' | 'telnet'): string {
  return protocol === 'ssh' ? 'SSH' : 'Telnet'
}

export function statusLabel(status: ConnectionStatus): string {
  switch (status) {
    case 'connecting':
      return 'Conectando…'
    case 'connected':
      return 'Conectado'
    case 'error':
      return 'Erro'
    default:
      return 'Desconectado'
  }
}

export function errorMessage(error: unknown): string {
  const raw = error instanceof Error ? error.message : String(error)
  const marker = 'Error: '
  const index = raw.lastIndexOf(marker)
  return index >= 0 ? raw.slice(index + marker.length) : raw
}

export function truncate(value: string, length: number): string {
  if (value.length <= length) return value
  return `${value.slice(0, Math.max(0, length - 1))}…`
}

export function hostToInput(host: Host): HostInput {
  return {
    id: host.id,
    label: host.label,
    address: host.address,
    port: host.port,
    protocol: host.protocol,
    username: host.username,
    authMethod: host.authMethod,
    keyId: host.keyId,
    groupId: host.groupId,
    color: host.color,
    tags: host.tags,
    favorite: host.favorite
  }
}
