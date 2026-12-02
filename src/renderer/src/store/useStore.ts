import { create } from 'zustand'
import type {
  AppInfo,
  AuthMethod,
  ConnectionExitEvent,
  ConnectionStatusEvent,
  Host,
  HostInput,
  HostKeyRequest,
  LogStateEvent,
  Protocol,
  PublicState,
  Settings
} from '@shared/types'
import { api } from '@renderer/lib/api'
import {
  collectPaneIds,
  insertPaneLayout,
  paneLayout,
  removePaneLayout,
  replacePaneLayout,
  splitRootLayout
} from '@renderer/lib/layout'
import type { DropZone, LayoutNode, SplitZone } from '@renderer/lib/layout'
import { markConnectionTransfer } from '@renderer/lib/transferRegistry'
import { errorMessage, formatBytes } from '@renderer/lib/utils'

export interface PaneState {
  id: string
  connectionId: string
  hostId: string | null
  title: string
  address: string
  port: number
  protocol: Protocol
  username: string
  authMethod: AuthMethod
  keyId: string | null
  passwordOverride?: string
  status: 'connecting' | 'connected' | 'disconnected' | 'error'
  statusMessage?: string
  log: { path: string; startedAt: number; bytes: number } | null
  connectedAt?: number
}

export type { DropZone, SplitZone } from '@renderer/lib/layout'

export interface PaneDrag {
  tabId: string
  paneId: string
}

export interface TabState {
  id: string
  title: string
  protocol: Protocol
  panes: PaneState[]
  activePaneId: string
  layout: LayoutNode
}

export interface Toast {
  id: string
  kind: 'success' | 'error' | 'info' | 'warning'
  title: string
  message?: string
  action?: { label: string; run: () => void }
  duration?: number
}

export interface ConfirmDialog {
  title: string
  message: string
  confirmLabel?: string
  danger?: boolean
  onConfirm: () => void | Promise<void>
}

export interface AdhocConnectionInput {
  label: string
  address: string
  port: number
  protocol: Protocol
  username: string
  authMethod: AuthMethod
  password?: string
  keyId: string | null
}

interface UIState {
  data: PublicState | null
  appInfo: AppInfo | null
  bootError: string | null
  tabs: TabState[]
  activeTabId: string | null
  sidebarMode: 'hosts' | 'snippets'
  sidebarVisible: boolean
  draggingTabId: string | null
  draggingPane: PaneDrag | null
  search: string
  collapsedGroups: string[]
  hostModal: { hostId?: string; defaults?: Partial<HostInput> } | null
  hostPickerOpen: boolean
  quickConnectOpen: boolean
  settingsOpen: boolean
  keysOpen: boolean
  groupModal: { groupId?: string } | null
  snippetModal: { snippetId?: string } | null
  confirmDialog: ConfirmDialog | null
  hostKeys: HostKeyRequest[]
  passwordPromptHost: Host | null
  toasts: Toast[]

  bootstrap: () => Promise<void>
  setData: (data: PublicState) => void
  openHost: (host: Host, passwordOverride?: string, forceAuto?: boolean) => void
  openAdhoc: (input: AdhocConnectionInput) => void
  closeTab: (tabId: string) => void
  closePane: (tabId: string, paneId: string) => void
  setActiveTab: (tabId: string) => void
  setActivePane: (tabId: string, paneId: string) => void
  splitActive: (zone?: SplitZone) => void
  splitPaneAt: (tabId: string, paneId: string, zone: SplitZone) => void
  movePaneToTab: (sourceTabId: string, targetTabId: string, zone: SplitZone) => void
  moveTab: (sourceTabId: string, targetTabId: string, position: 'before' | 'after') => void
  movePane: (
    sourceTabId: string,
    sourcePaneId: string,
    targetTabId: string,
    zone: DropZone,
    targetPaneId?: string
  ) => void
  detachPane: (tabId: string, paneId: string) => void
  setDraggingTabId: (tabId: string | null) => void
  setDraggingPane: (drag: PaneDrag | null) => void
  setSidebarVisible: (visible: boolean) => void
  toggleSidebar: () => void
  updateConnection: (connectionId: string, patch: Partial<PaneState>) => void
  handleStatus: (event: ConnectionStatusEvent) => void
  handleExit: (event: ConnectionExitEvent) => void
  handleLogState: (event: LogStateEvent) => void
  handleHostKey: (event: HostKeyRequest) => void
  respondHostKey: (requestId: string, accept: boolean) => void
  toggleLog: (connectionId: string) => Promise<void>
  sendSnippet: (command: string) => void
  setSidebarMode: (mode: 'hosts' | 'snippets') => void
  setSearch: (value: string) => void
  toggleGroup: (groupId: string) => void
  openHostModal: (hostId?: string, defaults?: Partial<HostInput>) => void
  closeHostModal: () => void
  setHostPickerOpen: (open: boolean) => void
  setQuickConnectOpen: (open: boolean) => void
  setSettingsOpen: (open: boolean) => void
  setKeysOpen: (open: boolean) => void
  openGroupModal: (groupId?: string) => void
  closeGroupModal: () => void
  openSnippetModal: (snippetId?: string) => void
  closeSnippetModal: () => void
  setConfirmDialog: (dialog: ConfirmDialog | null) => void
  setPasswordPromptHost: (host: Host | null) => void
  promptPasswordForHost: (hostId: string) => void
  addToast: (toast: Omit<Toast, 'id'>) => string
  removeToast: (id: string) => void
}

