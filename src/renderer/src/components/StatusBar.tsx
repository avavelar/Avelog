import { Circle } from 'lucide-react'
import { useStore } from '@renderer/store/useStore'
import { cn, protocolLabel } from '@renderer/lib/utils'

export function StatusBar(): React.JSX.Element {
  const tabs = useStore((state) => state.tabs)
  const activeTabId = useStore((state) => state.activeTabId)
  const appInfo = useStore((state) => state.appInfo)

  const activeTab = tabs.find((tab) => tab.id === activeTabId)
  const pane = activeTab?.panes.find((item) => item.id === activeTab.activePaneId)
  const connected = tabs.reduce(
    (total, tab) => total + tab.panes.filter((item) => item.status === 'connected').length,
    0
  )

  return (
    <footer className="statusbar">
      <div className="statusbar-left">
        <span className={cn('status-dot', connected > 0 ? 'connected' : 'idle')} />
        <span>{connected > 0 ? `${connected} ${connected === 1 ? 'sessão ativa' : 'sessões ativas'}` : 'Pronto'}</span>
      </div>

      <div className="statusbar-center">
        {pane ? (
          <>
            <span className="statusbar-protocol">{protocolLabel(pane.protocol)}</span>
            <span className="statusbar-separator">•</span>
            <span className="statusbar-address">
              {pane.username ? `${pane.username}@` : ''}
              {pane.address}:{pane.port}
            </span>
            <span className="statusbar-separator">•</span>
            <span>{pane.status === 'connected' ? 'conectado' : pane.status === 'connecting' ? 'conectando' : 'inativo'}</span>
          </>
        ) : (
          <span className="statusbar-hint">Nenhuma sessão aberta</span>
        )}
      </div>

      <div className="statusbar-right">
        <span>UTF-8</span>
        <span className="statusbar-separator">•</span>
        <span title={appInfo?.dataDir}>{appInfo?.portable ? 'Portátil' : 'Local'}</span>
        <span className="statusbar-separator">•</span>
        <span>v{appInfo?.version ?? '1.1.0'}</span>
        <Circle size={5} className="statusbar-dot" fill="currentColor" />
      </div>
    </footer>
  )
}
