import { PanelLeft, PanelLeftClose, Settings } from 'lucide-react'
import { useStore } from '@renderer/store/useStore'
import { Logo } from './Logo'
import { TabBar } from './TabBar'

export function TitleBar(): React.JSX.Element {
  const sidebarVisible = useStore((state) => state.sidebarVisible)
  const toggleSidebar = useStore((state) => state.toggleSidebar)
  const setSettingsOpen = useStore((state) => state.setSettingsOpen)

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

      <div className="titlebar-brand" title="Avelog">
        <Logo size={22} />
        <span className="titlebar-brand-name">Avelog</span>
      </div>

      <TabBar />

      <button type="button" className="icon-btn" title="Configurações (Ctrl+,)" onClick={() => setSettingsOpen(true)}>
        <Settings size={17} />
      </button>
    </header>
  )
}
