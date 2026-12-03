# Avelog

Terminal SSH e Telnet portátil para Windows 11, com interface em português.

## Como usar

O app não precisa de instalação. Escolha um dos arquivos em `release`:

- `Avelog-1.2.1-portatil.exe` — executável único, ideal para levar em pendrive.
  É maior porque o conteúdo fica sem compressão para abrir mais rápido.
- `Avelog-1.2.1-portatil.zip` — menor; basta extrair a pasta e executar
  `Avelog.exe`. Depois da primeira extração, abre rapidamente.

Na primeira execução, o Avelog cria a pasta `AvelogData` ao lado do executável
(no caso do `.exe` portátil, ao lado do arquivo que você executou). Todos os
hosts, grupos, chaves, snippets e configurações ficam nessa pasta. Para migrar
o app, copie o executável e a pasta `AvelogData` juntos.

> O executável não tem assinatura digital. Se o Windows exibir o aviso do
> SmartScreen, clique em "Mais informações" e depois em "Executar assim mesmo".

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

O projeto usa Node portátil em `.tools/node` (não é necessário instalar Node no
sistema). No PowerShell:

```powershell
$env:Path = "$PWD\.tools\node;$env:Path"
& .\.tools\node\npm.cmd install
& .\.tools\node\npm.cmd run dev
```

Verificações e build:

```powershell
& .\.tools\node\npm.cmd run typecheck
& .\.tools\node\npm.cmd run build
& .\.tools\node\npm.cmd run dist
```

`npm run dist` gera o executável portátil e o zip em `release/`. O `.exe` usa
armazenamento sem compressão para iniciar mais rápido; o `.zip` usa compressão
normal para ficar menor.

### Servidores de teste

`scripts/test-servers.mjs` sobe um SSH em `127.0.0.1:2222` (`demo` / `demo123`)
e um Telnet em `127.0.0.1:2323`:

```powershell
& .\.tools\node\node.exe scripts\test-servers.mjs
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
