import { useEffect, useState } from 'react'
import { FolderOpen, Monitor, Palette, RotateCcw, Settings as SettingsIcon, Terminal, Trash2 } from 'lucide-react'
import type { CursorStyle, Settings, TerminalColorKey } from '@shared/types'
import { DEFAULT_ACCENT } from '@shared/types'
import { api } from '@renderer/lib/api'
import { useStore } from '@renderer/store/useStore'
import {
  ACCENTS,
  accentColor,
  applyAppearance,
  cn,
  FONTS,
  selectionFallbackColor,
  terminalBaseTheme,
  THEMES
} from '@renderer/lib/utils'
import { Modal } from './Modal'

export function SettingsModal(): React.JSX.Element | null {
  const open = useStore((state) => state.settingsOpen)
  const data = useStore((state) => state.data)
  const appInfo = useStore((state) => state.appInfo)
  const setSettingsOpen = useStore((state) => state.setSettingsOpen)
  const setData = useStore((state) => state.setData)
  const addToast = useStore((state) => state.addToast)

  const original = data?.settings
  const [draft, setDraft] = useState<Settings | null>(original ?? null)

  useEffect(() => {
    if (!open || !draft) return
    applyAppearance(draft)
  }, [draft, open])

  useEffect(() => {
    if (!open) return
    return () => {
      const current = useStore.getState().data?.settings
      if (current) applyAppearance(current)
    }
  }, [open])

  if (!open || !draft || !data) return null

  const patch = (partial: Partial<Settings>): void => setDraft((current) => (current ? { ...current, ...partial } : current))
  const patchColor = (key: TerminalColorKey, value: string | null): void =>
    setDraft((current) => (current ? { ...current, [key]: value } : current))

  const terminalBase = terminalBaseTheme(draft.theme, draft.accent)
  const accent = accentColor(draft.accent)
  const colorRows: Array<{ key: TerminalColorKey; title: string; hint: string; fallback: string }> = [
    {
      key: 'terminalBackground',
      title: 'Fundo do terminal',
      hint: 'Cor de fundo das sessões.',
      fallback: terminalBase.background ?? '#080b10'
    },
    {
      key: 'terminalForeground',
      title: 'Cor do texto',
      hint: 'Cor padrão da fonte no terminal.',
      fallback: terminalBase.foreground ?? '#d7dce6'
    },
    {
      key: 'terminalSelection',
      title: 'Fundo da seleção',
      hint: 'Destaque do texto selecionado.',
      fallback: selectionFallbackColor(draft.theme, draft.accent)
    },
    {
      key: 'terminalSelectionText',
      title: 'Texto selecionado',
      hint: 'Cor da fonte dentro da seleção.',
      fallback: terminalBase.foreground ?? '#d7dce6'
    }
  ]

  const save = async (): Promise<void> => {
    try {
      const next = await api.state.saveSettings(draft)
      setData(next)
      setSettingsOpen(false)
      addToast({ kind: 'success', title: 'Configurações salvas' })
    } catch {
      addToast({ kind: 'error', title: 'Não foi possível salvar as configurações' })
    }
  }

  const chooseDir = async (): Promise<void> => {
    const dir = await api.logging.chooseDirectory()
    if (dir) patch({ defaultLogDir: dir })
  }

  return (
    <Modal
      title="Configurações"
      subtitle="Aparência, terminal, logs e dados locais"
      icon={<SettingsIcon size={18} />}
      onClose={() => setSettingsOpen(false)}
      width={720}
      footer={
        <>
          <div className="modal-footer-spacer" />
          <button type="button" className="btn btn-secondary" onClick={() => setSettingsOpen(false)}>
            Cancelar
          </button>
          <button type="button" className="btn btn-primary" onClick={() => void save()}>
            Salvar alterações
          </button>
        </>
      }
    >
      <div className="settings-stack">
        <section className="settings-section">
          <div className="settings-heading">
            <Palette size={16} />
            <div>
              <h3>Aparência</h3>
              <p>
                {THEMES.length} temas e {ACCENTS.length} cores de destaque — {THEMES.length * ACCENTS.length}{' '}
                combinações.
              </p>
            </div>
          </div>

          <div className="theme-grid">
            {THEMES.map((theme) => (
              <button
                key={theme.id}
                type="button"
                className={cn('theme-card', draft.theme === theme.id && 'active')}
                onClick={() => patch({ theme: theme.id })}
              >
                <span className="theme-preview" style={{ background: theme.preview[0] }}>
                  <span className="theme-preview-sidebar" style={{ background: theme.preview[1] }} />
                  <span className="theme-preview-accent" style={{ background: accent }} />
                  <span className="theme-preview-line" style={{ background: accent }} />
                  <span className="theme-preview-line short" />
                </span>
                <span className="theme-label">{theme.label}</span>
                <span className="theme-description">{theme.description}</span>
              </button>
            ))}
          </div>

          <div className="accent-picker">
            <div className="accent-picker-head">
              <div className="settings-row-label">
                <strong>Cor de destaque</strong>
                <span>Botões, seleção e detalhes. Escolha uma predefinição ou use a cor personalizada.</span>
              </div>
              <span className="accent-current">
                <span className="accent-current-dot" style={{ background: accent }} />
                {accent.toUpperCase()}
              </span>
            </div>

            <div className="accent-grid" role="group" aria-label="Cores de destaque predefinidas">
              {ACCENTS.map((item) => {
                const selected = accent === item.color
                return (
                  <button
                    key={item.id}
                    type="button"
                    className={cn('accent-swatch', selected && 'active')}
                    style={{ background: item.color }}
                    title={item.label}
                    aria-label={`Cor ${item.label}`}
                    aria-pressed={selected}
                    onClick={() => patch({ accent: item.id })}
                  />
                )
              })}
            </div>

            <div className="accent-custom-row">
              <div className="settings-row-label">
                <strong>Cor personalizada</strong>
                <span>Use o seletor para escolher qualquer cor.</span>
              </div>
              <div className="settings-actions">
                <input
                  type="color"
                  className="color-input"
                  value={accent}
                  title="Escolher cor de destaque"
                  onChange={(event) => patch({ accent: event.target.value })}
                />
                <button
                  type="button"
                  className="icon-btn"
                  title="Restaurar a cor de destaque padrão"
                  disabled={accent === DEFAULT_ACCENT}
                  onClick={() => patch({ accent: DEFAULT_ACCENT })}
                >
                  <RotateCcw size={14} />
                </button>
              </div>
            </div>
          </div>
        </section>

        <section className="settings-section">
          <div className="settings-heading">
            <Terminal size={16} />
            <div>
              <h3>Terminal</h3>
              <p>Fonte, tamanho e comportamento do xterm.</p>
            </div>
          </div>

          <div className="settings-row">
            <div className="settings-row-label">
              <strong>Fonte</strong>
              <span>Usada em todas as sessões.</span>
            </div>
            <select
              value={draft.fontFamily}
              onChange={(event) => patch({ fontFamily: event.target.value })}
              className="settings-select"
            >
              {FONTS.map((font) => (
                <option key={font.id} value={font.id}>
                  {font.label}
                </option>
              ))}
            </select>
          </div>

          <div className="settings-row">
            <div className="settings-row-label">
              <strong>Tamanho da fonte</strong>
              <span>{draft.fontSize} px</span>
            </div>
            <input
              type="range"
              min={10}
              max={24}
              step={1}
              value={draft.fontSize}
              onChange={(event) => patch({ fontSize: Number(event.target.value) })}
              className="range-input"
            />
          </div>

          <div className="settings-row">
            <div className="settings-row-label">
              <strong>Cursor</strong>
              <span>Formato do cursor do terminal.</span>
            </div>
            <div className="segmented compact">
              {(['bar', 'block', 'underline'] as CursorStyle[]).map((style) => (
                <button
                  key={style}
                  type="button"
                  className={cn(draft.cursorStyle === style && 'active')}
                  onClick={() => patch({ cursorStyle: style })}
                >
                  {style === 'bar' ? 'Barra' : style === 'block' ? 'Bloco' : 'Sublinhado'}
                </button>
              ))}
            </div>
          </div>

          <div className="settings-row">
            <div className="settings-row-label">
              <strong>Histórico (scrollback)</strong>
              <span>Linhas mantidas em memória por terminal.</span>
            </div>
            <input
              type="number"
              min={500}
              max={50000}
              step={500}
              value={draft.scrollback}
              onChange={(event) => patch({ scrollback: Number(event.target.value) })}
              className="number-input"
            />
          </div>

          <label className="switch-row compact-row">
            <span>
              <strong>Copiar ao selecionar</strong>
              <span>Copia automaticamente o texto selecionado para a área de transferência.</span>
            </span>
            <button
              type="button"
              role="switch"
              aria-checked={draft.copyOnSelect}
              className={cn('switch', draft.copyOnSelect && 'on')}
              onClick={() => patch({ copyOnSelect: !draft.copyOnSelect })}
            >
              <span />
            </button>
          </label>
        </section>

        <section className="settings-section">
          <div className="settings-heading">
            <Palette size={16} />
            <div>
              <h3>Cores do terminal</h3>
              <p>Personalize o fundo, o texto e a seleção. Use o tema como base ou restaure cada cor.</p>
            </div>
          </div>

          <div
            className="terminal-color-preview"
            style={{
              background: draft.terminalBackground ?? terminalBase.background,
              color: draft.terminalForeground ?? terminalBase.foreground
            }}
          >
            <span>demo@avelog:~$ echo &quot;Avelog&quot;</span>
            <span
              className="terminal-color-selection"
              style={{
                background: draft.terminalSelection ?? terminalBase.selectionBackground,
                color: draft.terminalSelectionText ?? undefined
              }}
            >
              texto selecionado
            </span>
          </div>

          {colorRows.map((row) => (
            <div className="settings-row" key={row.key}>
              <div className="settings-row-label">
                <strong>{row.title}</strong>
                <span>{row.hint}</span>
              </div>
              <div className="settings-actions">
                <input
                  type="color"
                  className="color-input"
                  value={draft[row.key] ?? row.fallback}
                  title={`Escolher ${row.title.toLowerCase()}`}
                  onChange={(event) => patchColor(row.key, event.target.value)}
                />
                <button
                  type="button"
                  className="icon-btn"
                  title="Restaurar a cor padrão do tema"
                  disabled={!draft[row.key]}
                  onClick={() => patchColor(row.key, null)}
                >
                  <RotateCcw size={14} />
                </button>
              </div>
            </div>
          ))}
        </section>

        <section className="settings-section">
          <div className="settings-heading">
            <FolderOpen size={16} />
            <div>
              <h3>Gravação de sessões</h3>
              <p>Pasta sugerida ao iniciar uma gravação em .txt.</p>
            </div>
          </div>

          <div className="settings-row">
            <div className="settings-row-label">
              <strong>Pasta padrão dos logs</strong>
              <span className="path-text">{draft.defaultLogDir ?? 'Documentos do Windows'}</span>
            </div>
            <div className="settings-actions">
              {draft.defaultLogDir ? (
                <button
                  type="button"
                  className="icon-btn"
                  title="Limpar pasta padrão"
                  onClick={() => patch({ defaultLogDir: null })}
                >
                  <Trash2 size={15} />
                </button>
              ) : null}
              <button type="button" className="btn btn-secondary btn-sm" onClick={() => void chooseDir()}>
                <FolderOpen size={14} />
                Escolher pasta
              </button>
            </div>
          </div>
        </section>

        <section className="settings-section">
          <div className="settings-heading">
            <Monitor size={16} />
            <div>
              <h3>Sobre o Avelog</h3>
              <p>Versão {appInfo?.version} · {appInfo?.portable ? 'modo portátil' : 'modo local'}</p>
            </div>
          </div>

          <div className="about-box">
            <div>
              <span>Pasta de dados</span>
              <code>{appInfo?.dataDir}</code>
            </div>
            <button type="button" className="btn btn-secondary btn-sm" onClick={() => void api.app.showDataFolder()}>
              <FolderOpen size={14} />
              Abrir pasta
            </button>
          </div>

          <div className="shortcut-grid">
            <span>
              <kbd>Ctrl T</kbd> nova conexão
            </span>
            <span>
              <kbd>Ctrl Shift W</kbd> fechar painel
            </span>
            <span>
              <kbd>Ctrl Shift L</kbd> gravar sessão
            </span>
            <span>
              <kbd>Ctrl Shift F</kbd> buscar no terminal
            </span>
            <span>
              <kbd>Ctrl K</kbd> buscar hosts
            </span>
            <span>
              <kbd>Ctrl ,</kbd> configurações
            </span>
          </div>
        </section>
      </div>
    </Modal>
  )
}
