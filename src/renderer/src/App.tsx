import { lazy, Suspense, useEffect } from 'react'
import { AlertTriangle, RefreshCw } from 'lucide-react'
import { api } from '@renderer/lib/api'
import { applyAppearance, cn } from '@renderer/lib/utils'
import { getTerminal } from '@renderer/lib/terminalRegistry'
import { activePane, useStore } from '@renderer/store/useStore'
import { TitleBar } from '@renderer/components/TitleBar'
import { Sidebar } from '@renderer/components/Sidebar'
import { TabBar } from '@renderer/components/TabBar'
import { EmptyState } from '@renderer/components/EmptyState'
import { StatusBar } from '@renderer/components/StatusBar'
import { HostEditor } from '@renderer/components/HostEditor'
import { HostPicker } from '@renderer/components/HostPicker'
import { QuickConnect } from '@renderer/components/QuickConnect'
import { SettingsModal } from '@renderer/components/SettingsModal'
import { KeysModal } from '@renderer/components/KeysModal'
import { GroupModal } from '@renderer/components/GroupModal'
import { SnippetModal } from '@renderer/components/SnippetModal'
import { HostKeyModal } from '@renderer/components/HostKeyModal'
import { ConfirmModal } from '@renderer/components/ConfirmModal'
import { PasswordPrompt } from '@renderer/components/PasswordPrompt'
import { Toasts } from '@renderer/components/Toasts'
import { Logo } from '@renderer/components/Logo'

// O terminal (xterm e addons) só é carregado quando a primeira sessão abre.
const Workspace = lazy(() =>
  import('@renderer/components/Workspace').then((module) => ({ default: module.Workspace }))
)

