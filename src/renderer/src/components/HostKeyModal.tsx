import { AlertTriangle, Copy, ShieldAlert, ShieldCheck } from 'lucide-react'
import { api } from '@renderer/lib/api'
import { useStore } from '@renderer/store/useStore'
import { Modal } from './Modal'

export function HostKeyModal(): React.JSX.Element | null {
  const request = useStore((state) => state.hostKeys[0])
  const respondHostKey = useStore((state) => state.respondHostKey)

  if (!request) return null

  return (
    <Modal
      title={request.changed ? 'A chave do host mudou' : 'Verificar chave do host'}
      subtitle={`${request.host}:${request.port}`}
      icon={<ShieldAlert size={18} />}
      onClose={() => respondHostKey(request.requestId, false)}
      width={560}
      hideClose
      closeOnBackdrop={false}
      footer={
        <>
          <div className="modal-footer-spacer" />
          <button
            type="button"
            className="btn btn-danger-ghost"
            onClick={() => respondHostKey(request.requestId, false)}
          >
            Rejeitar
          </button>
          <button
            type="button"
            className="btn btn-primary"
            onClick={() => respondHostKey(request.requestId, true)}
          >
            <ShieldCheck size={14} />
            Aceitar e conectar
          </button>
        </>
      }
    >
      <div className="form-stack">
        {request.changed ? (
          <div className="warning-box">
            <AlertTriangle size={18} />
            <div>
              <strong>Atenção: a identidade do servidor mudou.</strong>
              <span>
                Isso pode indicar uma reinstalação do servidor ou um ataque de interceptação. Só aceite se você
                confirmou a mudança com o administrador.
              </span>
            </div>
          </div>
        ) : (
          <p className="modal-paragraph">
            Esta é a primeira conexão com este host. Confirme a impressão digital da chave para evitar interceptação.
          </p>
        )}

        <div className="fingerprint-card">
          <span className="fingerprint-label">Algoritmo</span>
          <code>{request.algorithm}</code>
          <span className="fingerprint-label">Fingerprint SHA-256</span>
          <code className="fingerprint-value">{request.fingerprint}</code>
          <button
            type="button"
            className="btn btn-secondary btn-sm"
            onClick={() => api.clipboard.write(request.fingerprint)}
          >
            <Copy size={13} />
            Copiar fingerprint
          </button>
        </div>

        {request.changed && request.previousFingerprint ? (
          <div className="previous-fingerprint">
            <span>Fingerprint anterior</span>
            <code>{request.previousFingerprint}</code>
          </div>
        ) : null}
      </div>
    </Modal>
  )
}
