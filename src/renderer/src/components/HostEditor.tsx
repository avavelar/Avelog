import { useState } from 'react'
import {
  Eye,
  EyeOff,
  FolderPlus,
  KeyRound,
  Network,
  Server,
  ShieldCheck,
  Sparkles,
  Terminal,
  Trash2
} from 'lucide-react'
import type { AuthMethod, HostInput, Protocol } from '@shared/types'
import { api } from '@renderer/lib/api'
import { useStore } from '@renderer/store/useStore'
import { cn, errorMessage, HOST_COLORS } from '@renderer/lib/utils'
import { Modal } from './Modal'

export function HostEditor(): React.JSX.Element | null {
  const hostModal = useStore((state) => state.hostModal)
  const data = useStore((state) => state.data)
  const closeHostModal = useStore((state) => state.closeHostModal)
  const setData = useStore((state) => state.setData)
  const openHost = useStore((state) => state.openHost)
  const addToast = useStore((state) => state.addToast)
  const setConfirmDialog = useStore((state) => state.setConfirmDialog)
  const setKeysOpen = useStore((state) => state.setKeysOpen)
  const openGroupModal = useStore((state) => state.openGroupModal)

  const host = hostModal?.hostId ? data?.hosts.find((item) => item.id === hostModal.hostId) : undefined
  const defaults = hostModal?.defaults

  const [label, setLabel] = useState(host?.label ?? defaults?.label ?? '')
  const [address, setAddress] = useState(host?.address ?? defaults?.address ?? '')
  const [protocol, setProtocol] = useState<Protocol>(host?.protocol ?? defaults?.protocol ?? 'ssh')
  const [port, setPort] = useState(String(host?.port ?? defaults?.port ?? 22))
  const [portTouched, setPortTouched] = useState(Boolean(host) || Boolean(defaults?.port))
  const [username, setUsername] = useState(host?.username ?? defaults?.username ?? '')
  const [authMethod, setAuthMethod] = useState<AuthMethod>(host?.authMethod ?? defaults?.authMethod ?? 'auto')
  const [password, setPassword] = useState(defaults?.password ?? '')
  const [showPassword, setShowPassword] = useState(false)
  const [removePassword, setRemovePassword] = useState(false)
  const [keyId, setKeyId] = useState(host?.keyId ?? defaults?.keyId ?? '')
  const [groupId, setGroupId] = useState(host?.groupId ?? defaults?.groupId ?? '')
  const [color, setColor] = useState(host?.color ?? defaults?.color ?? '#8b7cff')
  const [favorite, setFavorite] = useState(host?.favorite ?? defaults?.favorite ?? false)
  const [tags, setTags] = useState((host?.tags ?? defaults?.tags ?? []).join(', '))
  const [saving, setSaving] = useState(false)
  const [error, setError] = useState('')

  if (!hostModal) return null

  const changeProtocol = (next: Protocol): void => {
    if (next === protocol) return
    setProtocol(next)
    if (!portTouched) setPort(next === 'ssh' ? '22' : '23')
  }

  const submit = async (connectAfter: boolean): Promise<void> => {
    setError('')
    if (!label.trim()) {
      setError('Informe um nome para identificar o host.')
      return
    }
    if (!address.trim()) {
      setError('Informe o endereço do host.')
      return
    }
    const portNumber = Number(port)
    if (!Number.isFinite(portNumber) || portNumber < 1 || portNumber > 65535) {
      setError('A porta deve estar entre 1 e 65535.')
      return
    }
    if (protocol === 'ssh' && !username.trim()) {
      setError('Informe o usuário SSH.')
      return
    }
    if (protocol === 'ssh' && authMethod === 'key' && !keyId) {
      setError('Selecione uma chave SSH para este host.')
      return
    }

    const input: HostInput = {
      id: host?.id,
      label: label.trim(),
      address: address.trim(),
      port: Math.round(portNumber),
      protocol,
      username: username.trim(),
      authMethod,
      password: removePassword ? null : password.length > 0 ? password : undefined,
      keyId: protocol === 'ssh' ? keyId || null : null,
      groupId: groupId || null,
      color,
      tags: tags
        .split(',')
        .map((tag) => tag.trim())
        .filter(Boolean),
      favorite
    }

    setSaving(true)
    try {
      const beforeIds = new Set(data?.hosts.map((item) => item.id) ?? [])
      const next = await api.hosts.save(input)
      setData(next)
      const saved = host
        ? next.hosts.find((item) => item.id === host.id)
        : next.hosts.filter((item) => !beforeIds.has(item.id)).sort((a, b) => b.updatedAt - a.updatedAt)[0]
      closeHostModal()
      addToast({
        kind: 'success',
        title: host ? 'Host atualizado' : 'Host cadastrado',
        message: `${input.label} · ${input.address}:${input.port}`
      })
      if (connectAfter && saved) openHost(saved)
    } catch (submitError) {
      setError(errorMessage(submitError))
    } finally {
      setSaving(false)
    }
  }

  const remove = (): void => {
    if (!host) return
    setConfirmDialog({
      title: 'Excluir host',
      message: `Tem certeza que deseja excluir "${host.label}"? As sessões abertas continuam ativas.`,
      confirmLabel: 'Excluir',
      danger: true,
      onConfirm: async () => {
        try {
          const next = await api.hosts.remove(host.id)
          setData(next)
          closeHostModal()
          addToast({ kind: 'success', title: 'Host excluído', message: host.label })
        } catch (deleteError) {
          addToast({ kind: 'error', title: 'Não foi possível excluir', message: errorMessage(deleteError) })
        }
      }
    })
  }

  return (
    <Modal
      title={host ? 'Editar host' : 'Novo host'}
      subtitle={host ? `${host.address}:${host.port}` : 'Salve uma conexão no cofre local'}
      icon={host ? <Server size={18} /> : <Server size={18} />}
      onClose={closeHostModal}
      width={620}
      footer={
        <>
          {host ? (
            <button type="button" className="btn btn-danger-ghost" onClick={remove} disabled={saving}>
              <Trash2 size={14} />
              Excluir
            </button>
          ) : null}
          <div className="modal-footer-spacer" />
          <button type="button" className="btn btn-secondary" onClick={closeHostModal} disabled={saving}>
            Cancelar
          </button>
          <button type="button" className="btn btn-secondary" onClick={() => void submit(false)} disabled={saving}>
            Salvar
          </button>
          <button type="button" className="btn btn-primary" onClick={() => void submit(true)} disabled={saving}>
            {saving ? 'Salvando…' : 'Salvar e conectar'}
          </button>
        </>
      }
    >
      <div
        className="form-stack"
        onKeyDown={(event) => {
          if (event.key === 'Enter' && !event.shiftKey && (event.target as HTMLElement).tagName !== 'TEXTAREA') {
            event.preventDefault()
            void submit(false)
          }
        }}
      >
        {error ? <div className="form-error">{error}</div> : null}

        <div className="field">
          <label htmlFor="host-label">Nome</label>
          <input
            id="host-label"
            data-autofocus
            value={label}
            onChange={(event) => setLabel(event.target.value)}
            placeholder="Ex.: Servidor de produção"
            spellCheck={false}
          />
        </div>

        <div className="field">
          <label>Protocolo</label>
          <div className="segmented">
            <button
              type="button"
              className={cn(protocol === 'ssh' && 'active')}
              onClick={() => changeProtocol('ssh')}
            >
              <Terminal size={14} />
              SSH
            </button>
            <button
              type="button"
              className={cn(protocol === 'telnet' && 'active')}
              onClick={() => changeProtocol('telnet')}
            >
              <Network size={14} />
              Telnet
            </button>
          </div>
        </div>

        <div className="field-row">
          <div className="field grow">
            <label htmlFor="host-address">Endereço</label>
            <input
              id="host-address"
              value={address}
              onChange={(event) => setAddress(event.target.value)}
              placeholder="192.168.0.10 ou servidor.exemplo.com"
              spellCheck={false}
            />
          </div>
          <div className="field port-field">
            <label htmlFor="host-port">Porta</label>
            <input
              id="host-port"
              value={port}
              inputMode="numeric"
              onChange={(event) => {
                setPortTouched(true)
                setPort(event.target.value.replace(/[^0-9]/g, ''))
              }}
              placeholder={protocol === 'ssh' ? '22' : '23'}
            />
          </div>
        </div>

        <div className="field-row">
          <div className="field grow">
            <label htmlFor="host-group">Grupo</label>
            <div className="input-with-button">
              <select id="host-group" value={groupId} onChange={(event) => setGroupId(event.target.value)}>
                <option value="">Geral</option>
                {data?.groups.map((group) => (
                  <option key={group.id} value={group.id}>
                    {group.name}
                  </option>
                ))}
              </select>
              <button type="button" className="btn btn-secondary btn-sm" onClick={() => openGroupModal()}>
                <FolderPlus size={14} />
                Novo
              </button>
            </div>
          </div>
          <div className="field">
            <label>Cor</label>
            <div className="color-row">
              {HOST_COLORS.map((swatch) => (
                <button
                  key={swatch}
                  type="button"
                  className={cn('color-swatch', color === swatch && 'active')}
                  style={{ background: swatch }}
                  onClick={() => setColor(swatch)}
                  aria-label={`Cor ${swatch}`}
                />
              ))}
            </div>
          </div>
        </div>

        <div className="field">
          <label htmlFor="host-tags">Tags</label>
          <input
            id="host-tags"
            value={tags}
            onChange={(event) => setTags(event.target.value)}
            placeholder="produção, banco, cliente-x"
            spellCheck={false}
          />
          <span className="field-hint">Separe as tags por vírgula.</span>
        </div>

        <label className="switch-row">
          <span>
            <strong>Favorito</strong>
            <span>Mantenha este host no topo da barra lateral.</span>
          </span>
          <button
            type="button"
            role="switch"
            aria-checked={favorite}
            className={cn('switch', favorite && 'on')}
            onClick={() => setFavorite((value) => !value)}
          >
            <span />
          </button>
        </label>

        {protocol === 'ssh' ? (
          <div className="form-section">
            <div className="form-section-title">
              <ShieldCheck size={15} />
              Autenticação SSH
            </div>

            <div className="field">
              <label htmlFor="host-user">Usuário</label>
              <input
                id="host-user"
                value={username}
                onChange={(event) => setUsername(event.target.value)}
                placeholder="root, ubuntu, admin…"
                spellCheck={false}
              />
            </div>

            <div className="field">
              <label>Autenticação</label>
              <div className="segmented four">
                <button
                  type="button"
                  className={cn(authMethod === 'auto' && 'active')}
                  onClick={() => setAuthMethod('auto')}
                >
                  Automática
                </button>
                <button
                  type="button"
                  className={cn(authMethod === 'password' && 'active')}
                  onClick={() => setAuthMethod('password')}
                >
                  Senha
                </button>
                <button
                  type="button"
                  className={cn(authMethod === 'key' && 'active')}
                  onClick={() => setAuthMethod('key')}
                >
                  Chave SSH
                </button>
                <button
                  type="button"
                  className={cn(authMethod === 'agent' && 'active')}
                  onClick={() => setAuthMethod('agent')}
                >
                  Agente SSH
                </button>
              </div>
            </div>

            {authMethod === 'auto' || authMethod === 'password' ? (
              <div className="field">
                <label htmlFor="host-password">{authMethod === 'password' ? 'Senha' : 'Senha (opcional)'}</label>
                <div className="input-with-icon">
                  <input
                    id="host-password"
                    type={showPassword ? 'text' : 'password'}
                    value={password}
                    onChange={(event) => {
                      setPassword(event.target.value)
                      if (event.target.value.length > 0) setRemovePassword(false)
                    }}
                    placeholder={
                      host?.hasPassword
                        ? 'Deixe em branco para manter a senha salva'
                        : authMethod === 'password'
                          ? 'Senha do host'
                          : 'Deixe em branco para usar chaves ou agente'
                    }
                    autoComplete="new-password"
                    spellCheck={false}
                  />
                  <button
                    type="button"
                    className="input-icon-button"
                    onClick={() => setShowPassword((value) => !value)}
                    title={showPassword ? 'Ocultar senha' : 'Mostrar senha'}
                  >
                    {showPassword ? <EyeOff size={15} /> : <Eye size={15} />}
                  </button>
                </div>
                {host?.hasPassword ? (
                  <div className="field-inline">
                    <span className="field-hint">Senha salva no cofre.</span>
                    <button
                      type="button"
                      className="link-button"
                      onClick={() => setRemovePassword((value) => !value)}
                    >
                      {removePassword ? 'Manter senha salva' : 'Remover senha salva'}
                    </button>
                  </div>
                ) : null}
                <span className="field-hint">
                  {removePassword
                    ? 'A senha salva será removida ao salvar.'
                    : authMethod === 'password'
                      ? 'A senha é criptografada pelo DPAPI do Windows e fica no cofre local.'
                      : 'Opcional. A senha é criptografada pelo DPAPI e usada na conexão automática.'}
                </span>
              </div>
            ) : null}

            {authMethod === 'auto' ? (
              <div className="info-box">
                <Sparkles size={15} />
                <span>
                  O Avelog tenta automaticamente a senha salva, as chaves cadastradas e o agente SSH do Windows. Se
                  nada estiver configurado, a senha é solicitada ao conectar.
                </span>
              </div>
            ) : null}

            {authMethod === 'key' ? (
              <div className="field">
                <label htmlFor="host-key">Chave privada</label>
                <div className="input-with-button">
                  <select id="host-key" value={keyId} onChange={(event) => setKeyId(event.target.value)}>
                    <option value="">Selecione uma chave…</option>
                    {data?.keys.map((key) => (
                      <option key={key.id} value={key.id}>
                        {key.name} · {key.type}
                      </option>
                    ))}
                  </select>
                  <button type="button" className="btn btn-secondary btn-sm" onClick={() => setKeysOpen(true)}>
                    <KeyRound size={14} />
                    Gerenciar
                  </button>
                </div>
                {data?.keys.length === 0 ? (
                  <span className="field-hint">Nenhuma chave cadastrada. Importe uma chave para usar este método.</span>
                ) : null}
              </div>
            ) : null}

            {authMethod === 'agent' ? (
              <div className="info-box">
                <KeyRound size={15} />
                <span>
                  Será usado o agente OpenSSH do Windows (<code>\\.\pipe\openssh-ssh-agent</code>). Adicione a chave com
                  <code> ssh-add </code>antes de conectar.
                </span>
              </div>
            ) : null}

            {host?.fingerprint ? (
              <div className="fingerprint-box">
                <ShieldCheck size={15} />
                <div>
                  <span>Chave do host verificada</span>
                  <code>{host.fingerprint}</code>
                </div>
              </div>
            ) : null}
          </div>
        ) : (
          <div className="info-box">
            <Network size={15} />
            <span>
              O Telnet não usa autenticação no handshake. O login, quando existir, é digitado no próprio terminal.
            </span>
          </div>
        )}
      </div>
    </Modal>
  )
}
