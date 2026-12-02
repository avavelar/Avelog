import { Command, FileText, Plus, Server, ShieldCheck, Terminal } from 'lucide-react'
import { useStore } from '@renderer/store/useStore'
import { formatRelative, protocolLabel } from '@renderer/lib/utils'
import { Logo } from './Logo'

export function EmptyState(): React.JSX.Element {
  const data = useStore((state) => state.data)
  const setHostPickerOpen = useStore((state) => state.setHostPickerOpen)
  const openHostModal = useStore((state) => state.openHostModal)
  const openHost = useStore((state) => state.openHost)

  const recent = [...(data?.hosts ?? [])]
    .filter((host) => host.lastConnectedAt)
    .sort((a, b) => (b.lastConnectedAt ?? 0) - (a.lastConnectedAt ?? 0))
    .slice(0, 4)

  return (
    <div className="empty-state">
      <div className="empty-glow" />
      <div className="empty-content">
        <div className="empty-logo">
          <Logo size={72} />
        </div>
        <h1>Seu terminal, do seu jeito.</h1>
        <p className="empty-subtitle">
          SSH e Telnet em um só lugar, com cofre local criptografado, abas, painéis divididos e gravação de sessão em
          arquivo <code>.txt</code>.
        </p>

        <div className="empty-actions">
          <button type="button" className="btn btn-primary" onClick={() => setHostPickerOpen(true)}>
            <Plus size={16} />
            Nova conexão
          </button>
          <button type="button" className="btn btn-secondary" onClick={() => openHostModal()}>
            <Server size={16} />
            Cadastrar host
          </button>
        </div>

        {recent.length > 0 ? (
          <div className="recent-block">
            <div className="recent-heading">
              <span>Continuar de onde parou</span>
              <span className="recent-count">{recent.length}</span>
            </div>
            <div className="recent-grid">
              {recent.map((host) => (
                <button
                  key={host.id}
                  type="button"
                  className="recent-card"
                  onClick={() => openHost(host)}
                >
                  <span className="recent-icon" style={{ color: host.color }}>
                    <Terminal size={17} />
                  </span>
                  <span className="recent-info">
                    <span className="recent-label">{host.label}</span>
                    <span className="recent-address">
                      {host.username ? `${host.username}@` : ''}
                      {host.address}:{host.port}
                    </span>
                  </span>
                  <span className="recent-meta">
                    <span className="recent-protocol">{protocolLabel(host.protocol)}</span>
                    <span>{formatRelative(host.lastConnectedAt)}</span>
                  </span>
                </button>
              ))}
            </div>
          </div>
        ) : null}

        <div className="feature-grid">
          <div className="feature-card">
            <ShieldCheck size={18} />
            <div>
              <strong>Credenciais protegidas</strong>
              <span>Senhas e chaves cifradas com a DPAPI do Windows.</span>
            </div>
          </div>
          <div className="feature-card">
            <Command size={18} />
            <div>
              <strong>Abas e painéis</strong>
              <span>Divida a tela em quantos painéis precisar, sem limite.</span>
            </div>
          </div>
          <div className="feature-card">
            <FileText size={18} />
            <div>
              <strong>Gravação de sessão</strong>
              <span>Um clique grava toda a saída da sessão em .txt.</span>
            </div>
          </div>
        </div>

        <div className="empty-shortcuts">
          <span>
            <kbd>Ctrl T</kbd> nova conexão
          </span>
          <span>
            <kbd>Ctrl Shift L</kbd> gravar sessão
          </span>
          <span>
            <kbd>Ctrl ,</kbd> configurações
          </span>
        </div>
      </div>
    </div>
  )
}
