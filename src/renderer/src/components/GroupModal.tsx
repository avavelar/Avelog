import { useState } from 'react'
import { FolderPlus } from 'lucide-react'
import { api } from '@renderer/lib/api'
import { useStore } from '@renderer/store/useStore'
import { cn, errorMessage, HOST_COLORS } from '@renderer/lib/utils'
import { Modal } from './Modal'

export function GroupModal(): React.JSX.Element | null {
  const modal = useStore((state) => state.groupModal)
  const data = useStore((state) => state.data)
  const closeGroupModal = useStore((state) => state.closeGroupModal)
  const setData = useStore((state) => state.setData)
  const addToast = useStore((state) => state.addToast)

  const group = modal?.groupId ? data?.groups.find((item) => item.id === modal.groupId) : undefined
  const [name, setName] = useState(group?.name ?? '')
  const [color, setColor] = useState(group?.color ?? '#8b7cff')
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')

  if (!modal) return null

  const submit = async (): Promise<void> => {
    if (!name.trim()) {
      setError('Informe um nome para o grupo.')
      return
    }
    setBusy(true)
    setError('')
    try {
      const next = await api.groups.save({ id: group?.id, name: name.trim(), color })
      setData(next)
      closeGroupModal()
      addToast({ kind: 'success', title: group ? 'Grupo atualizado' : 'Grupo criado', message: name.trim() })
    } catch (submitError) {
      setError(errorMessage(submitError))
    } finally {
      setBusy(false)
    }
  }

  return (
    <Modal
      title={group ? 'Editar grupo' : 'Novo grupo'}
      subtitle="Organize seus hosts por ambiente, cliente ou projeto"
      icon={<FolderPlus size={18} />}
      onClose={closeGroupModal}
      width={430}
      footer={
        <>
          <div className="modal-footer-spacer" />
          <button type="button" className="btn btn-secondary" onClick={closeGroupModal} disabled={busy}>
            Cancelar
          </button>
          <button type="button" className="btn btn-primary" onClick={() => void submit()} disabled={busy}>
            {busy ? 'Salvando…' : group ? 'Salvar' : 'Criar grupo'}
          </button>
        </>
      }
    >
      <div
        className="form-stack"
        onKeyDown={(event) => {
          if (event.key === 'Enter') {
            event.preventDefault()
            void submit()
          }
        }}
      >
        {error ? <div className="form-error">{error}</div> : null}
        <div className="field">
          <label htmlFor="group-name">Nome</label>
          <input
            id="group-name"
            data-autofocus
            value={name}
            onChange={(event) => setName(event.target.value)}
            placeholder="Ex.: Produção, Clientes, Lab"
            spellCheck={false}
          />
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
    </Modal>
  )
}
