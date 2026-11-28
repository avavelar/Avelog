export interface TerminalHandle {
  copy: () => void
  paste: () => Promise<void>
  selectAll: () => void
  clear: () => void
  focus: () => void
  hasSelection: () => boolean
}

const registry = new Map<string, TerminalHandle>()

export function registerTerminal(connectionId: string, handle: TerminalHandle): () => void {
  registry.set(connectionId, handle)
  return () => {
    if (registry.get(connectionId) === handle) registry.delete(connectionId)
  }
}

export function getTerminal(connectionId: string): TerminalHandle | undefined {
  return registry.get(connectionId)
}
