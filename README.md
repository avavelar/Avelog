# Avelog 2.x (beta) — trilha nativa experimental

[![CI](https://github.com/avavelar/Avelog/actions/workflows/ci.yml/badge.svg?branch=rust-port)](https://github.com/avavelar/Avelog/actions/workflows/ci.yml)
[![CodeQL](https://github.com/avavelar/Avelog/actions/workflows/codeql.yml/badge.svg?branch=rust-port)](https://github.com/avavelar/Avelog/actions/workflows/codeql.yml)

> **Experimental.** A versão estável continua sendo o **Avelog 1.x**, em
> Electron, na branch `main`. Esta branch (`rust-port`) contém o porte nativo em
> Rust + GPUI rumo ao `2.0.0`. Ele não substitui a versão estável até que os
> critérios da [issue #7](https://github.com/avavelar/Avelog/issues/7) sejam
> cumpridos.

Terminal SSH e Telnet com interface em português. Um único binário nativo, sem
Electron nem navegador: o terminal usa o mesmo motor do Alacritty/Zed e o SSH
usa o `russh`. Funciona em Windows, macOS e Linux.

## Status

- Versão atual da trilha: `2.0.0-beta.1`.
- A beta é publicada como **pré-release**, separada do Avelog 1.x.
- O foco desta fase é paridade funcional e migração segura. Mudanças de schema e
  de interface ainda podem acontecer entre betas.
- Relate problemas da trilha na
  [issue #7](https://github.com/avavelar/Avelog/issues/7), sem dados sensíveis.

## Baixar e testar

Baixe o artefato beta na página de
[Releases](https://github.com/avavelar/Avelog/releases). Os nomes seguem o
padrão:

- `Avelog-2.0.0-beta.N-portatil.exe` e o `.zip` — Windows 11, sem instalação.
- `Avelog-2.0.0-beta.N-<arch>.AppImage` — Linux (x86_64).
- `Avelog-2.0.0-beta.N-macos-<arch>.zip` — o `Avelog.app` (assinado ad-hoc).
- `SHA256SUMS.txt` — confira a integridade com `sha256sum -c SHA256SUMS.txt`.

Nenhum arquivo tem assinatura de distribuição. No Windows, se o SmartScreen
avisar, clique em "Mais informações" e depois em "Executar assim mesmo". No
macOS, na primeira abertura use o botão direito → **Abrir** (ou rode
`xattr -d com.apple.quarantine Avelog.app`).

A versão estável 1.x continua disponível na mesma página de releases, com os
artefatos sem o sufixo `beta`.

## Dados e migração

A trilha 2.x usa uma pasta própria para não abrir o cofre de produção do 1.x por
engano:

| Modo | Local |
| --- | --- |
| Windows portátil | `AvelogData-beta` ao lado do executável |
| Linux AppImage | `AvelogData-beta` ao lado do `.AppImage` |
| Linux (outros binários) | `~/.local/share/AvelogData-beta` |
| macOS | `~/Library/Application Support/AvelogData-beta` |
| Desenvolvimento | `.dev-data` na raiz do projeto |
| `AVELOG_DATA` | a pasta indicada pela variável |

### Migrar do Avelog 1.x

A migração automática lê o formato real do Electron (`avelog-data.json` e
`Local State`) e está disponível **apenas no Windows**, porque os segredos do
1.x são protegidos por DPAPI. O caminho recomendado, que não altera a pasta de
produção:

1. Feche o Avelog 1.x.
2. Copie `avelog-data.json` e `Local State` de `AvelogData` para
   `AvelogData-beta` (ao lado do executável beta).
3. Abra a beta. Na primeira execução ela cria um backup datado
   (`migration-backup-AAAA-MM-DD-HHMMSS/`) e grava `state.json`, `secrets.enc`
   e `vault.key` na pasta beta.

Alternativa consciente: aponte `AVELOG_DATA` para a pasta de produção e defina
`AVELOG_ALLOW_PRODUCTION=1`. Sem essa confirmação, a beta recusa abrir
`AvelogData` e usa `AvelogData-beta`. A migração mantém `avelog-data.json` e
`Local State` intactos, então o 1.x continua funcionando; as alterações feitas
em uma versão não são sincronizadas com a outra.

Se algo falhar na leitura ou na descriptografia, a beta abre em **modo somente
leitura**, mostra o motivo e não grava nada por cima dos arquivos originais. Em
macOS e Linux, recadastre os hosts e as chaves manualmente nesta fase.

### Chaves SSH

Chaves privadas sem passphrase de `~/.ssh` são importadas automaticamente ao
iniciar, como no 1.x. O gerenciamento manual fica em **Chaves SSH**. Chaves
protegidas por passphrase podem ser cadastradas com a passphrase, que fica
criptografada no cofre.

## Recursos

- Conexões SSH e Telnet, com a mesma ordem de autenticação automática do 1.x:
  `none`, senha, keyboard-interactive, todas as chaves salvas e agente SSH.
- Verificação de chave de host (TOFU) com fingerprint SHA-256; se a chave mudar,
  a conexão é bloqueada e pede confirmação.
- Abas, painéis divididos e reconexão por painel, reutilizando a senha digitada
  no prompt durante a sessão (sem gravá-la no cofre).
- Cofre de hosts com grupos, favoritos, tags e busca (`Ctrl K`), snippets
  reutilizáveis e conexão rápida sem salvar.
- Doze temas, 22 cores de destaque e cores de terminal personalizadas por host.
- Gravação de sessão em `.txt`, com cabeçalho e rodapé e remoção das sequências
  ANSI.
- Busca no terminal (`Ctrl+Shift+F`), menu do clique direito e atalhos padrão.

## Segurança do cofre

- Senhas, chaves privadas e passphrases são gravadas com AES-256-GCM em
  `secrets.enc`; a chave do cofre fica em `vault.key`, com permissão `0600` no
  Unix e ACL restrita ao usuário no Windows.
- A migração do 1.x cria um backup antes de gravar e nunca apaga nem modifica
  `avelog-data.json` ou `Local State`.
- A senha digitada no prompt vale só para a sessão; ela só é gravada se você
  marcar a opção no cadastro do host.
- A gravação de sessão não registra teclas digitadas diretamente; apenas o que o
  servidor devolve (o eco remoto pode aparecer, como em qualquer terminal).

Para relatar uma vulnerabilidade, siga o [SECURITY.md](SECURITY.md). Não abra
issues públicas com dados sensíveis.

## Desenvolvimento

### Requisitos

- [Rust](https://rustup.rs/) estável (edition 2024).
- No Linux: `libxkbcommon-dev`, `libwayland-dev`, `libx11-dev`, `libxcb1-dev`,
  `libasound2-dev`, `libfontconfig1-dev`, `libssl-dev` e `pkg-config`.
- No Windows: Visual Studio Build Tools (MSVC) e Windows SDK (o `fxc.exe`
  compila os shaders do GPUI).
- No macOS: Xcode Command Line Tools (para `codesign` no empacotamento).

```bash
git clone https://github.com/avavelar/Avelog.git
cd Avelog
git switch rust-port
cargo run                                   # abre o app
cargo run -- demo@127.0.0.1:2222            # já conecta (senha em AVELOG_PASSWORD)
cargo run -- --telnet 127.0.0.1:2323        # Telnet
```

### Scripts

| Comando | Descrição |
| --- | --- |
| `cargo run` | Abre o app em modo de desenvolvimento |
| `cargo build` | Compila em modo debug |
| `cargo build --release` | Compila otimizado (LTO) |
| `cargo fmt --check` | Confere a formatação |
| `cargo clippy --all-targets -- -D warnings` | Executa o lint sem tolerar avisos |
| `cargo test` | Executa os testes (cofre, migração e normalização) |
| `cargo run --bin test-server` | Sobe o SSH em `127.0.0.1:2222` (`demo`/`demo123`) e o Telnet em `127.0.0.1:2323` |
| `cargo run --bin smoke` | Testa as conexões e imprime o cofre |
| `cargo run --bin smoke -- store` | Mostra o que foi lido de `state.json` |
| `cargo run --bin smoke -- seed` | Grava dois hosts de teste no cofre |
| `scripts/build-macos.sh` | Gera `release/Avelog.app` |
| `scripts/build-linux.sh` | Gera `release/Avelog.AppDir` (+ AppImage, se houver `appimagetool`) |
| `scripts/build-windows.ps1` | Gera `release/Avelog-<versão>-portatil.exe` (+ `.zip`) |

Variáveis de ambiente: `AVELOG_DATA` (pasta de dados), `AVELOG_DEBUG`
(diagnóstico), `AVELOG_DEBUG_SSH` (diagnóstico do SSH), `AVELOG_MEM` (medição de
memória), `AVELOG_TEST_UI` (roteiro de interface), `AVELOG_ALLOW_PRODUCTION=1`
(confirma abrir o cofre de produção na beta) e `AVELOG_NATIVE_CPU=1` nos scripts
de empacotamento (compila só para este processador).

### Estrutura

| Pasta | Conteúdo |
| --- | --- |
| `src` | Código do app: janela, temas, cofre, SSH/Telnet, terminal e interface |
| `src/bin` | `smoke` (testes das conexões e do cofre) e `test-server` (SSH e Telnet de teste) |
| `assets` | Ícones SVG e logo |
| `scripts` | Empacotamento portátil (`.app`, AppImage, `.exe`) |
| `build` | Ícones do pacote (`icon.icns`, `icon.png`, `icon.ico`) |
| `vendor` | Correções locais de duas crates (veja abaixo) |

O `Cargo.toml` fixa a última versão de cada crate. Duas delas ainda têm código
que uma versão futura do Rust vai rejeitar: `block` (um `static` de tipo
inabitado) e `proc-macro-error2` (o `pub use proc_macro`), que chegam pelo
`gpui`. As cópias em `vendor/` corrigem só isso: `vendor/block` troca o `static`
por um tipo habitado e `vendor/stacksafe-macro` reescreve o `#[stacksafe]` sem o
`proc-macro-error2`, que sai da árvore de dependências. `Cargo.lock` é
versionado.

### Publicação

Tags `v2.0.0-beta.N` publicam uma pré-release com os três sistemas e o
`SHA256SUMS.txt`; tags `v2.0.0` publicam a versão estável da trilha 2.x. O
workflow `Release` valida a versão do `Cargo.toml` contra a tag antes de
compilar. A versão 1.x continua sendo publicada a partir de `main`.

## Contribuição

Leia o [CONTRIBUTING.md](CONTRIBUTING.md) antes de enviar um pull request. O
histórico de mudanças está no [CHANGELOG.md](CHANGELOG.md).

## Licença

Distribuído sob a licença [MIT](LICENSE). Copyright © 2026 Avelog.
