import { AlertCircle, AlertTriangle, CheckCircle2, Info, X } from 'lucide-react'
import { useStore, type Toast } from '@renderer/store/useStore'
import { cn } from '@renderer/lib/utils'

const ICONS = {
  success: CheckCircle2,
  error: AlertCircle,
  warning: AlertTriangle,
  info: Info
} as const

export function Toasts(): React.JSX.Element {
  const toasts = useStore((state) => state.toasts)
  const removeToast = useStore((state) => state.removeToast)

  return (
    <div className="toast-container" aria-live="polite">
      {toasts.map((toast: Toast) => {
        const Icon = ICONS[toast.kind]
        return (
          <div key={toast.id} className={cn('toast', toast.kind)}>
            <div className="toast-icon">
              <Icon size={17} />
            </div>
            <div className="toast-content">
              <strong>{toast.title}</strong>
              {toast.message ? <span>{toast.message}</span> : null}
              {toast.action ? (
                <button
                  type="button"
                  className="toast-action"
                  onClick={() => {
                    toast.action?.run()
                    removeToast(toast.id)
                  }}
                >
                  {toast.action.label}
                </button>
              ) : null}
            </div>
            <button type="button" className="toast-close" onClick={() => removeToast(toast.id)} aria-label="Fechar aviso">
              <X size={13} />
            </button>
            <span
              className="toast-progress"
              style={{ animationDuration: `${toast.duration ?? (toast.kind === 'error' ? 9000 : 6000)}ms` }}
            />
          </div>
        )
      })}
    </div>
  )
}
