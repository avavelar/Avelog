export type SplitZone = 'left' | 'right' | 'top' | 'bottom'
export type DropZone = SplitZone | 'center'

export type SplitDirection = 'row' | 'column'

export interface PaneLayoutNode {
  kind: 'pane'
  paneId: string
}

export interface SplitLayoutNode {
  kind: 'split'
  /** row = lado a lado; column = empilhado. */
  direction: SplitDirection
  /** Fração ocupada pelo primeiro filho (0 a 1). */
  ratio: number
  first: LayoutNode
  second: LayoutNode
}

export type LayoutNode = PaneLayoutNode | SplitLayoutNode

export interface PaneRect {
  x: number
  y: number
  width: number
  height: number
}

export function paneLayout(paneId: string): PaneLayoutNode {
  return { kind: 'pane', paneId }
}

function directionFor(zone: SplitZone): SplitDirection {
  return zone === 'left' || zone === 'right' ? 'row' : 'column'
}

/** Insere um nó ao redor de um painel existente, sem limite de profundidade. */
export function insertLayoutAt(
  node: LayoutNode,
  targetPaneId: string,
  incoming: LayoutNode,
  zone: SplitZone
): LayoutNode {
  if (node.kind === 'pane') {
    if (node.paneId !== targetPaneId) return node
    const incomingFirst = zone === 'left' || zone === 'top'
    return {
      kind: 'split',
      direction: directionFor(zone),
      ratio: 0.5,
      first: incomingFirst ? incoming : node,
      second: incomingFirst ? node : incoming
    }
  }

  const first = insertLayoutAt(node.first, targetPaneId, incoming, zone)
  const second = insertLayoutAt(node.second, targetPaneId, incoming, zone)
  if (first === node.first && second === node.second) return node
  return { ...node, first, second }
}

export function insertPaneLayout(
  node: LayoutNode,
  targetPaneId: string,
  paneId: string,
  zone: SplitZone
): LayoutNode {
  return insertLayoutAt(node, targetPaneId, paneLayout(paneId), zone)
}

/** Divide a raiz inteira, usado ao mover uma aba (com todos os painéis) para outra. */
export function splitRootLayout(root: LayoutNode, incoming: LayoutNode, zone: SplitZone): LayoutNode {
  const incomingFirst = zone === 'left' || zone === 'top'
  return {
    kind: 'split',
    direction: directionFor(zone),
    ratio: 0.5,
    first: incomingFirst ? incoming : root,
    second: incomingFirst ? root : incoming
  }
}

/** Remove um painel e reaproveita o irmão, mantendo a árvore enxuta. */
export function removePaneLayout(node: LayoutNode, paneId: string): LayoutNode | null {
  if (node.kind === 'pane') return node.paneId === paneId ? null : node

  const first = removePaneLayout(node.first, paneId)
  const second = removePaneLayout(node.second, paneId)
  if (!first) return second
  if (!second) return first
  if (first === node.first && second === node.second) return node
  return { ...node, first, second }
}

/** Troca o painel de um nó sem alterar a posição ocupada por ele. */
export function replacePaneLayout(node: LayoutNode, paneId: string, newPaneId: string): LayoutNode {
  if (node.kind === 'pane') {
    return node.paneId === paneId ? { kind: 'pane', paneId: newPaneId } : node
  }

  const first = replacePaneLayout(node.first, paneId, newPaneId)
  const second = replacePaneLayout(node.second, paneId, newPaneId)
  if (first === node.first && second === node.second) return node
  return { ...node, first, second }
}

/** Ordem visual dos painéis, da esquerda para a direita e de cima para baixo. */
export function collectPaneIds(node: LayoutNode): string[] {
  if (node.kind === 'pane') return [node.paneId]
  return [...collectPaneIds(node.first), ...collectPaneIds(node.second)]
}

/** Converte a árvore em retângulos normalizados de 0 a 1. */
export function layoutPaneRects(root: LayoutNode): Map<string, PaneRect> {
  const rects = new Map<string, PaneRect>()

  const walk = (node: LayoutNode, x: number, y: number, width: number, height: number): void => {
    if (node.kind === 'pane') {
      rects.set(node.paneId, { x, y, width, height })
      return
    }

    const ratio = Math.min(0.95, Math.max(0.05, node.ratio))
    if (node.direction === 'row') {
      walk(node.first, x, y, width * ratio, height)
      walk(node.second, x + width * ratio, y, width * (1 - ratio), height)
    } else {
      walk(node.first, x, y, width, height * ratio)
      walk(node.second, x, y + height * ratio, width, height * (1 - ratio))
    }
  }

  walk(root, 0, 0, 1, 1)
  return rects
}
