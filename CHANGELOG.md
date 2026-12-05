# Changelog

Todas as mudanças relevantes deste projeto são registradas neste arquivo.

O formato segue o [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/)
e o projeto usa [Versionamento Semântico](https://semver.org/lang/pt-BR/).

## [Não lançado]

### Adicionado

- O app nativo em Rust + GPUI em macOS, Windows e Linux: janela, doze temas e
  22 cores de destaque com seletor próprio, cores do terminal por host, logo e
  abas novas, cofre em AES-256-GCM, SSH (`russh`) e Telnet, terminal
  (`alacritty_terminal`), abas, painéis, snippets, gravação de sessão e busca.
  É a versão 1.2.2 do app.
- Servidor de testes das conexões em Rust (`cargo run --bin test-server`).

### Alterado

- O Avelog passa a ser o app nativo: o código, os assets e os scripts de
  empacotamento ficam na raiz do repositório, e CI, CodeQL, dependabot e
  documentação acompanham.

### Removido

- A versão Electron: o TypeScript do processo principal, preload e renderer
  (React/xterm.js), o build em Node (electron-vite e electron-builder) e os
  `tsconfig*.json`.
- O servidor de testes em Node (`scripts/test-servers.mjs`).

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
