import { memo, useEffect, useRef, useState } from 'react'
import { Terminal } from '@xterm/xterm'
import { FitAddon } from '@xterm/addon-fit'
import { SearchAddon } from '@xterm/addon-search'
import { WebLinksAddon } from '@xterm/addon-web-links'
import { WebglAddon } from '@xterm/addon-webgl'
import {
  ChevronDown,
  ChevronUp,
  Columns2,
  Eraser,
  GripVertical,
  KeyRound,
  Pencil,
  RefreshCw,
  Rows2,
  Search,
  Square,
  X
} from 'lucide-react'
import type { Settings } from '@shared/types'
import { api } from '@renderer/lib/api'
import {
  finishConnectionTransfer,
  isConnectionTransferring,
  saveTerminalSnapshot,
  takeTerminalSnapshot
} from '@renderer/lib/transferRegistry'
import { useStore, type PaneState, type TabState } from '@renderer/store/useStore'
import { registerTerminal } from '@renderer/lib/terminalRegistry'
import {
  cn,
  fontStack,
  formatDuration,
  hostTerminalTheme,
  protocolLabel,
  statusLabel
} from '@renderer/lib/utils'

interface TerminalPaneProps {
  tab: TabState
  pane: PaneState
  active: boolean
  dropTarget?: boolean
}

