import { useState } from 'react'
import { Braces } from 'lucide-react'
import { api } from '@renderer/lib/api'
import { useStore } from '@renderer/store/useStore'
import { errorMessage } from '@renderer/lib/utils'
import { Modal } from './Modal'

export function SnippetModal(): React.JSX.Element | null {
  const modal = useStore((state) => state.snippetModal)
  const data = useStore((state) => state.data)
  const closeSnippetModal = useStore((state) => state.closeSnippetModal)
  const setData = useStore((state) => state.setData)
  const addToast = useStore((state) => state.addToast)

  const snippet = modal?.snippetId ? data?.snippets.find((item) => item.id === modal.snippetId) : undefined
  const [name, setName] = useState(snippet?.name ?? '')
  const [command, setCommand] = useState(snippet?.command ?? '')
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')

  if (!modal) return null

  const submit = async (): Promise<void> => {
    if (!name.trim()) {
      setError('Informe um nome para o snippet.')
      return
    }
    if (!command.trim()) {
      setError('Digite o comando que será enviado ao terminal.')
      return
    }
    setBusy(true)
    setError('')
    try {
      const next = await api.snippets.save({ id: snippet?.id, name: name.trim(), command })
      setData(next)
      closeSnippetModal()
      addToast({ kind: 'success', title: snippet ? 'Snippet atualizado' : 'Snippet criado', message: name.trim() })
    } catch (submitError) {
      setError(errorMessage(submitError))
    } finally {
      setBusy(false)
    }
  }

  return (
    <Modal
      title={snippet ? 'Editar snippet' : 'Novo snippet'}
      subtitle="Envie comandos prontos para o terminal ativo"
      icon={<Braces size={18} />}
      onClose={closeSnippetModal}
      width={560}
      footer={
        <>
          <div className="modal-footer-spacer" />
          <button type="button" className="btn btn-secondary" onClick={closeSnippetModal} disabled={busy}>
            Cancelar
          </button>
          <button type="button" className="btn btn-primary" onClick={() => void submit()} disabled={busy}>
            {busy ? 'Salvando…' : 'Salvar snippet'}
          </button>
        </>
      }
    >
      <div className="form-stack">
        {error ? <div className="form-error">{error}</div> : null}
        <div className="field">
          <label htmlFor="snippet-name">Nome</label>
          <input
            id="snippet-name"
            data-autofocus
            value={name}
            onChange={(event) => setName(event.target.value)}
            placeholder="Ex.: Reiniciar nginx"
            spellCheck={false}
          />
        </div>
        <div className="field">
          <label htmlFor="snippet-command">Comando</label>
          <textarea
            id="snippet-command"
            value={command}
            onChange={(event) => setCommand(event.target.value)}
            placeholder={'sudo systemctl restart nginx\nsudo systemctl status nginx'}
            rows={7}
            spellCheck={false}
            className="mono-input"
          />
          <span className="field-hint">
            O comando é enviado ao terminal ativo seguido de Enter. Múltiplas linhas são enviadas em sequência.
          </span>
        </div>
      </div>
    </Modal>
  )
}
