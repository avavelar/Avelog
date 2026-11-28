import { useState } from 'react'
import { FileKey2, KeyRound, ShieldCheck, Trash2, Upload } from 'lucide-react'
import type { SshKeyInfo } from '@shared/types'
import { api } from '@renderer/lib/api'
import { useStore } from '@renderer/store/useStore'
import { errorMessage } from '@renderer/lib/utils'
import { Modal } from './Modal'

export function KeysModal(): React.JSX.Element | null {
  const open = useStore((state) => state.keysOpen)
  const data = useStore((state) => state.data)
  const setKeysOpen = useStore((state) => state.setKeysOpen)
  const setData = useStore((state) => state.setData)
  const addToast = useStore((state) => state.addToast)
  const setConfirmDialog = useStore((state) => state.setConfirmDialog)

  const [name, setName] = useState('')
  const [content, setContent] = useState('')
  const [passphrase, setPassphrase] = useState('')
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')

  if (!open) return null

  const importFile = async (): Promise<void> => {
    setError('')
    try {
      const result = await api.keys.readFile()
      if (!result) return
      setName(result.name)
      setContent(result.content)
    } catch (importError) {
      setError(errorMessage(importError))
    }
  }

  const save = async (): Promise<void> => {
    if (!name.trim()) {
      setError('Informe um nome para identificar a chave.')
      return
    }
    if (!content.trim()) {
      setError('Selecione um arquivo ou cole o conteúdo da chave privada.')
      return
    }
    setBusy(true)
    setError('')
    try {
      const next = await api.keys.save({
        name: name.trim(),
        privateKey: content,
        passphrase: passphrase || null
      })
      setData(next)
      setName('')
      setContent('')
      setPassphrase('')
      addToast({ kind: 'success', title: 'Chave adicionada', message: 'A chave foi criptografada e salva no cofre local.' })
    } catch (saveError) {
      setError(errorMessage(saveError))
    } finally {
      setBusy(false)
    }
  }

  const remove = (key: SshKeyInfo): void => {
    const usage = data?.hosts.filter((host) => host.keyId === key.id).length ?? 0
    setConfirmDialog({
      title: 'Excluir chave SSH',
      message:
        usage > 0
          ? `A chave "${key.name}" é usada por ${usage} ${usage === 1 ? 'host' : 'hosts'}. Eles passarão a usar senha ou agente SSH. Deseja excluir?`
          : `Excluir a chave "${key.name}" do cofre local?`,
      confirmLabel: 'Excluir chave',
      danger: true,
      onConfirm: async () => {
        try {
          const next = await api.keys.remove(key.id)
          setData(next)
          addToast({ kind: 'success', title: 'Chave excluída', message: key.name })
        } catch (deleteError) {
          addToast({ kind: 'error', title: 'Não foi possível excluir a chave', message: errorMessage(deleteError) })
        }
      }
    })
  }

  return (
    <Modal
      title="Chaves SSH"
      subtitle="Importação automática de ~/.ssh · chaves criptografadas com DPAPI"
      icon={<KeyRound size={18} />}
      onClose={() => setKeysOpen(false)}
      width={680}
      footer={
        <>
          <div className="modal-footer-spacer" />
          <button type="button" className="btn btn-secondary" onClick={() => setKeysOpen(false)}>
            Fechar
          </button>
          <button type="button" className="btn btn-primary" onClick={() => void save()} disabled={busy}>
            <KeyRound size={14} />
            {busy ? 'Salvando…' : 'Adicionar chave'}
          </button>
        </>
      }
    >
      <div className="form-stack">
        <div className="keys-list">
          {data?.keys.length ? (
            data.keys.map((key) => {
              const usage = data.hosts.filter((host) => host.keyId === key.id).length
              return (
                <div className="key-row" key={key.id}>
                  <div className="key-icon">
                    <FileKey2 size={17} />
                  </div>
                  <div className="key-info">
                    <span className="key-name">{key.name}</span>
                    <span className="key-meta">
                      <span className="mini-badge">{key.type}</span>
                      {key.hasPassphrase ? <span className="mini-badge">com passphrase</span> : null}
                      {usage > 0 ? (
                        <span className="mini-badge">
                          {usage} {usage === 1 ? 'host' : 'hosts'}
                        </span>
                      ) : null}
                    </span>
                  </div>
                  <button type="button" className="row-action danger" title="Excluir chave" onClick={() => remove(key)}>
                    <Trash2 size={15} />
                  </button>
                </div>
              )
            })
          ) : (
            <div className="sidebar-empty small">
              <KeyRound size={24} />
              <strong>Nenhuma chave cadastrada</strong>
              <span>
                As chaves de ~/.ssh são importadas automaticamente. Você também pode importar uma chave OpenSSH, PEM
                ou PPK.
              </span>
            </div>
          )}
        </div>

        <div className="form-section">
          <div className="form-section-title">
            <KeyRound size={15} />
            Adicionar nova chave
          </div>

          {error ? <div className="form-error">{error}</div> : null}

          <div className="field">
            <label htmlFor="key-name">Nome</label>
            <div className="input-with-button">
              <input
                id="key-name"
                data-autofocus
                value={name}
                onChange={(event) => setName(event.target.value)}
                placeholder="Ex.: id_ed25519-producao"
                spellCheck={false}
              />
              <button type="button" className="btn btn-secondary btn-sm" onClick={() => void importFile()}>
                <Upload size={14} />
                Importar arquivo
              </button>
            </div>
          </div>

          <div className="field">
            <label htmlFor="key-content">Conteúdo da chave privada</label>
            <textarea
              id="key-content"
              value={content}
              onChange={(event) => setContent(event.target.value)}
              rows={6}
              placeholder={'-----BEGIN OPENSSH PRIVATE KEY-----\n…\n-----END OPENSSH PRIVATE KEY-----'}
              spellCheck={false}
              className="mono-input"
            />
          </div>

          <div className="field">
            <label htmlFor="key-passphrase">Passphrase</label>
            <input
              id="key-passphrase"
              type="password"
              value={passphrase}
              onChange={(event) => setPassphrase(event.target.value)}
              placeholder="Opcional, apenas para chaves protegidas"
              autoComplete="new-password"
              spellCheck={false}
            />
          </div>

          <div className="info-box">
            <ShieldCheck size={15} />
            <span>
              O Avelog importa automaticamente chaves sem passphrase de ~/.ssh ao iniciar. As chaves ficam
              criptografadas no computador e não são enviadas para nenhum servidor além do host conectado.
            </span>
          </div>
        </div>
      </div>
    </Modal>
  )
}