const DEFAULT_SETTINGS: Settings = {
  theme: 'dark',
  accent: 'violet',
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

function terminalSnapshot(term: Terminal): string {
  const buffer = term.buffer.active
  const start = Math.max(0, buffer.length - 2000)
  const lines: string[] = []
  for (let index = start; index < buffer.length; index += 1) {
    lines.push(buffer.getLine(index)?.translateToString(true) ?? '')
  }
  while (lines.length > 0 && !lines[0].trim()) lines.shift()
  while (lines.length > 0 && !lines[lines.length - 1].trim()) lines.pop()
  return lines.join('\r\n')
}

function TerminalPaneView({ tab, pane, active, dropTarget }: TerminalPaneProps): React.JSX.Element {
  const settings = useStore((state) => state.data?.settings) ?? DEFAULT_SETTINGS
  const openHostModal = useStore((state) => state.openHostModal)
  const host = useStore((state) =>
    pane.hostId ? state.data?.hosts.find((item) => item.id === pane.hostId) : undefined
  )
  const promptPasswordForHost = useStore((state) => state.promptPasswordForHost)

  const containerRef = useRef<HTMLDivElement>(null)
  const termRef = useRef<Terminal | null>(null)
  const fitRef = useRef<FitAddon | null>(null)
  const searchRef = useRef<SearchAddon | null>(null)
  const searchInputRef = useRef<HTMLInputElement>(null)
  const reconnectRef = useRef<(() => void) | null>(null)
  const settingsRef = useRef(settings)
  const paneRef = useRef(pane)
  const activeRef = useRef(active)

  const [searchOpen, setSearchOpen] = useState(false)
  const [searchText, setSearchText] = useState('')
  const [elapsed, setElapsed] = useState(0)
  const [bannerDismissed, setBannerDismissed] = useState(false)

  settingsRef.current = settings
  paneRef.current = pane
  activeRef.current = active

  useEffect(() => {
    const container = containerRef.current
    if (!container) return

    const initialSettings = settingsRef.current
    const term = new Terminal({
      fontFamily: fontStack(initialSettings.fontFamily),
      fontSize: initialSettings.fontSize,
      fontWeight: '400',
      fontWeightBold: '400',
      lineHeight: 1.15,
      letterSpacing: 0,
      cursorStyle: initialSettings.cursorStyle,
      cursorBlink: true,
      scrollback: initialSettings.scrollback,
      theme: hostTerminalTheme(initialSettings, host),
      allowProposedApi: true,
      macOptionIsMeta: true,
      rightClickSelectsWord: false,
      smoothScrollDuration: 80,
      drawBoldTextInBrightColors: true
    })

    const fit = new FitAddon()
    const search = new SearchAddon()
    term.loadAddon(fit)
    term.loadAddon(search)
    term.loadAddon(
      new WebLinksAddon((_event, uri) => {
        void api.app.openExternal(uri)
      })
    )

    term.open(container)

    const transferred = isConnectionTransferring(pane.connectionId)
    const snapshot = takeTerminalSnapshot(pane.connectionId)
    if (snapshot) term.write(snapshot)

    try {
      const webgl = new WebglAddon()
      webgl.onContextLoss(() => webgl.dispose())
      term.loadAddon(webgl)
    } catch {
      // fallback para o renderer DOM
    }

    termRef.current = term
    fitRef.current = fit
    searchRef.current = search

    try {
      fit.fit()
    } catch {
      // container ainda sem dimensões
    }

    void document.fonts.ready.then(() => {
      try {
        fit.fit()
      } catch {
        // ignora
      }
    })

    let copyTimer: number | undefined
    const disposables = [
      term.onData((data) => api.connections.write(pane.connectionId, data)),
      term.onResize(({ cols, rows }) => api.connections.resize(pane.connectionId, cols, rows)),
      term.onSelectionChange(() => {
        if (!settingsRef.current.copyOnSelect) return
        window.clearTimeout(copyTimer)
        copyTimer = window.setTimeout(() => {
          const selection = term.getSelection()
          if (selection) api.clipboard.write(selection)
        }, 140)
      })
    ]

    term.attachCustomKeyEventHandler((event) => {
      if (event.type !== 'keydown') return true
      const key = event.key.toLowerCase()
      if (event.ctrlKey && event.shiftKey && key === 'c') {
        const selection = term.getSelection()
        if (selection) api.clipboard.write(selection)
        event.preventDefault()
        return false
      }
      if (event.ctrlKey && event.shiftKey && key === 'v') {
        event.preventDefault()
        void api.clipboard.read().then((text) => {
          if (text) term.paste(text)
        })
        return false
      }
      if (event.ctrlKey && event.shiftKey && key === 'f') {
        event.preventDefault()
        setSearchOpen(true)
        return false
      }
      return true
    })

    const offData = api.events.onData((event) => {
      if (event.id !== pane.connectionId) return
      term.write(event.data)
    })

    const offExit = api.events.onExit((event) => {
      if (event.id !== pane.connectionId) return
      const message = event.message ?? 'Conexão encerrada.'
      term.write(`\r\n\x1b[90m[${message}]\x1b[0m\r\n`)
    })

    const startConnection = async (reset = false): Promise<void> => {
      const current = paneRef.current
      if (reset) term.reset()
      useStore.getState().updateConnection(current.connectionId, {
        status: 'connecting',
        statusMessage: undefined
      })
      try {
        fit.fit()
      } catch {
        // ignora
      }

      const result = await api.connections.connect({
        id: current.connectionId,
        hostId: current.hostId,
        protocol: current.protocol,
        address: current.address,
        port: current.port,
        username: current.username,
        authMethod: current.authMethod,
        password: current.passwordOverride ?? null,
        keyId: current.keyId,
        label: current.title,
        cols: term.cols,
        rows: term.rows
      })

      if (!result.ok) {
        useStore.getState().updateConnection(current.connectionId, {
          status: 'error',
          statusMessage: result.error
        })
      }
    }

    reconnectRef.current = () => {
      setBannerDismissed(false)
      void startConnection(true)
    }

    const unregister = registerTerminal(pane.connectionId, {
      copy: () => {
        const selection = term.getSelection()
        if (selection) api.clipboard.write(selection)
      },
      paste: async () => {
        const text = await api.clipboard.read()
        if (text) term.paste(text)
      },
      selectAll: () => term.selectAll(),
      clear: () => term.clear(),
      focus: () => term.focus(),
      hasSelection: () => term.hasSelection()
    })

    let raf = 0
    const observer = new ResizeObserver(() => {
      window.cancelAnimationFrame(raf)
      raf = window.requestAnimationFrame(() => {
        try {
          fit.fit()
        } catch {
          // ignora
        }
      })
    })
    observer.observe(container)

    if (transferred) {
      // O painel mudou de aba: preserva o estado atual (inclusive erro ou
      // desconexão) e só conclui a transferência da conexão.
      window.setTimeout(() => finishConnectionTransfer(pane.connectionId), 0)
    } else {
      void startConnection()
    }
    if (activeRef.current) term.focus()

    return () => {
      observer.disconnect()
      window.cancelAnimationFrame(raf)
      window.clearTimeout(copyTimer)
      offData()
      offExit()
      for (const disposable of disposables) disposable.dispose()
      unregister()
      if (isConnectionTransferring(pane.connectionId)) {
        const snapshotText = terminalSnapshot(term)
        if (snapshotText) saveTerminalSnapshot(pane.connectionId, snapshotText)
      } else {
        api.connections.disconnect(pane.connectionId)
      }
      reconnectRef.current = null
      termRef.current = null
      fitRef.current = null
      searchRef.current = null
      term.dispose()
    }
    // O terminal é criado uma única vez por conexão.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [pane.connectionId])

  useEffect(() => {
    const term = termRef.current
    if (!term) return
    term.options.fontFamily = fontStack(settings.fontFamily)
    term.options.fontSize = settings.fontSize
    term.options.cursorStyle = settings.cursorStyle
    term.options.scrollback = settings.scrollback
    term.options.theme = hostTerminalTheme(settings, host)
    window.requestAnimationFrame(() => {
      try {
        fitRef.current?.fit()
      } catch {
        // ignora
      }
    })
  }, [settings, host])

  useEffect(() => {
    if (!active || pane.status !== 'connected') return
    const term = termRef.current
    if (!term) return
    const raf = window.requestAnimationFrame(() => {
      try {
        fitRef.current?.fit()
      } catch {
        // ignora
      }
      // Não rouba o foco durante o arrasto de abas ou painéis: o foco só é
      // devolvido ao terminal quando a sessão fica ativa sem arrasto em curso.
      const state = useStore.getState()
      if (state.draggingPane || state.draggingTabId) return
      if (termRef.current === term) term.focus()
    })
    return () => window.cancelAnimationFrame(raf)
  }, [active, pane.status])

  useEffect(() => {
    if (pane.status === 'connected' || pane.status === 'connecting') setBannerDismissed(false)
  }, [pane.status])

  useEffect(() => {
    if (!pane.log) {
      setElapsed(0)
      return
    }
    const update = (): void => setElapsed(Date.now() - (pane.log?.startedAt ?? Date.now()))
    update()
    const timer = window.setInterval(update, 1000)
    return () => window.clearInterval(timer)
  }, [pane.log?.path, pane.log?.startedAt])

  useEffect(() => {
    if (!searchOpen) return
    window.requestAnimationFrame(() => {
      searchInputRef.current?.focus()
      searchInputRef.current?.select()
    })
  }, [searchOpen])

  useEffect(() => {
    const handler = (): void => {
      if (!activeRef.current) return
      setSearchOpen((open) => {
        const next = !open
        if (!next) {
          searchRef.current?.clearDecorations()
          termRef.current?.focus()
        }
        return next
      })
    }
    window.addEventListener('avelog:toggle-search', handler)
    return () => window.removeEventListener('avelog:toggle-search', handler)
  }, [])

  const runSearch = (value: string, direction: 'next' | 'prev', incremental = false): void => {
    const search = searchRef.current
    if (!search) return
    if (!value) {
      search.clearDecorations()
      return
    }
    if (direction === 'next') search.findNext(value, { incremental, caseSensitive: false })
    else search.findPrevious(value, { incremental, caseSensitive: false })
  }

  const closeSearch = (): void => {
    setSearchOpen(false)
    setSearchText('')
    searchRef.current?.clearDecorations()
    termRef.current?.focus()
  }

  const reconnect = (): void => {
    reconnectRef.current?.()
  }

  const showBanner =
    !bannerDismissed && (pane.status === 'error' || pane.status === 'disconnected') && Boolean(pane.statusMessage)

  const startPaneDrag = (event: React.DragEvent<HTMLDivElement>): void => {
    if (tab.panes.length < 2) return
    event.dataTransfer.effectAllowed = 'move'
    event.dataTransfer.setData('text/plain', pane.id)
    useStore.getState().setActivePane(tab.id, pane.id)
    useStore.getState().setDraggingPane({ tabId: tab.id, paneId: pane.id })
  }

  return (
    <section
      className={cn('pane', active && 'active', dropTarget && 'drop-target')}
      data-pane-id={pane.id}
      style={host?.terminalBackground ? { background: host.terminalBackground } : undefined}
      onMouseDown={() => {
        if (!active) useStore.getState().setActivePane(tab.id, pane.id)
      }}
    >
      <header className="pane-header">
        <div
          className={cn('pane-heading', tab.panes.length > 1 && 'draggable')}
          draggable={tab.panes.length > 1}
          title={tab.panes.length > 1 ? 'Arraste para mover ou juntar painéis' : undefined}
          onDragStart={startPaneDrag}
          onDragEnd={() => useStore.getState().setDraggingPane(null)}
        >
          {tab.panes.length > 1 ? <GripVertical size={12} className="pane-grip" /> : null}
          <span className={cn('status-dot', pane.status)} />
          <span className="pane-protocol">{protocolLabel(pane.protocol)}</span>
          <span className={cn('pane-title', pane.status === 'connected' && 'connected')}>{pane.title}</span>
          <span className="pane-address">
            {pane.username ? `${pane.username}@` : ''}
            {pane.address}:{pane.port}
          </span>
          <span className={cn('pane-status-text', pane.status)}>{statusLabel(pane.status)}</span>
        </div>

        <div className="pane-actions">
          {pane.log ? (
            <span className="rec-chip" title={pane.log.path}>
              <span className="rec-pulse" />
              {formatDuration(elapsed)}
            </span>
          ) : null}

          <button
            type="button"
            className={cn('pane-action record-action', pane.log && 'recording')}
            title={pane.log ? 'Parar gravação (Ctrl+Shift+L)' : 'Gravar sessão em .txt (Ctrl+Shift+L)'}
            disabled={!pane.log && pane.status !== 'connected'}
            onClick={() => void useStore.getState().toggleLog(pane.connectionId)}
          >
            <Square size={11} fill="currentColor" />
          </button>
          <button
            type="button"
            className={cn('pane-action', searchOpen && 'active')}
            title="Buscar no terminal (Ctrl+Shift+F)"
            onClick={() => setSearchOpen((open) => !open)}
          >
            <Search size={14} />
          </button>
          <button
            type="button"
            className="pane-action"
            title="Limpar terminal"
            onClick={() => termRef.current?.clear()}
          >
            <Eraser size={14} />
          </button>
          <button
            type="button"
            className="pane-action"
            title="Dividir à direita"
            onClick={() => useStore.getState().splitPaneAt(tab.id, pane.id, 'right')}
          >
            <Columns2 size={14} />
          </button>
          <button
            type="button"
            className="pane-action"
            title="Dividir abaixo"
            onClick={() => useStore.getState().splitPaneAt(tab.id, pane.id, 'bottom')}
          >
            <Rows2 size={14} />
          </button>
          {pane.status === 'error' || pane.status === 'disconnected' ? (
            <button type="button" className="pane-action" title="Reconectar" onClick={reconnect}>
              <RefreshCw size={14} />
            </button>
          ) : null}
          <button
            type="button"
            className="pane-action"
            title="Fechar painel"
            onClick={() => useStore.getState().closePane(tab.id, pane.id)}
          >
            <X size={14} />
          </button>
        </div>
      </header>

      <div
        className="terminal-host"
        ref={containerRef}
        onContextMenu={(event) => {
          event.preventDefault()
          useStore.getState().setActivePane(tab.id, pane.id)
          const term = termRef.current
          if (!term) return
          // Clique direito cola direto, como em terminais tradicionais.
          // Shift/Ctrl + clique direito mantém o menu de copiar e limpar.
          if (event.shiftKey || event.ctrlKey) {
            api.ui.showTerminalMenu(term.hasSelection())
            return
          }
          void api.clipboard
            .read()
            .then((text) => {
              if (text) term.paste(text)
              term.focus()
            })
            .catch(() => undefined)
        }}
      />

      {searchOpen ? (
        <div className="terminal-search">
          <Search size={13} />
          <input
            ref={searchInputRef}
            value={searchText}
            placeholder="Buscar no terminal"
            spellCheck={false}
            onChange={(event) => {
              setSearchText(event.target.value)
              runSearch(event.target.value, 'next', true)
            }}
            onKeyDown={(event) => {
              if (event.key === 'Enter') {
                event.preventDefault()
                runSearch(searchText, event.shiftKey ? 'prev' : 'next')
              } else if (event.key === 'Escape') {
                event.preventDefault()
                closeSearch()
              }
            }}
          />
          <button type="button" className="search-nav" title="Anterior" onClick={() => runSearch(searchText, 'prev')}>
            <ChevronUp size={14} />
          </button>
          <button type="button" className="search-nav" title="Próximo" onClick={() => runSearch(searchText, 'next')}>
            <ChevronDown size={14} />
          </button>
          <button type="button" className="search-nav" title="Fechar busca" onClick={closeSearch}>
            <X size={14} />
          </button>
        </div>
      ) : null}

      {showBanner ? (
        <div className={cn('terminal-banner', pane.status)}>
          <div className="terminal-banner-text">
            <strong>{pane.status === 'error' ? 'Falha na conexão' : 'Sessão encerrada'}</strong>
            <span>{pane.statusMessage}</span>
          </div>
          <button type="button" className="btn btn-secondary btn-xs" onClick={reconnect}>
            <RefreshCw size={12} />
            Reconectar
          </button>
          {host && pane.protocol === 'ssh' && (host.authMethod === 'auto' || host.authMethod === 'password') ? (
            <button type="button" className="btn btn-ghost btn-xs" onClick={() => promptPasswordForHost(host.id)}>
              <KeyRound size={12} />
              Informar senha
            </button>
          ) : null}
          {pane.hostId ? (
            <button type="button" className="btn btn-ghost btn-xs" onClick={() => openHostModal(pane.hostId ?? undefined)}>
              <Pencil size={12} />
              Editar
            </button>
          ) : null}
          <button type="button" className="icon-btn tiny" title="Fechar aviso" onClick={() => setBannerDismissed(true)}>
            <X size={13} />
          </button>
        </div>
      ) : null}
    </section>
  )
}

export const TerminalPane = memo(
  TerminalPaneView,
  (prev, next) =>
    prev.pane === next.pane &&
    prev.active === next.active &&
    prev.dropTarget === next.dropTarget &&
    prev.tab.id === next.tab.id &&
    prev.tab.panes.length === next.tab.panes.length
)
