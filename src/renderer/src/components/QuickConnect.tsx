import { useState } from 'react'
import { Eye, EyeOff, Folder, Network, Plus, Terminal, Zap } from 'lucide-react'
import type { HostInput, Protocol } from '@shared/types'
import { api } from '@renderer/lib/api'
import { useStore } from '@renderer/store/useStore'
import { cn, errorMessage } from '@renderer/lib/utils'
import { Modal } from './Modal'

export function QuickConnect(): React.JSX.Element | null {
  const open = useStore((state) => state.quickConnectOpen)
  const data = useStore((state) => state.data)
  const setQuickConnectOpen = useStore((state) => state.setQuickConnectOpen)
  const setData = useStore((state) => state.setData)
  const openHost = useStore((state) => state.openHost)
  const openAdhoc = useStore((state) => state.openAdhoc)
  const openHostModal = useStore((state) => state.openHostModal)
  const addToast = useStore((state) => state.addToast)

  const [protocol, setProtocol] = useState<Protocol>('ssh')
  const [address, setAddress] = useState('')
  const [port, setPort] = useState('22')
  const [portTouched, setPortTouched] = useState(false)
  const [username, setUsername] = useState('')
  const [password, setPassword] = useState('')
  const [showPassword, setShowPassword] = useState(false)
  const [saveHost, setSaveHost] = useState(false)
  const [label, setLabel] = useState('')
  const [groupId, setGroupId] = useState('')
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')

  if (!open) return null

  const changeProtocol = (next: Protocol): void => {
    if (next === protocol) return
    setProtocol(next)
    if (!portTouched) setPort(next === 'ssh' ? '22' : '23')
  }

  const connect = async (): Promise<void> => {
    setError('')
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

    setBusy(true)
    try {
      if (saveHost) {
        const beforeIds = new Set(data?.hosts.map((host) => host.id) ?? [])
        const input: HostInput = {
          label: label.trim() || address.trim(),
          address: address.trim(),
          port: Math.round(portNumber),
          protocol,
          username: username.trim(),
          authMethod: 'auto',
          password: password || undefined,
          groupId: groupId || null
        }
        const next = await api.hosts.save(input)
        setData(next)
        const saved = next.hosts
          .filter((host) => !beforeIds.has(host.id))
          .sort((a, b) => b.updatedAt - a.updatedAt)[0]
        setQuickConnectOpen(false)
        addToast({ kind: 'success', title: 'Host salvo', message: input.label })
        if (saved) openHost(saved)
      } else {
        openAdhoc({
          label: label.trim() || address.trim(),
          address: address.trim(),
          port: Math.round(portNumber),
          protocol,
          username: username.trim(),
          authMethod: 'auto',
          password: password || undefined,
          keyId: null
        })
      }
    } catch (connectError) {
      setError(errorMessage(connectError))
    } finally {
      setBusy(false)
    }
  }

  return (
    <Modal
      title="Nova conexão"
      subtitle="Conecte-se agora ou salve o host no cofre"
      icon={<Zap size={18} />}
      onClose={() => setQuickConnectOpen(false)}
      width={560}
      footer={
        <>
          <button
            type="button"
            className="btn btn-ghost btn-sm"
            onClick={() => {
              setQuickConnectOpen(false)
              openHostModal(undefined, {
                label: label.trim() || undefined,
                address: address.trim() || undefined,
                port: Number(port) || undefined,
                protocol,
                username: username.trim() || undefined,
                authMethod: 'auto',
                password: password || undefined,
                groupId: groupId || null
              })
            }}
          >
            <Plus size={14} />
            Formulário completo
          </button>
          <div className="modal-footer-spacer" />
          <button type="button" className="btn btn-secondary" onClick={() => setQuickConnectOpen(false)} disabled={busy}>
            Cancelar
          </button>
          <button type="button" className="btn btn-primary" onClick={() => void connect()} disabled={busy}>
            <Zap size={14} />
            {busy ? 'Conectando…' : 'Conectar'}
          </button>
        </>
      }
    >
      <div
        className="form-stack"
        onKeyDown={(event) => {
          if (event.key === 'Enter' && (event.target as HTMLElement).tagName !== 'TEXTAREA') {
            event.preventDefault()
            void connect()
          }
        }}
      >
        {error ? <div className="form-error">{error}</div> : null}

        <div className="field">
          <label>Protocolo</label>
          <div className="segmented">
            <button type="button" className={cn(protocol === 'ssh' && 'active')} onClick={() => changeProtocol('ssh')}>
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
            <label htmlFor="quick-address">Endereço</label>
            <input
              id="quick-address"
              data-autofocus
              value={address}
              onChange={(event) => setAddress(event.target.value)}
              placeholder="192.168.0.10 ou servidor.exemplo.com"
              spellCheck={false}
            />
          </div>
          <div className="field port-field">
            <label htmlFor="quick-port">Porta</label>
            <input
              id="quick-port"
              value={port}
              inputMode="numeric"
              onChange={(event) => {
                setPortTouched(true)
                setPort(event.target.value.replace(/[^0-9]/g, ''))
              }}
            />
          </div>
        </div>

        {protocol === 'ssh' ? (
          <>
            <div className="field">
              <label htmlFor="quick-user">Usuário</label>
              <input
                id="quick-user"
                value={username}
                onChange={(event) => setUsername(event.target.value)}
                placeholder="root, ubuntu, admin…"
                spellCheck={false}
              />
            </div>

            <div className="field">
              <label htmlFor="quick-password">Senha (opcional)</label>
              <div className="input-with-icon">
                <input
                  id="quick-password"
                  type={showPassword ? 'text' : 'password'}
                  value={password}
                  onChange={(event) => setPassword(event.target.value)}
                  placeholder="Deixe em branco para usar chaves ou agente"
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
            </div>

            <div className="info-box">
              <Zap size={15} />
              <span>A autenticação é automática. Informe a senha apenas se o servidor exigir.</span>
            </div>
          </>
        ) : (
          <div className="info-box">
            <Network size={15} />
            <span>O login do Telnet é feito diretamente no terminal.</span>
          </div>
        )}

        <label className="switch-row">
          <span>
            <strong>Salvar host</strong>
            <span>Guardar no cofre com nome, grupo e credenciais.</span>
          </span>
          <button
            type="button"
            role="switch"
            aria-checked={saveHost}
            className={cn('switch', saveHost && 'on')}
            onClick={() => setSaveHost((value) => !value)}
          >
            <span />
          </button>
        </label>

        {saveHost ? (
          <div className="field-row">
            <div className="field grow">
              <label htmlFor="quick-label">Nome do host</label>
              <input
                id="quick-label"
                value={label}
                onChange={(event) => setLabel(event.target.value)}
                placeholder={address || 'Ex.: Servidor de produção'}
                spellCheck={false}
              />
            </div>
            <div className="field grow">
              <label htmlFor="quick-group">Grupo</label>
              <select id="quick-group" value={groupId} onChange={(event) => setGroupId(event.target.value)}>
                <option value="">Geral</option>
                {data?.groups.map((group) => (
                  <option key={group.id} value={group.id}>
                    {group.name}
                  </option>
                ))}
              </select>
            </div>
          </div>
        ) : (
          <div className="quick-note">
            <Folder size={14} />
            <span>Conexão temporária: nada será salvo no cofre.</span>
          </div>
        )}
      </div>
    </Modal>
  )
}
