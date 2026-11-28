import { AlertTriangle } from 'lucide-react'
import { useStore } from '@renderer/store/useStore'
import { Modal } from './Modal'

export function ConfirmModal(): React.JSX.Element | null {
  const dialog = useStore((state) => state.confirmDialog)
  const setConfirmDialog = useStore((state) => state.setConfirmDialog)
  const addToast = useStore((state) => state.addToast)

  if (!dialog) return null

  const confirm = (): void => {
    setConfirmDialog(null)
    try {
      const result = dialog.onConfirm()
      if (result instanceof Promise) {
        void result.catch((error: unknown) => {
          addToast({
            kind: 'error',
            title: 'Não foi possível concluir a ação',
            message: error instanceof Error ? error.message : String(error)
          })
        })
      }
    } catch (error) {
      addToast({
        kind: 'error',
        title: 'Não foi possível concluir a ação',
        message: error instanceof Error ? error.message : String(error)
      })
    }
  }

  return (
    <Modal
      title={dialog.title}
      icon={<AlertTriangle size={18} />}
      onClose={() => setConfirmDialog(null)}
      width={440}
      footer={
        <>
          <div className="modal-footer-spacer" />
          <button type="button" className="btn btn-secondary" onClick={() => setConfirmDialog(null)}>
            Cancelar
          </button>
          <button
            type="button"
            className={dialog.danger ? 'btn btn-danger' : 'btn btn-primary'}
            onClick={confirm}
          >
            {dialog.confirmLabel ?? 'Confirmar'}
          </button>
        </>
      }
    >
      <p className="modal-paragraph">{dialog.message}</p>
    </Modal>
  )
}
