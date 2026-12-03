# Avelog

[![CI](https://github.com/avavelar/Avelog/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/avavelar/Avelog/actions/workflows/ci.yml)
[![CodeQL](https://github.com/avavelar/Avelog/actions/workflows/codeql.yml/badge.svg?branch=main)](https://github.com/avavelar/Avelog/actions/workflows/codeql.yml)
[![Release](https://img.shields.io/github/v/release/avavelar/Avelog?sort=semver)](https://github.com/avavelar/Avelog/releases/latest)
[![Licença](https://img.shields.io/github/license/avavelar/Avelog)](LICENSE)

Terminal SSH e Telnet portátil para Windows 11, com interface em português.

## Baixar

Baixe a versão mais recente na página de
[Releases](https://github.com/avavelar/Avelog/releases/latest):

- `Avelog-<versão>-portatil.exe` — executável único, ideal para levar em
  pendrive. É maior porque o conteúdo fica sem compressão para abrir mais
  rápido.
- `Avelog-<versão>-portatil.zip` — menor; basta extrair a pasta e executar
  `Avelog.exe`. Depois da primeira extração, abre rapidamente.

Cada release também publica um `SHA256SUMS.txt` para conferir a integridade dos
arquivos:

```powershell
Get-FileHash .\Avelog-1.2.1-portatil.exe -Algorithm SHA256
```

> O executável não tem assinatura digital. Se o Windows exibir o aviso do
> SmartScreen, clique em "Mais informações" e depois em "Executar assim mesmo".

## Como usar

O app não precisa de instalação. Na primeira execução, o Avelog cria a pasta
`AvelogData` ao lado do executável (no caso do `.exe` portátil, ao lado do
arquivo que você executou). Todos os hosts, grupos, chaves, snippets e
configurações ficam nessa pasta. Para migrar o app, copie o executável e a pasta
`AvelogData` juntos.

## Recursos

- Conexões SSH e Telnet, com autenticação automática por chaves salvas, agente
  SSH do Windows ou senha solicitada na conexão.
- Chaves sem passphrase de `~/.ssh` são importadas automaticamente ao iniciar.
  O gerenciamento manual continua disponível em **Chaves SSH**.
- A senha pode ser informada e salva já no cadastro do host (ou depois, ao
  conectar). Ela fica criptografada no cofre e pode ser removida na edição.
- Abas, painéis divididos e reconexão por painel. Arraste uma aba na barra para
  reordená-la, como no navegador. Para dividir a tela, arraste a aba até a área
  do terminal: esquerda/direita lado a lado, topo/baixo empilhado. O arrasto
  apenas reorganiza as sessões já abertas; ele não cria conexões novas.
- Divisão livre de painéis: os botões de dividir à direita e abaixo criam
  árvores de divisão aninhadas, sem limite de painéis por aba.
- Arraste o cabeçalho de qualquer painel, inclusive o segundo de uma tela
  dividida, para reorganizar, juntar painéis (solta no centro do outro, com
  confirmação) ou soltar na barra de abas para desfazer a divisão.
- O botão **+** e o atalho `Ctrl+T` abrem a lista de hosts salvos. Escolha um
  host para conectar na hora ou use **Cadastrar novo host**; **Conexão rápida**
  continua disponível para uma conexão temporária sem salvar.
- Clique com o botão direito no terminal para colar. Use `Shift` ou `Ctrl` +
  clique direito para abrir o menu de copiar, selecionar tudo e limpar.
- Ao encerrar a sessão (por `exit`, logout, saída com qualquer código ou fim da
  conexão Telnet), o painel fecha automaticamente; se era o último, a aba
  também fecha. Apenas falhas de conexão mantêm o painel aberto com o aviso e o
  botão **Reconectar**.
- Barra superior única com logo, abas e ações; o terminal da sessão ativa
  recebe o foco do teclado automaticamente ao conectar ou trocar de aba.
- Barra lateral recolhível pelo botão no canto superior esquerdo ou por
  `Ctrl+Shift+B`.
- Cofre de hosts com grupos, favoritos, tags e busca (`Ctrl+K`). Hosts sem
  grupo aparecem em **Geral**.
- Senhas e chaves privadas criptografadas com DPAPI (`safeStorage`).
- Verificação de chave de host (TOFU) com fingerprint SHA-256.
- Snippets reutilizáveis, executáveis no terminal ativo.
- 12 temas (escuro, meia-noite, grafite, grafite claro, oceano, floresta,
  nebulosa, pôr do sol, rosé, café, claro e papel) e 22 cores de destaque
  predefinidas, com seletor de cor personalizada. São 264 combinações, além de
  cores personalizáveis para fundo, texto, seleção e texto selecionado do
  terminal.
- Gravação de sessão em `.txt`, com botão liga/desliga por painel.
  O arquivo registra a saída remota e um cabeçalho/rodapé com host, protocolo,
  início, duração e motivo do encerramento. Sequências ANSI são removidas para
  o arquivo ficar legível no Bloco de Notas.
- Busca no terminal (`Ctrl+Shift+F`).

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

## Onde ficam os dados

| Modo | Local |
| --- | --- |
| Portátil | `AvelogData` ao lado do executável |
| Desenvolvimento | `.dev-data` na raiz do projeto |
| Fallback | pasta `userData` do Electron |

Os logs de sessão são salvos no local escolhido no diálogo de gravação. O
diálogo abre por padrão na pasta Documentos.

## Desenvolvimento

### Requisitos

- Windows 11
- [Node.js](https://nodejs.org/) 22 ou superior
- npm

```powershell
npm ci
npm run dev
```

### Scripts

| Comando | Descrição |
| --- | --- |
| `npm run dev` | Inicia o app em modo de desenvolvimento |
| `npm run typecheck` | Verifica os tipos do processo principal e do renderer |
| `npm run build` | Compila main, preload e renderer |
| `npm run check` | Executa `typecheck` e `build` em sequência |
| `npm run start` | Executa a compilação local |
| `npm run dist` | Gera o `.exe` e o `.zip` portáteis em `release/` |
| `npm run dist:portable` | Gera apenas o executável portátil |
| `npm run dist:zip` | Gera apenas o zip portátil |

`npm run dist` gera os artefatos em `release/`, que não é versionado. O `.exe`
usa armazenamento sem compressão para iniciar mais rápido; o `.zip` usa
compressão normal para ficar menor.

### Estrutura

| Pasta | Conteúdo |
| --- | --- |
| `src/main` | Processo principal do Electron: SSH, Telnet, armazenamento e IPC |
| `src/preload` | Ponte segura entre o processo principal e a interface |
| `src/renderer` | Interface React, terminal xterm.js e estilos |
| `src/shared` | Tipos e contratos de IPC compartilhados |
| `scripts` | Geração de ícone, servidores de teste e automação via CDP |

### Servidores de teste

`scripts/test-servers.mjs` sobe um SSH em `127.0.0.1:2222` (`demo` / `demo123`)
e um Telnet em `127.0.0.1:2323`:

```powershell
node scripts/test-servers.mjs
```

### Automação de testes

`scripts/cdp.mjs` conecta ao app via Chrome DevTools Protocol (porta 9222, ou
`CDP_PORT`). Ações disponíveis: `eval`, `shot`, `reload`, `type`, `keyimport`.

## Segurança

- Senhas e chaves privadas são criptografadas com DPAPI antes de serem gravadas.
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