const toastTimers = new Map<string, ReturnType<typeof setTimeout>>()

function uid(): string {
  try {
    return crypto.randomUUID()
  } catch {
    return `id-${Date.now()}-${Math.random().toString(16).slice(2)}`
  }
}

function makePane(host: Host, passwordOverride?: string, authMethod?: AuthMethod): PaneState {
  return {
    id: uid(),
    connectionId: uid(),
    hostId: host.id,
    title: host.label,
    address: host.address,
    port: host.port,
    protocol: host.protocol,
    username: host.username,
    authMethod: authMethod ?? host.authMethod,
    keyId: host.keyId,
    passwordOverride,
    status: 'connecting',
    log: null
  }
}

function makeTab(pane: PaneState, protocol: Protocol, title: string): TabState {
  return {
    id: uid(),
    title,
    protocol,
    panes: [pane],
    activePaneId: pane.id,
    layout: paneLayout(pane.id)
  }
}

function readSidebarVisible(): boolean {
  try {
    return localStorage.getItem('avelog.sidebar') !== 'false'
  } catch {
    return true
  }
}

export function findPane(state: UIState, connectionId: string): { tab: TabState; pane: PaneState } | null {
  for (const tab of state.tabs) {
    const pane = tab.panes.find((item) => item.connectionId === connectionId)
    if (pane) return { tab, pane }
  }
  return null
}

export function activePane(state: UIState): { tab: TabState; pane: PaneState } | null {
  const tab = state.tabs.find((item) => item.id === state.activeTabId)
  if (!tab) return null
  const pane = tab.panes.find((item) => item.id === tab.activePaneId)
  return pane ? { tab, pane } : null
}

