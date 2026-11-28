import { useEffect, useMemo, useState } from 'react'
import { createPortal } from 'react-dom'
import {
  Braces,
  ChevronDown,
  ChevronRight,
  Copy,
  Folder,
  FolderPlus,
  KeyRound,
  MoreHorizontal,
  Network,
  Pencil,
  Play,
  Plus,
  Search,
  Server,
  ServerPlus,
  Settings,
  Star,
  Terminal,
  Trash2
} from 'lucide-react'
import type { Group, Host, Snippet } from '@shared/types'
import { api } from '@renderer/lib/api'
import { useStore, activePane } from '@renderer/store/useStore'
import { cn, errorMessage, hostToInput, protocolLabel } from '@renderer/lib/utils'

type HostMenuState = { x: number; y: number; host: Host } | null
type GroupMenuState = { x: number; y: number; group: Group } | null

export function Sidebar(): React.JSX.Element {
  const data = useStore((state) => state.data)
  const tabs = useStore((state) => state.tabs)
  const activeTabId = useStore((state) => state.activeTabId)
  const sidebarMode = useStore((state) => state.sidebarMode)
  const search = useStore((state) => state.search)
  const collapsedGroups = useStore((state) => state.collapsedGroups)
  const setSidebarMode = useStore((state) => state.setSidebarMode)
  const setSearch = useStore((state) => state.setSearch)
  const toggleGroup = useStore((state) => state.toggleGroup)
  const openHost = useStore((state) => state.openHost)
  const openHostModal = useStore((state) => state.openHostModal)
  const openGroupModal = useStore((state) => state.openGroupModal)
  const openSnippetModal = useStore((state) => state.openSnippetModal)
  const setHostPickerOpen = useStore((state) => state.setHostPickerOpen)
  const setKeysOpen = useStore((state) => state.setKeysOpen)
  const setSettingsOpen = useStore((state) => state.setSettingsOpen)
  const setConfirmDialog = useStore((state) => state.setConfirmDialog)
  const addToast = useStore((state) => state.addToast)
  const setData = useStore((state) => state.setData)
  const sendSnippet = useStore((state) => state.sendSnippet)

  const [selectedHostId, setSelectedHostId] = useState<string | null>(null)
  const [hostMenu, setHostMenu] = useState<HostMenuState>(null)
  const [groupMenu, setGroupMenu] = useState<GroupMenuState>(null)

  const currentPane = activePane(useStore.getState())
  const activeHostId = currentPane?.pane.hostId ?? null

  const query = search.trim().toLowerCase()
  const hosts = data?.hosts ?? []
  const groups = data?.groups ?? []
  const snippets = data?.snippets ?? []

  const filteredHosts = useMemo(
    () =>
      hosts.filter((host) => {
        if (!query) return true
        return [host.label, host.address, host.username, protocolLabel(host.protocol), ...host.tags]
          .join(' ')
          .toLowerCase()
          .includes(query)
      }),
    [hosts, query]
  )

  const favorites = filteredHosts.filter((host) => host.favorite)
  const ungrouped = filteredHosts.filter((host) => !host.groupId)
  const filteredSnippets = useMemo(
    () =>
      snippets.filter((snippet) =>
        query ? `${snippet.name} ${snippet.command}`.toLowerCase().includes(query) : true
      ),
    [snippets, query]
  )

  useEffect(() => {
    if (!hostMenu && !groupMenu) return
    const close = (): void => {
      setHostMenu(null)
      setGroupMenu(null)
    }
    const onKey = (event: KeyboardEvent): void => {
      if (event.key === 'Escape') close()
    }
    window.addEventListener('mousedown', close)
    window.addEventListener('blur', close)
    window.addEventListener('keydown', onKey)
    return () => {
      window.removeEventListener('mousedown', close)
      window.removeEventListener('blur', close)
      window.removeEventListener('keydown', onKey)
    }
  }, [hostMenu, groupMenu])

  const toggleFavorite = async (host: Host): Promise<void> => {
    try {
      const next = await api.hosts.save({ ...hostToInput(host), favorite: !host.favorite })
      setData(next)
    } catch (error) {
      addToast({ kind: 'error', title: 'Não foi possível atualizar o host', message: errorMessage(error) })
    }
  }

  const duplicateHost = async (host: Host): Promise<void> => {
    try {
      const next = await api.hosts.duplicate(host.id)
      setData(next)
      addToast({ kind: 'success', title: 'Host duplicado', message: `${host.label} (cópia)` })
    } catch (error) {
      addToast({ kind: 'error', title: 'Não foi possível duplicar', message: errorMessage(error) })
    }
  }

  const removeHost = (host: Host): void => {
    setConfirmDialog({
      title: 'Excluir host',
      message: `Tem certeza que deseja excluir "${host.label}"? As sessões abertas continuam ativas.`,
      confirmLabel: 'Excluir',
      danger: true,
      onConfirm: async () => {
        try {
          const next = await api.hosts.remove(host.id)
          setData(next)
          if (selectedHostId === host.id) setSelectedHostId(null)
          addToast({ kind: 'success', title: 'Host excluído', message: host.label })
        } catch (error) {
          addToast({ kind: 'error', title: 'Não foi possível excluir', message: errorMessage(error) })
        }
      }
    })
  }

  const removeGroup = (group: Group): void => {
    setConfirmDialog({
      title: 'Excluir grupo',
      message: `Excluir o grupo "${group.name}"? Os hosts dentro dele serão mantidos em "Geral".`,
      confirmLabel: 'Excluir grupo',
      danger: true,
      onConfirm: async () => {
        try {
          const next = await api.groups.remove(group.id)
          setData(next)
          addToast({ kind: 'success', title: 'Grupo excluído', message: group.name })
        } catch (error) {
          addToast({ kind: 'error', title: 'Não foi possível excluir o grupo', message: errorMessage(error) })
        }
      }
    })
  }

  const removeSnippet = (snippet: Snippet): void => {
    setConfirmDialog({
      title: 'Excluir snippet',
      message: `Excluir "${snippet.name}"?`,
      confirmLabel: 'Excluir',
      danger: true,
      onConfirm: async () => {
        try {
          const next = await api.snippets.remove(snippet.id)
          setData(next)
          addToast({ kind: 'success', title: 'Snippet excluído', message: snippet.name })
        } catch (error) {
          addToast({ kind: 'error', title: 'Não foi possível excluir', message: errorMessage(error) })
        }
      }
    })
  }

  const openHostMenu = (event: React.MouseEvent, host: Host): void => {
    event.preventDefault()
    event.stopPropagation()
    setSelectedHostId(host.id)
    setGroupMenu(null)
    setHostMenu({ x: event.clientX, y: event.clientY, host })
  }

  const openGroupMenu = (event: React.MouseEvent, group: Group): void => {
    event.preventDefault()
    event.stopPropagation()
    setHostMenu(null)
    setGroupMenu({ x: event.clientX, y: event.clientY, group })
  }

  const connectedHostIds = new Set(
    tabs.flatMap((tab) => tab.panes.filter((pane) => pane.status === 'connected' && pane.hostId).map((pane) => pane.hostId))
  )

  const renderHost = (host: Host): React.JSX.Element => {
    const isActive = activeHostId === host.id
    const isConnected = connectedHostIds.has(host.id)
    return (
      <div
        key={host.id}
        className={cn(
          'host-row',
          selectedHostId === host.id && 'selected',
          isActive && 'active'
        )}
        onClick={() => setSelectedHostId(host.id)}
        onDoubleClick={() => openHost(host)}
        onContextMenu={(event) => openHostMenu(event, host)}
        title={`${host.label}\n${host.username ? `${host.username}@` : ''}${host.address}:${host.port}`}
      >
        <div
          className="host-badge"
          style={{
            color: host.color,
            background: `color-mix(in srgb, ${host.color} 15%, transparent)`
          }}
        >
          {host.protocol === 'ssh' ? <Terminal size={14} /> : <Network size={14} />}
          {isConnected ? <span className="host-connected-dot" /> : null}
        </div>
        <div className="host-info">
          <span className="host-label">
            {host.label}
            {host.favorite ? <Star size={10} className="host-fav" fill="currentColor" /> : null}
          </span>
          <span className="host-address">
            {host.username ? `${host.username}@` : ''}
            {host.address}
            {host.port !== (host.protocol === 'ssh' ? 22 : 23) ? `:${host.port}` : ''}
          </span>
        </div>
        <div className="host-actions">
          <button
            type="button"
            className="row-action"
            title={host.favorite ? 'Remover dos favoritos' : 'Adicionar aos favoritos'}
            onClick={(event) => {
              event.stopPropagation()
              void toggleFavorite(host)
            }}
          >
            <Star size={13} fill={host.favorite ? 'currentColor' : 'none'} />
          </button>
          <button
            type="button"
            className="row-action row-connect"
            title="Conectar"
            onClick={(event) => {
              event.stopPropagation()
              openHost(host)
            }}
          >
            <Play size={13} fill="currentColor" />
          </button>
        </div>
      </div>
    )
  }

  const renderGroup = (group: Group): React.JSX.Element => {
    const groupHosts = filteredHosts.filter((host) => host.groupId === group.id)
    const collapsed = collapsedGroups.includes(group.id) && !query
    return (
      <div className="group" key={group.id}>
        <div className="group-header" onClick={() => toggleGroup(group.id)} onContextMenu={(event) => openGroupMenu(event, group)}>
          <span className="group-chevron">{collapsed ? <ChevronRight size={13} /> : <ChevronDown size={13} />}</span>
          <Folder size={14} style={{ color: group.color }} />
          <span className="group-name">{group.name}</span>
          <span className="group-count">{groupHosts.length}</span>
          <div className="group-actions">
            <button
              type="button"
              className="row-action"
              title="Novo host neste grupo"
              onClick={(event) => {
                event.stopPropagation()
                openHostModal(undefined, { groupId: group.id, protocol: 'ssh', port: 22 })
              }}
            >
              <Plus size={13} />
            </button>
            <button
              type="button"
              className="row-action"
              title="Opções do grupo"
              onClick={(event) => {
                event.stopPropagation()
                setGroupMenu({ x: event.clientX, y: event.clientY, group })
              }}
            >
              <MoreHorizontal size={14} />
            </button>
          </div>
        </div>
        {!collapsed ? <div className="group-hosts">{groupHosts.map(renderHost)}</div> : null}
      </div>
    )
  }

  return (
    <aside className="sidebar">
      <div className="sidebar-top">
        <div className="sidebar-tabs">
          <button
            type="button"
            className={cn('sidebar-tab', sidebarMode === 'hosts' && 'active')}
            onClick={() => setSidebarMode('hosts')}
          >
            <Server size={14} />
            Hosts
            <span>{hosts.length}</span>
          </button>
          <button
            type="button"
            className={cn('sidebar-tab', sidebarMode === 'snippets' && 'active')}
            onClick={() => setSidebarMode('snippets')}
          >
            <Braces size={14} />
            Snippets
            <span>{snippets.length}</span>
          </button>
        </div>

        <div className="sidebar-search">
          <Search size={14} />
          <input
            id="host-search"
            value={search}
            onChange={(event) => setSearch(event.target.value)}
            placeholder={sidebarMode === 'hosts' ? 'Buscar hosts, grupos, tags…' : 'Buscar snippets…'}
            spellCheck={false}
          />
          {search ? (
            <button type="button" className="search-clear" onClick={() => setSearch('')} aria-label="Limpar busca">
              ×
            </button>
          ) : (
            <kbd>Ctrl K</kbd>
          )}
        </div>

        <button
          type="button"
          className="btn btn-primary sidebar-new"
          onClick={() => (sidebarMode === 'hosts' ? setHostPickerOpen(true) : openSnippetModal())}
        >
          <Plus size={15} />
          {sidebarMode === 'hosts' ? 'Nova conexão' : 'Novo snippet'}
        </button>
      </div>

      <div className="sidebar-content">
        {sidebarMode === 'hosts' ? (
          <>
            {favorites.length > 0 ? (
              <section className="sidebar-section">
                <div className="section-heading">
                  <span>
                    <Star size={12} fill="currentColor" /> Favoritos
                  </span>
                  <span className="section-count">{favorites.length}</span>
                </div>
                {favorites.map(renderHost)}
              </section>
            ) : null}

            <section className="sidebar-section">
              <div className="section-heading">
                <span>Grupos e hosts</span>
                <div className="section-actions">
                  <button
                    type="button"
                    className="row-action"
                    title="Novo grupo"
                    onClick={() => openGroupModal()}
                  >
                    <FolderPlus size={14} />
                  </button>
                  <button
                    type="button"
                    className="row-action"
                    title="Novo host"
                    onClick={() => openHostModal()}
                  >
                    <ServerPlus size={14} />
                  </button>
                </div>
              </div>

              {groups.map(renderGroup)}

              {ungrouped.length > 0 ? (
                <div className="group">
                  <div className="group-header ungrouped-header">
                    <span className="group-chevron">
                      <ChevronDown size={13} />
                    </span>
                    <Folder size={14} className="muted-icon" />
                    <span className="group-name">Geral</span>
                    <span className="group-count">{ungrouped.length}</span>
                  </div>
                  <div className="group-hosts">{ungrouped.map(renderHost)}</div>
                </div>
              ) : null}

              {hosts.length === 0 ? (
                <div className="sidebar-empty">
                  <Server size={26} />
                  <strong>Nenhum host ainda</strong>
                  <span>Cadastre um servidor SSH ou Telnet para começar.</span>
                  <button type="button" className="btn btn-secondary btn-sm" onClick={() => openHostModal()}>
                    <Plus size={14} />
                    Cadastrar host
                  </button>
                </div>
              ) : filteredHosts.length === 0 ? (
                <div className="sidebar-empty small">
                  <Search size={22} />
                  <strong>Nada encontrado</strong>
                  <span>Tente outro nome, endereço ou tag.</span>
                </div>
              ) : null}
            </section>
          </>
        ) : (
          <section className="sidebar-section">
            <div className="section-heading">
              <span>Snippets de comando</span>
              <div className="section-actions">
                <button type="button" className="row-action" title="Novo snippet" onClick={() => openSnippetModal()}>
                  <Plus size={14} />
                </button>
              </div>
            </div>

            {filteredSnippets.map((snippet) => (
              <div key={snippet.id} className="snippet-row" onDoubleClick={() => sendSnippet(snippet.command)}>
                <div className="snippet-icon">
                  <Braces size={14} />
                </div>
                <div className="snippet-info">
                  <span className="snippet-name">{snippet.name}</span>
                  <span className="snippet-command">{snippet.command}</span>
                </div>
                <div className="snippet-actions">
                  <button
                    type="button"
                    className="row-action"
                    title="Executar no terminal ativo"
                    onClick={() => sendSnippet(snippet.command)}
                  >
                    <Play size={13} fill="currentColor" />
                  </button>
                  <button
                    type="button"
                    className="row-action"
                    title="Editar snippet"
                    onClick={() => openSnippetModal(snippet.id)}
                  >
                    <Pencil size={13} />
                  </button>
                  <button
                    type="button"
                    className="row-action danger"
                    title="Excluir snippet"
                    onClick={() => removeSnippet(snippet)}
                  >
                    <Trash2 size={13} />
                  </button>
                </div>
              </div>
            ))}

            {snippets.length === 0 ? (
              <div className="sidebar-empty">
                <Braces size={26} />
                <strong>Nenhum snippet</strong>
                <span>Salve comandos frequentes e envie com um clique.</span>
                <button type="button" className="btn btn-secondary btn-sm" onClick={() => openSnippetModal()}>
                  <Plus size={14} />
                  Criar snippet
                </button>
              </div>
            ) : filteredSnippets.length === 0 ? (
              <div className="sidebar-empty small">
                <Search size={22} />
                <strong>Nada encontrado</strong>
                <span>Tente outro nome ou comando.</span>
              </div>
            ) : null}
          </section>
        )}
      </div>

      <div className="sidebar-footer">
        <button type="button" className="sidebar-footer-btn" onClick={() => setKeysOpen(true)}>
          <KeyRound size={15} />
          <span>Chaves SSH</span>
          <span className="footer-badge">{data?.keys.length ?? 0}</span>
        </button>
        <button type="button" className="sidebar-footer-btn" onClick={() => setSettingsOpen(true)}>
          <Settings size={15} />
          <span>Configurações</span>
        </button>
      </div>

      {hostMenu
        ? createPortal(
            <div
              className="context-menu"
              style={{
                left: Math.min(hostMenu.x, window.innerWidth - 220),
                top: Math.min(hostMenu.y, window.innerHeight - 300)
              }}
              onMouseDown={(event) => event.stopPropagation()}
              onClick={() => setHostMenu(null)}
              onContextMenu={(event) => event.preventDefault()}
            >
              <button type="button" onClick={() => openHost(hostMenu.host)}>
                <Play size={14} />
                Conectar
              </button>
              <button type="button" onClick={() => openHostModal(hostMenu.host.id)}>
                <Pencil size={14} />
                Editar host
              </button>
              <button type="button" onClick={() => void duplicateHost(hostMenu.host)}>
                <Copy size={14} />
                Duplicar
              </button>
              <button type="button" onClick={() => void toggleFavorite(hostMenu.host)}>
                <Star size={14} fill={hostMenu.host.favorite ? 'currentColor' : 'none'} />
                {hostMenu.host.favorite ? 'Remover dos favoritos' : 'Favoritar'}
              </button>
              <div className="context-separator" />
              <button type="button" className="danger" onClick={() => removeHost(hostMenu.host)}>
                <Trash2 size={14} />
                Excluir host
              </button>
            </div>,
            document.body
          )
        : null}

      {groupMenu
        ? createPortal(
            <div
              className="context-menu"
              style={{
                left: Math.min(groupMenu.x, window.innerWidth - 220),
                top: Math.min(groupMenu.y, window.innerHeight - 220)
              }}
              onMouseDown={(event) => event.stopPropagation()}
              onClick={() => setGroupMenu(null)}
              onContextMenu={(event) => event.preventDefault()}
            >
              <button type="button" onClick={() => openGroupModal(groupMenu.group.id)}>
                <Pencil size={14} />
                Editar grupo
              </button>
              <button
                type="button"
                onClick={() => openHostModal(undefined, { groupId: groupMenu.group.id, protocol: 'ssh', port: 22 })}
              >
                <ServerPlus size={14} />
                Novo host no grupo
              </button>
              <div className="context-separator" />
              <button type="button" className="danger" onClick={() => removeGroup(groupMenu.group)}>
                <Trash2 size={14} />
                Excluir grupo
              </button>
            </div>,
            document.body
          )
        : null}
    </aside>
  )
}
