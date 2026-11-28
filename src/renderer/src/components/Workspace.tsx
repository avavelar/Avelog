import { useEffect, useState } from 'react'
import type { DropZone, TabState } from '@renderer/store/useStore'
import { useStore } from '@renderer/store/useStore'
import { cn } from '@renderer/lib/utils'
import { TerminalPane } from './TerminalPane'

interface WorkspaceProps {
  tab: TabState
  active: boolean
}

export function Workspace({ tab, active }: WorkspaceProps): React.JSX.Element {
  const draggingTabId = useStore((state) => state.draggingTabId)
  const draggingTabPaneCount = useStore(
    (state) => state.tabs.find((item) => item.id === state.draggingTabId)?.panes.length ?? 1
  )
  const draggingPane = useStore((state) => state.draggingPane)
  const movePaneToTab = useStore((state) => state.movePaneToTab)
  const movePane = useStore((state) => state.movePane)
  const [dropZone, setDropZone] = useState<DropZone | null>(null)
  const [dropPaneId, setDropPaneId] = useState<string | null>(null)

  const isOtherTab = draggingTabId !== null && draggingTabId !== tab.id
  const isPane = draggingPane !== null
  const paneFromOtherTab = isPane && draggingPane.tabId !== tab.id
  const paneFromSameTab = isPane && draggingPane.tabId === tab.id
  const comesFromAnotherTab = isOtherTab || paneFromOtherTab

  // O arrasto só reorganiza sessões existentes. Arrastar uma aba para a
  // própria área não cria uma conexão nova; para dividir, arraste outra aba.
  const canDrop =
    active &&
    (isOtherTab
      ? tab.panes.length + draggingTabPaneCount <= 4
      : paneFromOtherTab
        ? tab.panes.length < 4
        : paneFromSameTab
          ? tab.panes.length > 1
          : false)

  useEffect(() => {
    if (draggingTabId === null && draggingPane === null) {
      setDropZone(null)
      setDropPaneId(null)
    }
  }, [draggingTabId, draggingPane])

  const paneElementAt = (event: React.DragEvent<HTMLDivElement>): HTMLElement | null => {
    const element = event.target as Element | null
    return (element?.closest?.('.pane') as HTMLElement | null) ?? null
  }

  const zoneFor = (
    event: React.DragEvent<HTMLDivElement>,
    allowCenter: boolean,
    reference?: HTMLElement | null
  ): DropZone => {
    const rect = (reference ?? event.currentTarget).getBoundingClientRect()
    const x = (event.clientX - rect.left) / Math.max(1, rect.width)
    const y = (event.clientY - rect.top) / Math.max(1, rect.height)
    const distances: Array<{ zone: DropZone; value: number }> = [
      { zone: 'left', value: x },
      { zone: 'right', value: 1 - x },
      { zone: 'top', value: y },
      { zone: 'bottom', value: 1 - y }
    ]
    distances.sort((a, b) => a.value - b.value)
    if (allowCenter && distances[0].value > 0.28) return 'center'
    return distances[0].zone
  }

  const previewLabel =
    dropZone === 'center'
      ? comesFromAnotherTab
        ? 'Adicionar a esta aba'
        : 'Juntar painéis'
      : dropZone === 'left' || dropZone === 'right'
        ? 'Dividir lado a lado'
        : 'Dividir empilhado'

  return (
    <div
      className={cn('workspace', active && 'active', canDrop && 'can-drop')}
      data-count={tab.panes.length}
      data-layout={tab.layout}
      onDragOver={(event) => {
        if (!canDrop) return
        event.preventDefault()
        event.dataTransfer.dropEffect = 'move'
        const paneElement = isPane ? paneElementAt(event) : null
        if (isPane && !paneElement) {
          // Em vãos entre painéis não há destino: evita um preview que não
          // corresponde a nenhuma ação.
          setDropZone(null)
          setDropPaneId(null)
          return
        }
        setDropZone(zoneFor(event, isPane, paneElement))
        setDropPaneId(isPane ? paneElement?.getAttribute('data-pane-id') ?? null : null)
      }}
      onDragLeave={(event) => {
        if (event.currentTarget.contains(event.relatedTarget as Node | null)) return
        setDropZone(null)
        setDropPaneId(null)
      }}
      onDrop={(event) => {
        if (!canDrop) return
        event.preventDefault()
        const paneElement = isPane ? paneElementAt(event) : null
        if (isPane && !paneElement) {
          setDropZone(null)
          setDropPaneId(null)
          return
        }
        const zone = dropZone ?? zoneFor(event, isPane, paneElement)
        const targetPaneId = paneElement?.getAttribute('data-pane-id') ?? undefined
        setDropZone(null)
        setDropPaneId(null)

        if (draggingPane) {
          movePane(draggingPane.tabId, draggingPane.paneId, tab.id, zone, targetPaneId)
          return
        }
        if (draggingTabId && draggingTabId !== tab.id) {
          movePaneToTab(draggingTabId, tab.id, zone === 'center' ? 'right' : zone)
        }
      }}
    >
      {tab.panes.map((pane) => (
        <TerminalPane
          key={pane.id}
          tab={tab}
          pane={pane}
          active={active && tab.activePaneId === pane.id}
          dropTarget={dropZone === 'center' && dropPaneId === pane.id && paneFromSameTab}
        />
      ))}

      {canDrop && dropZone ? (
        <div className={cn('split-preview', dropZone)}>
          <span>{previewLabel}</span>
        </div>
      ) : null}
    </div>
  )
}
