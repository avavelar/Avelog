# Changelog

Todas as mudanças relevantes deste projeto são registradas neste arquivo.

O formato segue o [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/)
e o projeto usa [Versionamento Semântico](https://semver.org/lang/pt-BR/).

## [Não lançado]

## [1.2.5] - 2026-12-23

### Corrigido

- Agora é possível soltar um painel arrastado em qualquer ponto da barra de
  abas à direita do botão `+`, e não apenas sobre o próprio botão.

## [1.2.4] - 2026-12-23

### Alterado

- Dependências atualizadas: Electron 45.8.2, Vite 8.4.4, TypeScript 7.1.2,
  `@types/node` 26.6.12, `@types/react` 19.3.4 e `lucide-react` 1.94.0.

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
