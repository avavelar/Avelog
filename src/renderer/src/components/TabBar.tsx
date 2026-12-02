import { useEffect, useState } from 'react'
import { Braces, Columns2, Plus, Rows2, X } from 'lucide-react'
import { useStore } from '@renderer/store/useStore'
import { cn, protocolLabel } from '@renderer/lib/utils'

export function TabBar(): React.JSX.Element {
  const tabs = useStore((state) => state.tabs)
  const activeTabId = useStore((state) => state.activeTabId)
  const setActiveTab = useStore((state) => state.setActiveTab)
  const closeTab = useStore((state) => state.closeTab)
  const splitActive = useStore((state) => state.splitActive)
  const setHostPickerOpen = useStore((state) => state.setHostPickerOpen)
  const setSidebarMode = useStore((state) => state.setSidebarMode)
  const sidebarMode = useStore((state) => state.sidebarMode)
  const draggingTabId = useStore((state) => state.draggingTabId)
  const setDraggingTabId = useStore((state) => state.setDraggingTabId)
  const draggingPane = useStore((state) => state.draggingPane)
  const movePane = useStore((state) => state.movePane)
  const moveTab = useStore((state) => state.moveTab)
  const detachPane = useStore((state) => state.detachPane)
  const [paneOverTabId, setPaneOverTabId] = useState<string | null>(null)
  const [tabOverTabId, setTabOverTabId] = useState<string | null>(null)
  const [tabDropPosition, setTabDropPosition] = useState<'before' | 'after' | null>(null)

  useEffect(() => {
    if (!draggingPane) setPaneOverTabId(null)
  }, [draggingPane])

  useEffect(() => {
    if (!draggingTabId) {
      setTabOverTabId(null)
      setTabDropPosition(null)
    }
  }, [draggingTabId])

  const tabDropPositionAt = (event: React.DragEvent<HTMLDivElement>): 'before' | 'after' => {
    const rect = event.currentTarget.getBoundingClientRect()
    return event.clientX < rect.left + rect.width / 2 ? 'before' : 'after'
  }

  // Destino de uma aba solta em qualquer ponto da barra (inclusive vãos e a
  // área vazia): insere antes da primeira aba cujo centro está à direita do
  // ponteiro, ou no fim quando não há nenhuma.
  const tabDropTargetAt = (
    event: React.DragEvent<HTMLDivElement>
  ): { id: string; position: 'before' | 'after' } | null => {
    const elements = [...event.currentTarget.querySelectorAll<HTMLElement>('.tab')]
    for (const element of elements) {
      const rect = element.getBoundingClientRect()
      if (event.clientX < rect.left + rect.width / 2) {
        const id = element.dataset.tabId
        return id ? { id, position: 'before' } : null
      }
    }
    const id = elements[elements.length - 1]?.dataset.tabId
    return id ? { id, position: 'after' } : null
  }

  return (
    <div className="tabbar">
      <div
        className={cn('tabbar-tabs', draggingPane && 'pane-drop-area')}
        onDragOver={(event) => {
          if (draggingPane) {
            event.preventDefault()
            event.dataTransfer.dropEffect = 'move'
            return
          }
          if (!draggingTabId) return
          // Sobre uma aba, o próprio elemento cuida do evento; a barra só
          // reordena nos vãos e na área vazia. Soltar na própria aba não move.
          if ((event.target as Element | null)?.closest?.('.tab')) return
          event.preventDefault()
          event.dataTransfer.dropEffect = 'move'
          const target = tabDropTargetAt(event)
          if (!target) return
          setTabOverTabId(target.id)
          setTabDropPosition(target.position)
        }}
        onDragLeave={(event) => {
          if (event.currentTarget.contains(event.relatedTarget as Node | null)) return
          setPaneOverTabId(null)
          setTabOverTabId(null)
          setTabDropPosition(null)
        }}
        onDrop={(event) => {
          if (draggingPane) {
            event.preventDefault()
            setPaneOverTabId(null)
            detachPane(draggingPane.tabId, draggingPane.paneId)
            return
          }
          if (!draggingTabId) return
          if ((event.target as Element | null)?.closest?.('.tab')) return
          event.preventDefault()
          const target = tabDropTargetAt(event)
          setTabOverTabId(null)
          setTabDropPosition(null)
          if (target) moveTab(draggingTabId, target.id, target.position)
        }}
      >
        {tabs.map((tab) => {
          const activePane = tab.panes.find((pane) => pane.id === tab.activePaneId)
          const tabTitle = activePane?.title ?? tab.title
          return (
            <div
              key={tab.id}
              data-tab-id={tab.id}
              className={cn(
                'tab',
                tab.id === activeTabId && 'active',
                draggingTabId === tab.id && 'dragging',
                draggingPane && draggingPane.tabId !== tab.id && 'pane-drop-ready',
                paneOverTabId === tab.id && 'pane-drop-over',
                tabOverTabId === tab.id && 'tab-drop-over',
                tabOverTabId === tab.id && tabDropPosition === 'before' && 'tab-drop-before',
                tabOverTabId === tab.id && tabDropPosition === 'after' && 'tab-drop-after'
              )}
              draggable
              onDragStart={(event) => {
                event.dataTransfer.effectAllowed = 'move'
                event.dataTransfer.setData('text/plain', tab.id)
                setDraggingTabId(tab.id)
              }}
              onDragEnd={() => setDraggingTabId(null)}
              onDragOver={(event) => {
                // Soltar na própria aba não tem efeito; deixa o evento chegar
                // à barra, que cria uma nova aba a partir do painel.
                if (draggingPane) {
                  if (tab.id === draggingPane.tabId) return
                  event.preventDefault()
                  event.stopPropagation()
                  event.dataTransfer.dropEffect = 'move'
                  setPaneOverTabId(tab.id)
                  return
                }
                if (draggingTabId && tab.id !== draggingTabId) {
                  event.preventDefault()
                  event.stopPropagation()
                  event.dataTransfer.dropEffect = 'move'
                  setTabOverTabId(tab.id)
                  setTabDropPosition(tabDropPositionAt(event))
                }
              }}
              onDragLeave={(event) => {
                if (event.currentTarget.contains(event.relatedTarget as Node | null)) return
                setPaneOverTabId(null)
                setTabOverTabId(null)
                setTabDropPosition(null)
              }}
              onDrop={(event) => {
                if (draggingPane) {
                  if (tab.id === draggingPane.tabId) return
                  event.preventDefault()
                  event.stopPropagation()
                  setPaneOverTabId(null)
                  movePane(draggingPane.tabId, draggingPane.paneId, tab.id, 'center')
                  return
                }
                if (draggingTabId && tab.id !== draggingTabId) {
                  event.preventDefault()
                  event.stopPropagation()
                  const position = tabDropPositionAt(event)
                  setTabOverTabId(null)
                  setTabDropPosition(null)
                  moveTab(draggingTabId, tab.id, position)
                }
              }}
              onMouseDown={(event) => {
                if (event.button === 1) {
                  event.preventDefault()
                  closeTab(tab.id)
                }
              }}
              onClick={() => setActiveTab(tab.id)}
              title={`${tabTitle} — ${activePane ? activePane.address : ''} · Arraste para reordenar; solte na área do terminal para dividir a tela`}
            >
              <span className={cn('status-dot', activePane?.status ?? 'disconnected')} />
              <span className="tab-protocol">{protocolLabel(activePane?.protocol ?? tab.protocol)}</span>
              <span className="tab-title">{tabTitle}</span>
              {tab.panes.length > 1 ? <span className="tab-count">{tab.panes.length}</span> : null}
              <button
                type="button"
                className="tab-close"
                draggable={false}
                onDragStart={(event) => event.preventDefault()}
                onClick={(event) => {
                  event.stopPropagation()
                  closeTab(tab.id)
                }}
                aria-label={`Fechar ${tabTitle}`}
              >
                <X size={15} />
              </button>
            </div>
          )
        })}
        <button
          type="button"
          className="tab-new"
          title="Nova conexão (Ctrl+T)"
          onClick={() => setHostPickerOpen(true)}
        >
          <Plus size={16} />
        </button>
        {draggingPane ? <span className="pane-drop-hint">Solte aqui para uma nova aba</span> : null}
      </div>

      <div className="tabbar-actions">
        <button
          type="button"
          className={cn('icon-btn', sidebarMode === 'snippets' && 'active')}
          title="Snippets"
          onClick={() => setSidebarMode(sidebarMode === 'snippets' ? 'hosts' : 'snippets')}
        >
          <Braces size={16} />
        </button>
        <button
          type="button"
          className="icon-btn"
          title="Dividir à direita"
          onClick={() => splitActive('right')}
          disabled={!activeTabId}
        >
          <Columns2 size={16} />
        </button>
        <button
          type="button"
          className="icon-btn"
          title="Dividir abaixo"
          onClick={() => splitActive('bottom')}
          disabled={!activeTabId}
        >
          <Rows2 size={16} />
        </button>
      </div>
    </div>
  )
}
