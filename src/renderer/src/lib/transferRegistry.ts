const transferring = new Set<string>()
const snapshots = new Map<string, string>()
const timers = new Map<string, ReturnType<typeof setTimeout>>()

/**
 * Marca uma conexão que está sendo movida entre painéis. Enquanto a marca
 * existir, o terminal antigo não desconecta a sessão ao ser desmontado.
 */
export function markConnectionTransfer(connectionId: string): void {
  transferring.add(connectionId)
  const current = timers.get(connectionId)
  if (current) clearTimeout(current)
  timers.set(
    connectionId,
    setTimeout(() => {
      transferring.delete(connectionId)
      snapshots.delete(connectionId)
      timers.delete(connectionId)
    }, 10000)
  )
}

export function isConnectionTransferring(connectionId: string): boolean {
  return transferring.has(connectionId)
}

export function finishConnectionTransfer(connectionId: string): void {
  transferring.delete(connectionId)
  const timer = timers.get(connectionId)
  if (timer) clearTimeout(timer)
  timers.delete(connectionId)
}

export function saveTerminalSnapshot(connectionId: string, snapshot: string): void {
  snapshots.set(connectionId, snapshot)
}

export function takeTerminalSnapshot(connectionId: string): string | null {
  const snapshot = snapshots.get(connectionId) ?? null
  snapshots.delete(connectionId)
  return snapshot
}
