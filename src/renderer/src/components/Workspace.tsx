import { useEffect, useState } from 'react'
import type { DropZone, TabState } from '@renderer/store/useStore'
import { useStore } from '@renderer/store/useStore'
import { layoutPaneRects } from '@renderer/lib/layout'
import { cn } from '@renderer/lib/utils'
import { TerminalPane } from './TerminalPane'

interface WorkspaceProps {
  tab: TabState
  active: boolean
}

interface DropPreview {
  left: number
  top: number
  width: number
  height: number
}

export function Workspace({ tab, active }: WorkspaceProps): React.JSX.Element {
  const draggingTabId = useStore((state) => state.draggingTabId)
  const draggingPane = useStore((state) => state.draggingPane)
  const movePaneToTab = useStore((state) => state.movePaneToTab)
  const movePane = useStore((state) => state.movePane)
  const [dropZone, setDropZone] = useState<DropZone | null>(null)
  const [dropPaneId, setDropPaneId] = useState<string | null>(null)
  const [dropPreview, setDropPreview] = useState<DropPreview | null>(null)

  const isOtherTab = draggingTabId !== null && draggingTabId !== tab.id
  const isPane = draggingPane !== null
  const paneFromOtherTab = isPane && draggingPane.tabId !== tab.id
  const paneFromSameTab = isPane && draggingPane.tabId === tab.id
  const comesFromAnotherTab = isOtherTab || paneFromOtherTab

  // Não há mais limite de painéis: a árvore de divisões aceita quantos níveis
  // forem necessários, alternando horizontal e vertical.
  const canDrop = active && (isOtherTab || paneFromOtherTab || (paneFromSameTab && tab.panes.length > 1))

  useEffect(() => {
    if (draggingTabId === null && draggingPane === null) {
      setDropZone(null)
      setDropPaneId(null)
      setDropPreview(null)
    }
  }, [draggingTabId, draggingPane])

  const clearDrop = (): void => {
    setDropZone(null)
    setDropPaneId(null)
    setDropPreview(null)
  }

  const paneElementAt = (event: React.DragEvent<HTMLDivElement>): HTMLElement | null => {
    const element = event.target as Element | null
    return (element?.closest?.('.pane-slot') as HTMLElement | null) ?? null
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

  // Retângulo do preview em pixels, relativo ao workspace. Assim o indicador
  // cobre a metade correta mesmo com painéis aninhados.
  const previewFor = (
    event: React.DragEvent<HTMLDivElement>,
    zone: DropZone,
    paneElement: HTMLElement | null
  ): DropPreview => {
    const workspaceRect = event.currentTarget.getBoundingClientRect()
    const rect =
      paneElement?.querySelector<HTMLElement>('.pane')?.getBoundingClientRect() ??
      paneElement?.getBoundingClientRect() ??
      workspaceRect
    const left = rect.left - workspaceRect.left
    const top = rect.top - workspaceRect.top
    const width = rect.width
    const height = rect.height

    switch (zone) {
      case 'left':
        return { left, top, width: width / 2, height }
      case 'right':
        return { left: left + width / 2, top, width: width / 2, height }
      case 'top':
        return { left, top, width, height: height / 2 }
      case 'bottom':
        return { left, top: top + height / 2, width, height: height / 2 }
      default:
        return { left, top, width, height }
    }
  }

  const previewLabel =
    dropZone === 'center'
      ? comesFromAnotherTab
        ? 'Adicionar a esta aba'
        : 'Juntar painéis'
      : dropZone === 'left' || dropZone === 'right'
        ? 'Dividir lado a lado'
        : 'Dividir empilhado'

  const rects = layoutPaneRects(tab.layout)

  return (
    <div
      className={cn('workspace', active && 'active', canDrop && 'can-drop')}
      data-count={tab.panes.length}
      onDragOver={(event) => {
        if (!canDrop) return
        event.preventDefault()
        event.dataTransfer.dropEffect = 'move'
        const paneElement = isPane ? paneElementAt(event) : null
        if (isPane && !paneElement) {
          // Em vãos entre painéis não há destino: evita um preview que não
          // corresponde a nenhuma ação.
          clearDrop()
          return
        }
        const zone = zoneFor(event, isPane, paneElement)
        setDropZone(zone)
        setDropPaneId(isPane ? paneElement?.getAttribute('data-pane-id') ?? null : null)
        setDropPreview(previewFor(event, zone, paneElement))
      }}
      onDragLeave={(event) => {
        if (event.currentTarget.contains(event.relatedTarget as Node | null)) return
        clearDrop()
      }}
      onDrop={(event) => {
        if (!canDrop) return
        event.preventDefault()
        const paneElement = isPane ? paneElementAt(event) : null
        if (isPane && !paneElement) {
          clearDrop()
          return
        }
        const zone = dropZone ?? zoneFor(event, isPane, paneElement)
        const targetPaneId = paneElement?.getAttribute('data-pane-id') ?? undefined
        clearDrop()

        if (draggingPane) {
          movePane(draggingPane.tabId, draggingPane.paneId, tab.id, zone, targetPaneId)
          return
        }
        if (draggingTabId && draggingTabId !== tab.id) {
          movePaneToTab(draggingTabId, tab.id, zone === 'center' ? 'right' : zone)
        }
      }}
    >
      <div className="workspace-layout">
        {tab.panes.map((pane) => {
          const rect = rects.get(pane.id)
          if (!rect) return null
          return (
            <div
              key={pane.id}
              className="pane-slot"
              data-pane-id={pane.id}
              style={{
                left: `${rect.x * 100}%`,
                top: `${rect.y * 100}%`,
                width: `${rect.width * 100}%`,
                height: `${rect.height * 100}%`
              }}
            >
              <TerminalPane
                tab={tab}
                pane={pane}
                active={active && tab.activePaneId === pane.id}
                dropTarget={dropZone === 'center' && dropPaneId === pane.id && paneFromSameTab}
              />
            </div>
          )
        })}
      </div>

      {canDrop && dropZone && dropPreview ? (
        <div
          className={cn('split-preview', dropZone === 'center' && 'center')}
          style={dropPreview}
        >
          <span>{previewLabel}</span>
        </div>
      ) : null}
    </div>
  )
}
