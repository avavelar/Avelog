# Contribuindo com o Avelog

Obrigado pelo interesse em contribuir. Este documento resume o fluxo de
trabalho, os padrões do projeto e o que é esperado em uma contribuição.

## Antes de começar

- Para bugs, use o template de issue e inclua os passos para reproduzir.
- Para mudanças maiores, abra uma issue antes de investir na implementação.
- Vulnerabilidades **não** devem ser relatadas em issues públicas. Siga o
  [SECURITY.md](SECURITY.md).

## Ambiente de desenvolvimento

Requisitos:

- [Rust](https://rustup.rs/) estável (edition 2024)
- Git
- No Linux: `libxkbcommon-dev`, `libwayland-dev`, `libx11-dev`, `libxcb1-dev`,
  `libasound2-dev`, `libfontconfig1-dev`, `libssl-dev` e `pkg-config`
- No Windows: Windows SDK (o `fxc.exe` compila os shaders do GPUI)
- No macOS: Xcode Command Line Tools (para `codesign` no empacotamento)

```bash
git clone https://github.com/avavelar/Avelog.git
cd Avelog
cargo run
```

O app é nativo em Rust + GPUI: a janela é desenhada pelo GPUI, o terminal usa o
motor do Alacritty/Zed e o SSH usa o `russh`. Não há Node, npm nem Electron no
fluxo de desenvolvimento. Esta é a trilha **2.x experimental** (`rust-port`); a
versão estável 1.x continua em `main`.

## Scripts

| Comando | Descrição |
| --- | --- |
| `cargo run` | Abre o app em modo de desenvolvimento |
| `cargo build` | Compila em modo debug |
| `cargo build --release` | Compila otimizado (LTO; ~3,5 min) |
| `cargo fmt` | Formata o código |
| `cargo clippy --all-targets -- -D warnings` | Executa o lint sem tolerar avisos |
| `cargo test` | Executa os testes do cofre e da migração |
| `cargo run --bin test-server` | Sobe o SSH em `127.0.0.1:2222` e o Telnet em `127.0.0.1:2323` |
| `cargo run --bin smoke` | Testa as conexões e imprime o cofre |
| `scripts/build-macos.sh` | Gera `release/Avelog.app` |
| `scripts/build-linux.sh` | Gera `release/Avelog.AppDir` (e o AppImage) |
| `scripts/build-windows.ps1` | Gera `release/Avelog-<versão>-portatil.exe` e o `.zip` |

Os servidores de teste (`cargo run --bin test-server`) aceitam `demo` /
`demo123` e qualquer chave do usuário `demo`; o `smoke` conecta nos dois e
exercita o cofre. A interface tem um roteiro próprio com `AVELOG_TEST_UI=1`.

## Padrões de código

- Rust 2024, formatado com `cargo fmt` (4 espaços) e sem avisos novos do
  `cargo clippy`.
- Textos da interface, mensagens de erro e documentação em português.
- Preserve a compatibilidade dos dados salvos em `AvelogData-beta` (e em
  `AVELOG_DATA`, quando usado). Ao alterar tipos persistidos ou a migração,
  inclua validação e testes em `src/store.rs`, sem sobrescrever os arquivos do
  Avelog 1.x.
- Não edite dependências fora de `vendor/`; as cópias de lá corrigem só o que
  impede a compilação com as versões futuras do Rust.
- Não inclua senhas, chaves, endereços reais ou outros dados sensíveis em
  commits, issues, capturas de tela ou testes.

## Checklist do pull request

- [ ] `cargo fmt --check` passa.
- [ ] `cargo clippy --all-targets -- -D warnings` passa.
- [ ] `cargo test` passa.
- [ ] `cargo build --release` passa.
- [ ] A mudança foi testada no meu sistema (macOS, Windows ou Linux).
- [ ] Mudanças visuais incluem captura de tela ou descrição do antes/depois.
- [ ] O `CHANGELOG.md` foi atualizado quando a mudança é visível ao usuário.
- [ ] Nenhum dado sensível ou artefato de `release/` foi incluído.

## Publicação

O workflow `Release` é executado ao enviar uma tag `v*.*.*` e publica os três
sistemas e o `SHA256SUMS.txt` automaticamente. Versões com sufixo (por exemplo,
`v2.0.0-beta.1`) são publicadas como **pré-release** e não viram a versão mais
recente. Para republicar uma tag existente, use **Actions → Release → Run
workflow** e informe a tag.

Antes de criar a tag:

1. Atualize `version` no `Cargo.toml`; os scripts de empacotamento leem a versão
   de lá e o `Cargo.lock` acompanha no build.
2. Registre a mudança no `CHANGELOG.md`.
3. Execute `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
   `cargo test` e `cargo build --release`.
4. Crie e envie a tag: `git tag -a v2.0.0-beta.1 -m "Avelog 2.0.0-beta.1"` e
   `git push origin v2.0.0-beta.1`.

## Commits

Use mensagens curtas e no imperativo, como `Corrige foco do terminal` ou
`Adiciona tema Grafite claro`. Evite commits que misturem refatorações amplas
com correções não relacionadas.
