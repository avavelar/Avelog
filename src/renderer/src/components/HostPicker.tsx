import { useMemo, useState } from 'react'
import { Folder, Network, Play, Plus, Search, Server, Star, Terminal, X, Zap } from 'lucide-react'
import type { Host } from '@shared/types'
import { useStore } from '@renderer/store/useStore'
import { cn, formatRelative, protocolLabel } from '@renderer/lib/utils'
import { Modal } from './Modal'

export function HostPicker(): React.JSX.Element | null {
  const open = useStore((state) => state.hostPickerOpen)
  const data = useStore((state) => state.data)
  const tabs = useStore((state) => state.tabs)
  const setHostPickerOpen = useStore((state) => state.setHostPickerOpen)
  const setQuickConnectOpen = useStore((state) => state.setQuickConnectOpen)
  const openHost = useStore((state) => state.openHost)
  const openHostModal = useStore((state) => state.openHostModal)

  const [query, setQuery] = useState('')

  const groups = useMemo(() => new Map((data?.groups ?? []).map((group) => [group.id, group])), [data?.groups])

  const connectedHostIds = useMemo(
    () =>
      new Set(
        tabs.flatMap((tab) =>
          tab.panes
            .filter((pane) => pane.status === 'connected' && pane.hostId)
            .map((pane) => pane.hostId as string)
        )
      ),
    [tabs]
  )

  const hosts = useMemo(
    () =>
      [...(data?.hosts ?? [])].sort((a, b) => {
        if (a.favorite !== b.favorite) return a.favorite ? -1 : 1
        const recent = (b.lastConnectedAt ?? 0) - (a.lastConnectedAt ?? 0)
        return recent !== 0 ? recent : a.label.localeCompare(b.label, 'pt-BR')
      }),
    [data?.hosts]
  )

  const filtered = useMemo(() => {
    const term = query.trim().toLowerCase()
    if (!term) return hosts
    return hosts.filter((host) => {
      const groupName = host.groupId ? groups.get(host.groupId)?.name ?? '' : ''
      return [host.label, host.address, host.username, groupName, ...host.tags].some((value) =>
        value.toLowerCase().includes(term)
      )
    })
  }, [groups, hosts, query])

  if (!open) return null

  const connect = (host: Host): void => {
    setHostPickerOpen(false)
    openHost(host)
  }

  const createHost = (): void => {
    setHostPickerOpen(false)
    openHostModal()
  }

  const quickConnect = (): void => {
    setHostPickerOpen(false)
    setQuickConnectOpen(true)
  }

  return (
    <Modal
      title="Nova conexão"
      subtitle="Escolha um host salvo ou cadastre um novo."
      icon={<Server size={18} />}
      width={620}
      onClose={() => setHostPickerOpen(false)}
      footer={
        <>
          <button type="button" className="btn btn-ghost btn-sm" onClick={quickConnect}>
            <Zap size={14} />
            Conexão rápida
          </button>
          <div className="modal-footer-spacer" />
          <button type="button" className="btn btn-secondary" onClick={createHost}>
            <Plus size={14} />
            Cadastrar novo host
          </button>
        </>
      }
    >
      <div className="host-picker">
        <div className="host-picker-search">
          <Search size={14} />
          <input
            data-autofocus
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            onKeyDown={(event) => {
              if (event.key !== 'Enter') return
              event.preventDefault()
              if (filtered[0]) connect(filtered[0])
            }}
            placeholder="Buscar por nome, endereço, usuário, grupo ou tag"
            spellCheck={false}
          />
          {query ? (
            <button type="button" className="host-picker-clear" onClick={() => setQuery('')} aria-label="Limpar busca">
              <X size={13} />
            </button>
          ) : null}
        </div>

        {hosts.length === 0 ? (
          <div className="host-picker-empty">
            <Server size={28} />
            <strong>Nenhum host cadastrado</strong>
            <span>Cadastre um servidor SSH ou Telnet para começar.</span>
            <button type="button" className="btn btn-primary btn-sm" onClick={createHost}>
              <Plus size={14} />
              Cadastrar host
            </button>
          </div>
        ) : filtered.length === 0 ? (
          <div className="host-picker-empty small">
            <Search size={24} />
            <strong>Nada encontrado</strong>
            <span>Tente outro nome, endereço, grupo ou tag.</span>
          </div>
        ) : (
          <div className="host-picker-list">
            {filtered.map((host) => {
              const group = host.groupId ? groups.get(host.groupId) : undefined
              const connected = connectedHostIds.has(host.id)
              return (
                <button key={host.id} type="button" className="host-picker-item" onClick={() => connect(host)}>
                  <span
                    className="host-badge"
                    style={{
                      color: host.color,
                      background: `color-mix(in srgb, ${host.color} 15%, transparent)`
                    }}
                  >
                    {host.protocol === 'ssh' ? <Terminal size={14} /> : <Network size={14} />}
                    {connected ? <span className="host-connected-dot" /> : null}
                  </span>
                  <span className="host-picker-info">
                    <span className="host-picker-label">
                      {host.label}
                      {host.favorite ? <Star size={10} className="host-fav" fill="currentColor" /> : null}
                    </span>
                    <span className="host-picker-address">
                      {host.username ? `${host.username}@` : ''}
                      {host.address}
                      {host.port !== (host.protocol === 'ssh' ? 22 : 23) ? `:${host.port}` : ''}
                    </span>
                  </span>
                  <span className="host-picker-meta">
                    <span className="host-picker-protocol">{protocolLabel(host.protocol)}</span>
                    {group ? (
                      <span className="host-picker-group">
                        <Folder size={10} />
                        {group.name}
                      </span>
                    ) : null}
                    <span>{host.lastConnectedAt ? formatRelative(host.lastConnectedAt) : 'nunca conectado'}</span>
                  </span>
                  <Play size={13} className={cn('host-picker-play', connected && 'connected')} fill="currentColor" />
                </button>
              )
            })}
          </div>
        )}
      </div>
    </Modal>
  )
}
