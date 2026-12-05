# Avelog

[![CI](https://github.com/avavelar/Avelog/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/avavelar/Avelog/actions/workflows/ci.yml)
[![CodeQL](https://github.com/avavelar/Avelog/actions/workflows/codeql.yml/badge.svg?branch=main)](https://github.com/avavelar/Avelog/actions/workflows/codeql.yml)
[![Release](https://img.shields.io/github/v/release/avavelar/Avelog?sort=semver)](https://github.com/avavelar/Avelog/releases/latest)
[![Licença](https://img.shields.io/github/license/avavelar/Avelog)](LICENSE)

Terminal SSH e Telnet portátil, com interface em português. Um binário nativo em
Rust + GPUI, sem Electron nem navegador: o terminal usa o mesmo motor do
Alacritty/Zed e o SSH usa o `russh`. Funciona em macOS, Windows e Linux.

## Baixar

Baixe a versão mais recente na página de
[Releases](https://github.com/avavelar/Avelog/releases/latest):

- `Avelog-<versão>-macos-<arch>.zip` — o `Avelog.app` (Apple Silicon),
  assinado ad-hoc.
- `Avelog-<versão>-<arch>.AppImage` — Linux (x86_64).
- `Avelog-<versão>-portatil.exe` e o `.zip` — Windows 11, sem instalação.
- `SHA256SUMS.txt` — confira a integridade dos arquivos:

```bash
sha256sum -c SHA256SUMS.txt
```

Nenhum arquivo tem assinatura de distribuição. No Windows, se o SmartScreen
avisar, clique em "Mais informações" e depois em "Executar assim mesmo". No
macOS, na primeira abertura use o botão direito → **Abrir** (ou rode
`xattr -d com.apple.quarantine Avelog.app`).

## Como usar

O app não precisa de instalação e guarda tudo em `AvelogData`, ao lado do
executável:

- Windows e Linux: a pasta fica ao lado do `.exe`/AppImage.
- macOS: como o executável fica dentro do `Avelog.app` (`Contents/MacOS`), a
  pasta é criada ali; mantenha o app e os dados juntos ao atualizar. Para
  guardar os dados fora do pacote, rode o executável com
  `AVELOG_DATA="$HOME/Library/Application Support/Avelog"`.

Na primeira execução o app cria a pasta. Hosts, grupos, chaves, snippets e
configurações ficam ali; para migrar o app, copie o executável e a pasta
`AvelogData` juntos. `AVELOG_DATA=/caminho` troca a pasta de dados.

## Recursos

- Conexões SSH e Telnet, com autenticação automática por chaves salvas, pelo
  agente SSH ou com a senha pedida na conexão.
- Chaves sem passphrase de `~/.ssh` são importadas automaticamente ao iniciar;
  o gerenciamento manual continua em **Chaves SSH**.
- A senha pode ser salva no cadastro do host e fica criptografada no cofre local
  (AES-256-GCM; a chave fica em `vault.key`, com permissão 0600).
- Verificação de chave de host (TOFU) com o fingerprint SHA-256; se a chave
  mudar, o app bloqueia a conexão e pede confirmação.
- Abas, painéis divididos e reconexão por painel. Arraste uma aba na barra para
  reordená-la e arraste até a área do terminal para dividir a tela
  (esquerda/direita ou topo/baixo). Os botões de dividir criam árvores
  aninhadas, sem limite de painéis; arraste o cabeçalho de um painel para
  reorganizar, juntar painéis ou soltar na barra de abas e desfazer a divisão.
- Barra superior com logo, abas e ações; o terminal da sessão ativa recebe o foco
  do teclado ao conectar ou trocar de aba. Barra lateral recolhível.
- Cofre de hosts com grupos, favoritos, tags e busca (`Ctrl K`), snippets
  reutilizáveis e conexão rápida sem salvar.
- Doze temas (Escuro, Meia-noite, Grafite, Grafite claro, Oceano, Floresta,
  Nebulosa, Pôr do sol, Rosé, Café, Claro e Papel) e 22 cores de destaque
  predefinidas (264 combinações), com seletor de cor próprio e cores de terminal
  personalizadas por host.
- Gravação de sessão em `.txt`, com botão liga/desliga por painel; o arquivo tem
  cabeçalho e rodapé (host, protocolo, início, duração e motivo do encerramento)
  e as sequências ANSI são removidas.
- Busca no terminal (`Ctrl+Shift+F`), menu do clique direito e, no macOS, menu
  do app com Sair e Fechar janela.

## Atalhos

| Atalho | Ação |
| --- | --- |
| `Ctrl+T` | Escolher host salvo ou nova conexão |
| `Ctrl+Shift+N` | Cadastrar novo host |
| `Ctrl+Shift+W` | Fechar aba |
| `Ctrl+Shift+L` | Iniciar/parar gravação |
| `Ctrl+Shift+F` | Buscar no terminal |
| `Ctrl+Shift+B` | Mostrar/ocultar barra lateral |
| `Ctrl+K` | Mostrar a barra lateral e buscar hosts |
| `Ctrl+,` | Configurações |
| `Ctrl+Tab` | Próxima aba |
| `Ctrl+1..9` | Ir para a aba correspondente |
| Arrastar aba na barra | Reordenar abas, sem criar sessões |
| Arrastar aba para o terminal | Dividir a tela, sem criar sessões |
| Arrastar cabeçalho do painel | Reorganizar, juntar painéis ou criar nova aba |
| Clique direito | Colar no terminal |
| Shift/Ctrl + clique direito | Menu do terminal |

No macOS, os atalhos seguem o padrão do sistema: `Command+Q` encerra o app,
`Command+W` fecha a janela e `Command+C`/`Command+V` copiam e colam nos campos
(o menu do app fica na barra superior). Fechar a janela não encerra o app: clique
no ícone do Dock para reabrir. No Windows e no Linux, fechar a última janela
encerra o app.

## Onde ficam os dados

| Modo | Local |
| --- | --- |
| Portátil | `AvelogData` ao lado do executável (no `.app`, em `Contents/MacOS`) |
| Desenvolvimento | `.dev-data` na raiz do projeto |
| `AVELOG_DATA` | a pasta indicada pela variável |

Os logs de sessão são salvos no local escolhido no diálogo de gravação, que abre
por padrão na pasta Documentos.

## Desenvolvimento

### Requisitos

- [Rust](https://rustup.rs/) estável (edition 2024).
- No Linux: `libxkbcommon-dev`, `libwayland-dev`, `libx11-dev`, `libxcb1-dev`,
  `libasound2-dev`, `libfontconfig1-dev`, `libssl-dev` e `pkg-config`.
- No Windows: Windows SDK (o `fxc.exe` compila os shaders do GPUI).
- No macOS: Xcode Command Line Tools (para `codesign` no empacotamento).

```bash
git clone https://github.com/avavelar/Avelog.git
cd Avelog
cargo run                                   # abre o app
cargo run -- demo@127.0.0.1:2222             # já conecta (senha em AVELOG_PASSWORD)
cargo run -- --telnet 127.0.0.1:2323         # Telnet
```

### Scripts

| Comando | Descrição |
| --- | --- |
| `cargo run` | Abre o app em modo de desenvolvimento |
| `cargo build` | Compila em modo debug |
| `cargo build --release` | Compila otimizado (LTO; ~3,5 min) |
| `cargo fmt` | Formata o código |
| `cargo clippy --all-targets` | Executa o lint |
| `cargo run --bin test-server` | Sobe o SSH em `127.0.0.1:2222` (`demo`/`demo123`) e o Telnet em `127.0.0.1:2323` |
| `cargo run --bin smoke` | Testa as conexões e imprime o cofre |
| `cargo run --bin smoke -- store` | Mostra o que foi lido de `state.json` |
| `cargo run --bin smoke -- seed` | Grava dois hosts de teste no cofre |
| `scripts/build-macos.sh` | Gera `release/Avelog.app` |
| `scripts/build-linux.sh` | Gera `release/Avelog.AppDir` (+ AppImage, se houver `appimagetool`) |
| `scripts/build-windows.ps1` | Gera `release/Avelog-<versão>-portatil.exe` (+ `.zip`) |

As variáveis de ambiente do app: `AVELOG_DATA` (pasta de dados), `AVELOG_DEBUG`
(diagnóstico), `AVELOG_DEBUG_SSH` (diagnóstico do SSH), `AVELOG_MEM` (medição de
memória), `AVELOG_TEST_UI` (roteiro de interface) e `AVELOG_NATIVE_CPU=1` nos
scripts de empacotamento (compila só para este processador).

### Estrutura

| Pasta | Conteúdo |
| --- | --- |
| `src` | Código do app: janela, temas, cofre, SSH/Telnet, terminal e interface |
| `src/bin` | `smoke` (testes das conexões e do cofre) e `test-server` (SSH e Telnet de teste) |
| `assets` | Ícones SVG e logo |
| `scripts` | Empacotamento portátil (`.app`, AppImage, `.exe`) |
| `build` | Ícones do pacote (`icon.icns`, `icon.png`, `icon.ico`) |
| `vendor` | Correções locais de duas crates (veja abaixo) |
| `docs` | [A porta nativa](docs/porta-nativa.md): estado, animações e medidas |

O `Cargo.toml` fixa a última versão de cada crate. Duas delas ainda têm código
que uma versão futura do Rust vai rejeitar: `block` (um `static` de tipo
inabitado) e `proc-macro-error2` (o `pub use proc_macro`), que chegam pelo
`gpui`. As cópias em `vendor/` corrigem só isso: `vendor/block` troca o `static`
por um tipo habitado e `vendor/stacksafe-macro` reescreve o `#[stacksafe]` sem o
`proc-macro-error2`, que sai da árvore de dependências. `Cargo.lock` é
versionado.

## Segurança

- Senhas e chaves privadas são criptografadas com AES-256-GCM antes de serem
  gravadas.
- Chaves sem passphrase de `~/.ssh` são copiadas automaticamente para o cofre
  criptografado. Os arquivos originais não são alterados e nenhuma chave é
  enviada para fora do computador.
- A chave de host é confirmada na primeira conexão e o fingerprint fica salvo.
  Se a chave mudar, o Avelog bloqueia a conexão e pede confirmação.
- A gravação não registra teclas digitadas diretamente; apenas o que o servidor
  devolve (o eco remoto pode aparecer, como em qualquer terminal).

Para relatar uma vulnerabilidade, siga o [SECURITY.md](SECURITY.md). Não abra
issues públicas com dados sensíveis.

## Contribuição

Leia o [CONTRIBUTING.md](CONTRIBUTING.md) antes de enviar um pull request. O
histórico de mudanças está no [CHANGELOG.md](CHANGELOG.md).

## Licença

Distribuído sob a licença [MIT](LICENSE). Copyright © 2026 Avelog.
