# Changelog

Todas as mudanças relevantes deste projeto são registradas neste arquivo.

O formato segue o [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/)
e o projeto usa [Versionamento Semântico](https://semver.org/lang/pt-BR/).

## [2.0.0-beta.1] - 2026-12-08

Primeira pré-release da trilha nativa experimental. A versão estável continua
sendo o Avelog 1.x (Electron), publicado a partir de `main`.

### Adicionado

- App nativo em Rust + GPUI para Windows, macOS e Linux: janela, doze temas e
  22 cores de destaque, cores de terminal por host, cofre local, SSH (`russh`)
  e Telnet, terminal (`alacritty_terminal`), abas, painéis divididos, snippets,
  gravação de sessão e busca.
- Migração automática do Avelog 1.x no Windows: lê `avelog-data.json` e
  `Local State`, desprotege a chave DPAPI e descriptografa os segredos `v10`
  (AES-256-GCM). Um backup datado é criado antes de qualquer gravação.
- Falha de migração abre o app em modo somente leitura, com o motivo no aviso
  inicial, sem sobrescrever os arquivos originais.
- Importação automática das chaves sem passphrase de `~/.ssh`, respeitando
  `autoImportedKeys` para não recriar chaves removidas pelo usuário.
- Isolamento da beta em `AvelogData-beta`; abrir o cofre de produção via
  `AVELOG_DATA` exige `AVELOG_ALLOW_PRODUCTION=1`.
- Reutilização da senha digitada no prompt ao reconectar e ao dividir painéis,
  sem gravá-la no cofre.
- Autenticação automática com a mesma ordem do 1.x: `none`, senha,
  keyboard-interactive, todas as chaves salvas e agente SSH (pipe nomeado no
  Windows e `SSH_AUTH_SOCK`).
- Servidor de testes das conexões em Rust (`cargo run --bin test-server`).

### Alterado

- Versão do pacote para `2.0.0-beta.1`; pré-releases são publicadas separadas
  das versões estáveis.
- Testes de unidade para o cofre, a migração, o formato `v10`, o `Local State`,
  a normalização de configurações e os backups.

### Segurança

- Senhas, chaves privadas e passphrases são gravadas em AES-256-GCM
  (`secrets.enc`), com a chave em `vault.key` protegida por permissão `0600`
  no Unix e ACL restrita ao usuário no Windows.
- A migração nunca apaga nem altera `avelog-data.json` ou `Local State`.

## [1.2.3] - 2026-12-07

### Alterado

- Dependências atualizadas: Electron 45.6.1, Vite 8.4.1,
  `@vitejs/plugin-react` 6.3.1 e `lucide-react` 1.87.0.

## [1.2.2] - 2026-12-03

### Alterado

- Dependências atualizadas: `lucide-react` 1.84.0, `sharp` 0.35.6 e
  `cross-spawn` 7.1.2.

## [1.2.1] - 2026-12-03

### Adicionado

- Catálogo com 12 temas e 22 cores de destaque predefinidas, totalizando 264
  combinações, além do seletor de cor personalizada.
- Temas Nebulosa, Pôr do sol, Rosé, Café, Papel e Grafite claro.
- Cores de terminal e da barra de título sincronizadas com o tema escolhido.
- Cores personalizadas de fundo, texto, seleção e texto selecionado por host.

### Alterado

- O tema Grafite claro é uma variação mais clara do Grafite. Configurações que
  apontavam para o antigo tema Ártico são migradas automaticamente.
- Abas receberam contraste mais suave entre o estado ativo e os inativos, sem o
  contorno grosseiro da versão anterior.
- Identidade visual, barra superior e tela de aparência foram refinadas.

## [1.1.0] - 2026-12-02

### Adicionado

- Temas de interface e divisão livre de painéis.
- Reordenação de abas por arrasto e criação de painéis aninhados.

### Corrigido

- Arrasto da janela, foco do terminal e ajustes visuais das abas.