export default function App(): React.JSX.Element {
  const data = useStore((state) => state.data)
  const appInfo = useStore((state) => state.appInfo)
  const bootError = useStore((state) => state.bootError)
  const tabs = useStore((state) => state.tabs)
  const activeTabId = useStore((state) => state.activeTabId)
  const settings = useStore((state) => state.data?.settings)
  const sidebarVisible = useStore((state) => state.sidebarVisible)
  const hostModal = useStore((state) => state.hostModal)
  const hostPickerOpen = useStore((state) => state.hostPickerOpen)
  const quickConnectOpen = useStore((state) => state.quickConnectOpen)
  const settingsOpen = useStore((state) => state.settingsOpen)
  const keysOpen = useStore((state) => state.keysOpen)
  const groupModal = useStore((state) => state.groupModal)
  const snippetModal = useStore((state) => state.snippetModal)
  const confirmDialog = useStore((state) => state.confirmDialog)
  const hostKeys = useStore((state) => state.hostKeys)
  const passwordPromptHost = useStore((state) => state.passwordPromptHost)
  const activeTab = tabs.find((tab) => tab.id === activeTabId)

  useEffect(() => {
    void useStore.getState().bootstrap()
  }, [])

  useEffect(() => {
    if (settings) applyAppearance(settings)
  }, [settings])

  useEffect(() => {
    const disposers = [
      api.events.onStatus((event) => useStore.getState().handleStatus(event)),
      api.events.onExit((event) => useStore.getState().handleExit(event)),
      api.events.onHostKey((event) => useStore.getState().handleHostKey(event)),
      api.events.onLogState((event) => useStore.getState().handleLogState(event)),
      api.events.onTerminalAction((action) => {
        const state = useStore.getState()
        const current = activePane(state)
        if (!current) return
        const handle = getTerminal(current.pane.connectionId)
        if (!handle) return
        if (action === 'copy') handle.copy()
        else if (action === 'paste') void handle.paste()
        else if (action === 'selectAll') handle.selectAll()
        else if (action === 'clear') handle.clear()
      })
    ]
    return () => {
      for (const dispose of disposers) dispose()
    }
  }, [])

  useEffect(() => {
    const title = activeTab
      ? activeTab.panes.find((pane) => pane.id === activeTab.activePaneId)?.title ?? activeTab.title
      : null
    document.title = title ? `${title} — Avelog` : 'Avelog'
  }, [activeTab])

  useEffect(() => {
    // Fallback para quando a origem do arrasto é desmontada e o onDragEnd
    // do elemento não chega a disparar.
    const clearDrag = (): void => {
      const state = useStore.getState()
      if (state.draggingPane) state.setDraggingPane(null)
      if (state.draggingTabId) state.setDraggingTabId(null)
    }
    window.addEventListener('dragend', clearDrag)
    window.addEventListener('drop', clearDrag)
    return () => {
      window.removeEventListener('dragend', clearDrag)
      window.removeEventListener('drop', clearDrag)
    }
  }, [])

  useEffect(() => {
    const handler = (event: KeyboardEvent): void => {
      const state = useStore.getState()
      const modalOpen = Boolean(
        state.hostModal ||
          state.hostPickerOpen ||
          state.quickConnectOpen ||
          state.settingsOpen ||
          state.keysOpen ||
          state.groupModal ||
          state.snippetModal ||
          state.confirmDialog ||
          state.hostKeys.length ||
          state.passwordPromptHost
      )
      if (modalOpen) return
      if (!event.ctrlKey || event.altKey || event.metaKey) return

      const key = event.key.toLowerCase()
      const stop = (): void => {
        event.preventDefault()
        event.stopPropagation()
      }

      if (!event.shiftKey && key === 't') {
        stop()
        state.setHostPickerOpen(true)
        return
      }
      if (!event.shiftKey && key === 'k') {
        stop()
        state.setSidebarVisible(true)
        state.setSidebarMode('hosts')
        window.requestAnimationFrame(() => document.getElementById('host-search')?.focus())
        return
      }
      if (event.shiftKey && key === 'b') {
        stop()
        state.toggleSidebar()
        return
      }
      if (!event.shiftKey && key === ',') {
        stop()
        state.setSettingsOpen(true)
        return
      }
      if (event.shiftKey && key === 'n') {
        stop()
        state.openHostModal()
        return
      }
      if (event.shiftKey && key === 'l') {
        const current = activePane(state)
        if (current) {
          stop()
          void state.toggleLog(current.pane.connectionId)
        }
        return
      }
      if (event.shiftKey && key === 'w') {
        const current = activePane(state)
        if (current) {
          stop()
          state.closePane(current.tab.id, current.pane.id)
        }
        return
      }
      if (event.shiftKey && key === 'f') {
        stop()
        window.dispatchEvent(new CustomEvent('avelog:toggle-search'))
        return
      }
      if (key === 'tab') {
        stop()
        if (state.tabs.length > 1) {
          const index = state.tabs.findIndex((tab) => tab.id === state.activeTabId)
          const offset = event.shiftKey ? -1 : 1
          const next = (index + offset + state.tabs.length) % state.tabs.length
          state.setActiveTab(state.tabs[next].id)
        }
        return
      }
      if (!event.shiftKey && /^[1-9]$/.test(key)) {
        const index = Number(key) - 1
        if (state.tabs[index]) {
          stop()
          state.setActiveTab(state.tabs[index].id)
        }
      }
    }

    window.addEventListener('keydown', handler, true)
    return () => window.removeEventListener('keydown', handler, true)
  }, [])

  if (bootError) {
    return (
      <div className="boot-screen">
        <div className="boot-card">
          <div className="boot-error-icon">
            <AlertTriangle size={28} />
          </div>
          <h1>Não foi possível carregar o Avelog</h1>
          <p>{bootError}</p>
          <div className="boot-actions">
            <button type="button" className="btn btn-primary" onClick={() => window.location.reload()}>
              <RefreshCw size={15} />
              Tentar novamente
            </button>
            <button type="button" className="btn btn-secondary" onClick={() => void api.app.showDataFolder()}>
              Abrir pasta de dados
            </button>
          </div>
        </div>
      </div>
    )
  }

  if (!data) {
    return (
      <div className="boot-screen">
        <div className="boot-loading">
          <Logo size={54} />
          <div className="boot-spinner" />
          <span>Carregando cofre local…</span>
        </div>
      </div>
    )
  }

  return (
    <div className="app">
      <TitleBar />
      <div className={cn('app-body', !sidebarVisible && 'sidebar-hidden')}>
        <Sidebar />
        <main className="main">
          <TabBar />
          <div className="main-content">
            {tabs.length === 0 ? (
              <EmptyState />
            ) : (
              <Suspense fallback={<div className="workspace-loading">Carregando terminal…</div>}>
                {tabs.map((tab) => (
                  <Workspace key={tab.id} tab={tab} active={tab.id === activeTabId} />
                ))}
              </Suspense>
            )}
          </div>
          <StatusBar />
        </main>
      </div>

      {hostModal ? <HostEditor /> : null}
      {hostPickerOpen ? <HostPicker /> : null}
      {quickConnectOpen ? <QuickConnect /> : null}
      {snippetModal ? <SnippetModal /> : null}
      {groupModal ? <GroupModal /> : null}
      {keysOpen ? <KeysModal /> : null}
      {settingsOpen ? <SettingsModal /> : null}
      {confirmDialog ? <ConfirmModal /> : null}
      {passwordPromptHost ? <PasswordPrompt /> : null}
      {hostKeys.length > 0 ? <HostKeyModal /> : null}
      <Toasts />
      <span className="app-info-hidden" title={appInfo?.dataDir} />
    </div>
  )
}
