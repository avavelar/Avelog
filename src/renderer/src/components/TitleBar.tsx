import { KeyRound, PanelLeft, PanelLeftClose, Plus, Search, Settings } from 'lucide-react'
import { useStore } from '@renderer/store/useStore'
import { Logo } from './Logo'

export function TitleBar(): React.JSX.Element {
  const sidebarVisible = useStore((state) => state.sidebarVisible)
  const toggleSidebar = useStore((state) => state.toggleSidebar)
  const setHostPickerOpen = useStore((state) => state.setHostPickerOpen)
  const setKeysOpen = useStore((state) => state.setKeysOpen)
  const setSettingsOpen = useStore((state) => state.setSettingsOpen)
  const setSidebarMode = useStore((state) => state.setSidebarMode)
  const setSidebarVisible = useStore((state) => state.setSidebarVisible)

  const focusSearch = (): void => {
    setSidebarVisible(true)
    setSidebarMode('hosts')
    window.requestAnimationFrame(() => document.getElementById('host-search')?.focus())
  }

  return (
    <header className="titlebar">
      <button
        type="button"
        className="icon-btn titlebar-sidebar-toggle"
        title={sidebarVisible ? 'Ocultar menu lateral (Ctrl+Shift+B)' : 'Mostrar menu lateral (Ctrl+Shift+B)'}
        onClick={toggleSidebar}
      >
        {sidebarVisible ? <PanelLeftClose size={16} /> : <PanelLeft size={16} />}
      </button>

      <div className="titlebar-brand">
        <Logo size={24} />
        <span className="titlebar-name">Avelog</span>
      </div>

      <button type="button" className="titlebar-search" onClick={focusSearch} title="Buscar hosts (Ctrl+K)">
        <Search size={13} />
        <span>Buscar hosts, grupos e tags</span>
        <kbd>Ctrl K</kbd>
      </button>

      <div className="titlebar-actions">
        <button type="button" className="btn btn-primary btn-sm" onClick={() => setHostPickerOpen(true)}>
          <Plus size={15} />
          Nova conexão
        </button>
        <button type="button" className="icon-btn" title="Chaves SSH" onClick={() => setKeysOpen(true)}>
          <KeyRound size={17} />
        </button>
        <button type="button" className="icon-btn" title="Configurações (Ctrl+,)" onClick={() => setSettingsOpen(true)}>
          <Settings size={17} />
        </button>
      </div>
    </header>
  )
}