export const useStore = create<UIState>()((set, get) => ({
  data: null,
  appInfo: null,
  bootError: null,
  tabs: [],
  activeTabId: null,
  sidebarMode: 'hosts',
  sidebarVisible: readSidebarVisible(),
  draggingTabId: null,
  draggingPane: null,
  search: '',
  collapsedGroups: [],
  hostModal: null,
  hostPickerOpen: false,
  quickConnectOpen: false,
  settingsOpen: false,
  keysOpen: false,
  groupModal: null,
  snippetModal: null,
  confirmDialog: null,
  hostKeys: [],
  passwordPromptHost: null,
  toasts: [],

  bootstrap: async () => {
    try {
      const [data, appInfo] = await Promise.all([api.state.get(), api.app.info()])
      set({ data, appInfo })
    } catch (error) {
      set({ bootError: errorMessage(error) })
    }
  },

  setData: (data) => set({ data }),

  openHost: (host, passwordOverride, forceAuto) => {
    if (!forceAuto && host.protocol === 'ssh' && host.authMethod === 'key' && !host.keyId) {
      get().addToast({
        kind: 'error',
        title: 'Chave SSH não configurada',
        message: 'Edite o host e selecione uma chave privada.'
      })
      set({ hostModal: { hostId: host.id } })
      return
    }
    const hasSavedKeys = (get().data?.keys.length ?? 0) > 0
    const needsPassword =
      host.protocol === 'ssh' &&
      !host.hasPassword &&
      !passwordOverride &&
      (host.authMethod === 'password' || (host.authMethod === 'auto' && !hasSavedKeys))

    if (!forceAuto && needsPassword) {
      set({ passwordPromptHost: host })
      return
    }

    const pane = makePane(host, passwordOverride, forceAuto ? 'auto' : undefined)
    const tab = makeTab(pane, host.protocol, host.label)
    set((state) => ({
      tabs: [...state.tabs, tab],
      activeTabId: tab.id,
      hostPickerOpen: false,
      quickConnectOpen: false,
      passwordPromptHost: null
    }))
    void api.hosts
      .touch(host.id)
      .then((data) => set({ data }))
      .catch(() => undefined)
  },

  openAdhoc: (input) => {
    const label = input.label.trim() || input.address
    const pane: PaneState = {
      id: uid(),
      connectionId: uid(),
      hostId: null,
      title: label,
      address: input.address,
      port: input.port,
      protocol: input.protocol,
      username: input.username,
      authMethod: input.authMethod,
      keyId: input.keyId,
      passwordOverride: input.password,
      status: 'connecting',
      log: null
    }
    const tab = makeTab(pane, input.protocol, label)
    set((state) => ({
      tabs: [...state.tabs, tab],
      activeTabId: tab.id,
      hostPickerOpen: false,
      quickConnectOpen: false
    }))
  },

  closeTab: (tabId) => {
    const state = get()
    const tab = state.tabs.find((item) => item.id === tabId)
    if (!tab) return
    for (const pane of tab.panes) {
      api.connections.disconnect(pane.connectionId)
    }
    const index = state.tabs.findIndex((item) => item.id === tabId)
    const tabs = state.tabs.filter((item) => item.id !== tabId)
    const activeTabId =
      state.activeTabId === tabId ? tabs[Math.min(index, tabs.length - 1)]?.id ?? null : state.activeTabId
    set({
      tabs,
      activeTabId,
      draggingTabId: state.draggingTabId === tabId ? null : state.draggingTabId,
      draggingPane: state.draggingPane?.tabId === tabId ? null : state.draggingPane
    })
  },

  closePane: (tabId, paneId) => {
    const state = get()
    const tab = state.tabs.find((item) => item.id === tabId)
    if (!tab) return
    const pane = tab.panes.find((item) => item.id === paneId)
    if (!pane) return
    if (tab.panes.length === 1) {
      get().closeTab(tabId)
      return
    }
    api.connections.disconnect(pane.connectionId)
    const order = collectPaneIds(tab.layout)
    const index = order.indexOf(paneId)
    const layout = removePaneLayout(tab.layout, paneId)
    if (!layout) return
    const panes = tab.panes.filter((item) => item.id !== paneId)
    const remaining = collectPaneIds(layout)
    const activePaneId =
      tab.activePaneId === paneId
        ? remaining[Math.min(Math.max(index, 0), remaining.length - 1)] ?? remaining[0]
        : tab.activePaneId
    set((current) => ({
      tabs: current.tabs.map((item) => (item.id === tabId ? { ...item, panes, layout, activePaneId } : item)),
      draggingPane:
        current.draggingPane?.tabId === tabId && current.draggingPane.paneId === paneId
          ? null
          : current.draggingPane
    }))
  },

  setActiveTab: (tabId) => set({ activeTabId: tabId }),

  setActivePane: (tabId, paneId) =>
    set((state) => ({
      tabs: state.tabs.map((tab) => (tab.id === tabId ? { ...tab, activePaneId: paneId } : tab))
    })),

  splitActive: (zone = 'right') => {
    const current = activePane(get())
    if (!current) return
    get().splitPaneAt(current.tab.id, current.pane.id, zone)
  },

  splitPaneAt: (tabId, paneId, zone) => {
    const state = get()
    const tab = state.tabs.find((item) => item.id === tabId)
    const source = tab?.panes.find((item) => item.id === paneId)
    if (!tab || !source) return

    const clone: PaneState = {
      ...source,
      id: uid(),
      connectionId: uid(),
      status: 'connecting',
      statusMessage: undefined,
      log: null,
      connectedAt: undefined
    }
    const index = tab.panes.findIndex((item) => item.id === paneId)
    const insertAt = zone === 'left' || zone === 'top' ? index : index + 1
    const panes = [...tab.panes]
    panes.splice(insertAt, 0, clone)
    const layout = insertPaneLayout(tab.layout, paneId, clone.id, zone)

    set((current) => ({
      tabs: current.tabs.map((item) =>
        item.id === tabId ? { ...item, panes, activePaneId: clone.id, layout } : item
      )
    }))
  },

  movePaneToTab: (sourceTabId, targetTabId, zone) => {
    if (sourceTabId === targetTabId) {
      set({ draggingTabId: null })
      return
    }
    const state = get()
    const source = state.tabs.find((tab) => tab.id === sourceTabId)
    const target = state.tabs.find((tab) => tab.id === targetTabId)
    if (!source || !target || source.panes.length === 0) {
      set({ draggingTabId: null })
      return
    }

    // Arrastar uma aba move todos os seus painéis, preservando as sessões e a
    // árvore de divisões construída nela.
    for (const pane of source.panes) markConnectionTransfer(pane.connectionId)

    const insertBefore = zone === 'left' || zone === 'top'
    const targetPanes = insertBefore
      ? [...source.panes, ...target.panes]
      : [...target.panes, ...source.panes]
    const layout = splitRootLayout(target.layout, source.layout, zone)
    const activePaneId = source.panes.some((pane) => pane.id === source.activePaneId)
      ? source.activePaneId
      : source.panes[0].id

    const tabs = state.tabs
      .filter((tab) => tab.id !== sourceTabId)
      .map((tab) => (tab.id === targetTabId ? { ...tab, panes: targetPanes, activePaneId, layout } : tab))
    set({ tabs, activeTabId: targetTabId, draggingTabId: null })
  },

  moveTab: (sourceTabId, targetTabId, position) => {
    if (sourceTabId === targetTabId) {
      set({ draggingTabId: null })
      return
    }
    const state = get()
    const sourceIndex = state.tabs.findIndex((tab) => tab.id === sourceTabId)
    const targetIndex = state.tabs.findIndex((tab) => tab.id === targetTabId)
    if (sourceIndex === -1 || targetIndex === -1) {
      set({ draggingTabId: null })
      return
    }

    // Reordena apenas a posição na barra; as sessões e conexões não mudam.
    const tabs = state.tabs.slice()
    const [moved] = tabs.splice(sourceIndex, 1)
    const targetAfterRemoval = tabs.findIndex((tab) => tab.id === targetTabId)
    const insertAt = position === 'before' ? targetAfterRemoval : targetAfterRemoval + 1
    tabs.splice(insertAt, 0, moved)
    set({ tabs, draggingTabId: null })
  },

  movePane: (sourceTabId, sourcePaneId, targetTabId, zone, targetPaneId) => {
    const state = get()
    const source = state.tabs.find((tab) => tab.id === sourceTabId)
    const target = state.tabs.find((tab) => tab.id === targetTabId)
    const pane = source?.panes.find((item) => item.id === sourcePaneId)
    if (!source || !target || !pane) {
      set({ draggingPane: null })
      return
    }

    // Juntar painéis na mesma aba: mantém o painel arrastado e fecha o alvo,
    // sempre com confirmação para não encerrar uma sessão sem aviso.
    if (zone === 'center' && sourceTabId === targetTabId) {
      if (!targetPaneId || targetPaneId === sourcePaneId) {
        set({ draggingPane: null })
        return
      }
      const targetPane = target.panes.find((item) => item.id === targetPaneId)
      if (!targetPane) {
        set({ draggingPane: null })
        return
      }
      set({ draggingPane: null })
      get().setConfirmDialog({
        title: 'Juntar painéis',
        message: `A sessão "${targetPane.title}" será encerrada para manter apenas um painel nesta área.`,
        confirmLabel: 'Juntar e encerrar',
        danger: true,
        onConfirm: () => {
          const current = get()
          const currentTab = current.tabs.find((tab) => tab.id === targetTabId)
          const currentTarget = currentTab?.panes.find((item) => item.id === targetPaneId)
          const currentSource = currentTab?.panes.find((item) => item.id === sourcePaneId)
          if (!currentTab || !currentTarget || !currentSource) return
          const withoutSource = removePaneLayout(currentTab.layout, sourcePaneId)
          if (!withoutSource) return
          const layout = replacePaneLayout(withoutSource, targetPaneId, sourcePaneId)
          api.connections.disconnect(currentTarget.connectionId)
          set((state) => ({
            tabs: state.tabs.map((tab) =>
              tab.id === targetTabId
                ? {
                    ...tab,
                    panes: tab.panes.filter((item) => item.id !== targetPaneId),
                    activePaneId: sourcePaneId,
                    layout
                  }
                : tab
            )
          }))
        }
      })
      return
    }

    if (sourceTabId === targetTabId) {
      if (zone === 'center' || target.panes.length <= 1 || targetPaneId === sourcePaneId) {
        set({ draggingPane: null })
        return
      }
      const withoutSource = removePaneLayout(target.layout, sourcePaneId)
      if (!withoutSource) {
        set({ draggingPane: null })
        return
      }
      const layout = targetPaneId
        ? insertPaneLayout(withoutSource, targetPaneId, sourcePaneId, zone)
        : splitRootLayout(withoutSource, paneLayout(sourcePaneId), zone)
      set((current) => ({
        tabs: current.tabs.map((tab) =>
          tab.id === targetTabId ? { ...tab, layout, activePaneId: sourcePaneId } : tab
        ),
        draggingPane: null
      }))
      return
    }

    markConnectionTransfer(pane.connectionId)

    const sourcePanes = source.panes.filter((item) => item.id !== sourcePaneId)
    const sourceLayout = removePaneLayout(source.layout, sourcePaneId)
    if (!sourceLayout) {
      set({ draggingPane: null })
      return
    }
    let tabs = state.tabs
    if (sourcePanes.length === 0) {
      tabs = tabs.filter((tab) => tab.id !== sourceTabId)
    } else {
      const order = collectPaneIds(source.layout)
      const index = order.indexOf(sourcePaneId)
      const remaining = collectPaneIds(sourceLayout)
      const activePaneId =
        remaining[Math.min(Math.max(index, 0), remaining.length - 1)] ?? remaining[0]
      tabs = tabs.map((tab) =>
        tab.id === sourceTabId
          ? {
              ...tab,
              panes: sourcePanes,
              layout: sourceLayout,
              activePaneId: tab.activePaneId === sourcePaneId ? activePaneId : tab.activePaneId
            }
          : tab
      )
    }

    const targetTab = tabs.find((tab) => tab.id === targetTabId)
    if (!targetTab) {
      set({ draggingPane: null })
      return
    }

    const layout =
      zone === 'center'
        ? targetPaneId
          ? insertPaneLayout(targetTab.layout, targetPaneId, pane.id, 'right')
          : splitRootLayout(targetTab.layout, paneLayout(pane.id), 'right')
        : targetPaneId
          ? insertPaneLayout(targetTab.layout, targetPaneId, pane.id, zone)
          : splitRootLayout(targetTab.layout, paneLayout(pane.id), zone)
    const targetPanes = [...targetTab.panes, pane]

    tabs = tabs.map((tab) =>
      tab.id === targetTabId ? { ...tab, panes: targetPanes, activePaneId: pane.id, layout } : tab
    )
    set({ tabs, activeTabId: targetTabId, draggingPane: null })
  },

  detachPane: (tabId, paneId) => {
    const state = get()
    const tab = state.tabs.find((item) => item.id === tabId)
    const pane = tab?.panes.find((item) => item.id === paneId)
    if (!tab || !pane || tab.panes.length <= 1) {
      set({ draggingPane: null })
      return
    }

    markConnectionTransfer(pane.connectionId)
    const order = collectPaneIds(tab.layout)
    const index = order.indexOf(paneId)
    const layout = removePaneLayout(tab.layout, paneId)
    if (!layout) {
      set({ draggingPane: null })
      return
    }
    const panes = tab.panes.filter((item) => item.id !== paneId)
    const remaining = collectPaneIds(layout)
    const activePaneId = remaining[Math.min(Math.max(index, 0), remaining.length - 1)] ?? remaining[0]
    const newTab = makeTab(pane, pane.protocol, pane.title)
    const tabs = state.tabs.map((item) =>
      item.id === tabId
        ? {
            ...item,
            panes,
            layout,
            activePaneId: item.activePaneId === paneId ? activePaneId : item.activePaneId
          }
        : item
    )
    const sourceIndex = tabs.findIndex((item) => item.id === tabId)
    tabs.splice(sourceIndex + 1, 0, newTab)
    set({ tabs, activeTabId: newTab.id, draggingPane: null })
  },

  updateConnection: (connectionId, patch) => {
    set((state) => {
      let changed = false
      const tabs = state.tabs.map((tab) => {
        const index = tab.panes.findIndex((pane) => pane.connectionId === connectionId)
        if (index === -1) return tab
        changed = true
        const panes = tab.panes.slice()
        panes[index] = { ...panes[index], ...patch }
        return { ...tab, panes }
      })
      return changed ? { tabs } : {}
    })
  },

  handleStatus: (event) => {
    get().updateConnection(event.id, {
      status: event.status,
      statusMessage: event.message,
      ...(event.status === 'connected' ? { connectedAt: Date.now(), statusMessage: undefined } : {})
    })
  },

  handleExit: (event) => {
    set((state) => {
      let changed = false
      const tabs = state.tabs.map((tab) => {
        const index = tab.panes.findIndex((pane) => pane.connectionId === event.id)
        if (index === -1) return tab
        changed = true
        const panes = tab.panes.slice()
        const pane = panes[index]
        panes[index] = {
          ...pane,
          status: pane.status === 'error' ? 'error' : 'disconnected',
          statusMessage: event.message ?? pane.statusMessage
        }
        return { ...tab, panes }
      })
      const hostKeys = state.hostKeys.filter((item) => item.connectionId !== event.id)
      const hostKeysChanged = hostKeys.length !== state.hostKeys.length
      if (!changed && !hostKeysChanged) return {}
      return {
        ...(changed ? { tabs } : {}),
        ...(hostKeysChanged ? { hostKeys } : {})
      }
    })

    // A sessão terminou (exit, logout, saída com qualquer código ou fim da
    // conexão Telnet): fecha o painel/aba. Apenas falhas de conexão permanecem
    // abertas para mostrar o erro e permitir reconectar.
    const found = findPane(get(), event.id)
    if (!found) return
    if (found.pane.status === 'disconnected') {
      get().closePane(found.tab.id, found.pane.id)
    }
  },

  handleLogState: (event) => {
    const state = get()
    const found = findPane(state, event.connectionId)
    const hadLog = Boolean(found?.pane.log)
    if (!found) return

    get().updateConnection(event.connectionId, {
      log: event.active
        ? {
            path: event.path ?? found.pane.log?.path ?? '',
            startedAt: event.startedAt ?? found.pane.log?.startedAt ?? Date.now(),
            bytes: event.bytes ?? 0
          }
        : null
    })

    if (!event.active && hadLog && event.path) {
      if (event.reason === 'closed') {
        get().addToast({
          kind: 'info',
          title: 'Gravação finalizada',
          message: `A conexão foi encerrada. Log salvo em ${event.path}`,
          action: { label: 'Abrir pasta', run: () => api.logging.reveal(event.path as string) },
          duration: 9000
        })
      } else if (event.reason === 'error') {
        get().addToast({
          kind: 'error',
          title: 'Erro ao gravar o log',
          message: event.error ?? 'Não foi possível continuar gravando a sessão.'
        })
      }
    }
  },

  handleHostKey: (event) => {
    if (!findPane(get(), event.connectionId)) {
      api.connections.respondHostKey(event.requestId, false)
      return
    }
    set((state) => ({
      hostKeys: state.hostKeys.some((item) => item.requestId === event.requestId)
        ? state.hostKeys
        : [...state.hostKeys, event]
    }))
  },

  respondHostKey: (requestId, accept) => {
    api.connections.respondHostKey(requestId, accept)
    set((state) => ({ hostKeys: state.hostKeys.filter((item) => item.requestId !== requestId) }))
    if (accept) {
      setTimeout(() => {
        void api.state
          .get()
          .then((data) => set({ data }))
          .catch(() => undefined)
      }, 200)
    }
  },

  toggleLog: async (connectionId) => {
    const state = get()
    const found = findPane(state, connectionId)
    if (!found) return
    const { pane } = found

    if (pane.log) {
      const result = await api.logging.stop(connectionId)
      if (result.ok && result.path) {
        get().updateConnection(connectionId, { log: null })
        get().addToast({
          kind: 'success',
          title: 'Gravação salva',
          message: `${result.path} · ${formatBytes(result.bytes ?? 0)}`,
          action: { label: 'Abrir pasta', run: () => api.logging.reveal(result.path as string) },
          duration: 9000
        })
      } else {
        get().addToast({ kind: 'error', title: 'Não foi possível parar a gravação', message: result.error })
      }
      return
    }

    if (pane.status !== 'connected') {
      get().addToast({
        kind: 'warning',
        title: 'Conexão não está ativa',
        message: 'Conecte-se ao host antes de iniciar a gravação.'
      })
      return
    }

    const result = await api.logging.start(connectionId)
    if (result.ok && result.path) {
      get().updateConnection(connectionId, {
        log: { path: result.path, startedAt: Date.now(), bytes: 0 }
      })
      get().addToast({
        kind: 'success',
        title: 'Gravação iniciada',
        message: result.path,
        action: { label: 'Abrir pasta', run: () => api.logging.reveal(result.path as string) },
        duration: 7000
      })
    } else if (result.error) {
      get().addToast({ kind: 'error', title: 'Não foi possível iniciar a gravação', message: result.error })
    }
  },

  sendSnippet: (command) => {
    const state = get()
    const current = activePane(state)
    if (!current || current.pane.status !== 'connected') {
      get().addToast({
        kind: 'warning',
        title: 'Nenhum terminal conectado',
        message: 'Abra uma sessão ativa para executar o snippet.'
      })
      return
    }
    api.connections.write(current.pane.connectionId, `${command.replace(/\r?\n/g, '\r')}\r`)
  },

  setSidebarMode: (mode) => set({ sidebarMode: mode }),
  setSidebarVisible: (visible) => {
    try {
      localStorage.setItem('avelog.sidebar', visible ? 'true' : 'false')
    } catch {
      // localStorage indisponível
    }
    set({ sidebarVisible: visible })
  },
  toggleSidebar: () => {
    const visible = !get().sidebarVisible
    try {
      localStorage.setItem('avelog.sidebar', visible ? 'true' : 'false')
    } catch {
      // localStorage indisponível
    }
    set({ sidebarVisible: visible })
  },
  setDraggingTabId: (tabId) => set({ draggingTabId: tabId }),
  setDraggingPane: (drag) => set({ draggingPane: drag }),
  setSearch: (value) => set({ search: value }),
  toggleGroup: (groupId) =>
    set((state) => ({
      collapsedGroups: state.collapsedGroups.includes(groupId)
        ? state.collapsedGroups.filter((id) => id !== groupId)
        : [...state.collapsedGroups, groupId]
    })),

  openHostModal: (hostId, defaults) =>
    set({ hostModal: { hostId, defaults }, hostPickerOpen: false, quickConnectOpen: false }),
  closeHostModal: () => set({ hostModal: null }),
  setHostPickerOpen: (open) =>
    set(open ? { hostPickerOpen: true, quickConnectOpen: false } : { hostPickerOpen: false }),
  setQuickConnectOpen: (open) =>
    set(open ? { quickConnectOpen: true, hostPickerOpen: false } : { quickConnectOpen: false }),
  setSettingsOpen: (open) => set({ settingsOpen: open }),
  setKeysOpen: (open) => set({ keysOpen: open }),
  openGroupModal: (groupId) => set({ groupModal: { groupId } }),
  closeGroupModal: () => set({ groupModal: null }),
  openSnippetModal: (snippetId) => set({ snippetModal: { snippetId } }),
  closeSnippetModal: () => set({ snippetModal: null }),
  setConfirmDialog: (dialog) => set({ confirmDialog: dialog }),
  setPasswordPromptHost: (host) => set({ passwordPromptHost: host }),
  promptPasswordForHost: (hostId) => {
    const host = get().data?.hosts.find((item) => item.id === hostId)
    if (host) set({ passwordPromptHost: host })
  },

  addToast: (toast) => {
    const id = uid()
    const duration = toast.duration ?? (toast.kind === 'error' ? 9000 : 6000)
    set((state) => ({ toasts: [...state.toasts, { ...toast, id }].slice(-4) }))
    const timer = setTimeout(() => get().removeToast(id), duration)
    toastTimers.set(id, timer)
    return id
  },

  removeToast: (id) => {
    const timer = toastTimers.get(id)
    if (timer) clearTimeout(timer)
    toastTimers.delete(id)
    set((state) => ({ toasts: state.toasts.filter((toast) => toast.id !== id) }))
  }
}))

export function useSettings(): Settings | null {
  return useStore((state) => state.data?.settings ?? null)
}
