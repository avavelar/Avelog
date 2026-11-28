import { useState } from 'react'
import { Eye, EyeOff, KeyRound, Lock } from 'lucide-react'
import { api } from '@renderer/lib/api'
import { useStore } from '@renderer/store/useStore'
import { cn, errorMessage, hostToInput } from '@renderer/lib/utils'
import { Modal } from './Modal'

export function PasswordPrompt(): React.JSX.Element | null {
  const host = useStore((state) => state.passwordPromptHost)
  const setPasswordPromptHost = useStore((state) => state.setPasswordPromptHost)
  const openHost = useStore((state) => state.openHost)
  const setData = useStore((state) => state.setData)
  const addToast = useStore((state) => state.addToast)

  const [password, setPassword] = useState('')
  const [remember, setRemember] = useState(false)
  const [show, setShow] = useState(false)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')

  if (!host) return null

  const submit = async (): Promise<void> => {
    if (!password) {
      setError('Digite a senha para conectar.')
      return
    }
    setBusy(true)
    setError('')
    try {
      if (remember) {
        const next = await api.hosts.save({ ...hostToInput(host), password })
        setData(next)
        const saved = next.hosts.find((item) => item.id === host.id) ?? host
        setPasswordPromptHost(null)
        addToast({ kind: 'success', title: 'Senha salva', message: host.label })
        openHost(saved)
      } else {
        openHost(host, password)
      }
    } catch (submitError) {
      setError(errorMessage(submitError))
    } finally {
      setBusy(false)
    }
  }

  return (
    <Modal
      title="Senha necessária"
      subtitle={`${host.username ? `${host.username}@` : ''}${host.address}:${host.port}`}
      icon={<Lock size={18} />}
      onClose={() => setPasswordPromptHost(null)}
      width={460}
      footer={
        <>
          <button
            type="button"
            className="btn btn-ghost btn-sm"
            onClick={() => openHost(host, undefined, true)}
            disabled={busy}
          >
            <KeyRound size={14} />
            Usar chaves ou agente
          </button>
          <div className="modal-footer-spacer" />
          <button type="button" className="btn btn-secondary" onClick={() => setPasswordPromptHost(null)} disabled={busy}>
            Cancelar
          </button>
          <button type="button" className="btn btn-primary" onClick={() => void submit()} disabled={busy}>
            {busy ? 'Conectando…' : 'Conectar'}
          </button>
        </>
      }
    >
      <div className="form-stack">
        {error ? <div className="form-error">{error}</div> : null}
        <div className="field">
          <label htmlFor="prompt-password">Senha de {host.label}</label>
          <div className="input-with-icon">
            <input
              id="prompt-password"
              data-autofocus
              type={show ? 'text' : 'password'}
              value={password}
              onChange={(event) => setPassword(event.target.value)}
              onKeyDown={(event) => {
                if (event.key === 'Enter') {
                  event.preventDefault()
                  void submit()
                }
              }}
              autoComplete="current-password"
              spellCheck={false}
            />
            <button
              type="button"
              className="input-icon-button"
              onClick={() => setShow((value) => !value)}
              title={show ? 'Ocultar senha' : 'Mostrar senha'}
            >
              {show ? <EyeOff size={15} /> : <Eye size={15} />}
            </button>
          </div>
        </div>

        <label className="check-row">
          <button
            type="button"
            className={cn('checkbox', remember && 'checked')}
            onClick={() => setRemember((value) => !value)}
            aria-checked={remember}
            role="checkbox"
          >
            {remember ? '✓' : ''}
          </button>
          <span>
            <KeyRound size={13} />
            Salvar a senha no cofre local
          </span>
        </label>
      </div>
    </Modal>
  )
}
