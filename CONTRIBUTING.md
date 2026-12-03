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

- Windows 11
- [Node.js](https://nodejs.org/) 22 ou superior
- npm

```powershell
npm ci
npm run dev
```

O app é específico para Windows; o terminal e a criptografia usam APIs do
sistema operacional.

## Scripts

| Comando | Descrição |
| --- | --- |
| `npm run dev` | Inicia o app em modo de desenvolvimento |
| `npm run typecheck` | Verifica os tipos do processo principal e do renderer |
| `npm run build` | Compila main, preload e renderer |
| `npm run start` | Executa a compilação local |
| `npm run dist` | Gera o `.exe` e o `.zip` portáteis em `release/` |
| `npm run dist:portable` | Gera apenas o executável portátil |
| `npm run dist:zip` | Gera apenas o zip portátil |
| `npm run icon` | Regenera os ícones a partir do SVG em `scripts/make-icon.mjs` |

## Padrões de código

- TypeScript em modo `strict`; evite `any` sem necessidade.
- Mantenha o estilo existente: 2 espaços, aspas simples e sem ponto e vírgula.
- Textos da interface, mensagens de erro e documentação em português.
- Preserve a compatibilidade dos dados salvos em `AvelogData`. Ao alterar
  tipos persistidos, inclua migração e validação em `src/main/store.ts`.
- Não inclua senhas, chaves, endereços reais ou outros dados sensíveis em
  commits, issues, capturas de tela ou testes.

## Checklist do pull request

- [ ] `npm run typecheck` passa.
- [ ] `npm run build` passa.
- [ ] A mudança foi testada no Windows 11.
- [ ] Mudanças visuais incluem captura de tela ou descrição do antes/depois.
- [ ] O `CHANGELOG.md` foi atualizado quando a mudança é visível ao usuário.
- [ ] Nenhum dado sensível ou artefato de `release/` foi incluído.

## Publicação

O workflow `Release` é executado ao enviar uma tag `v*.*.*` e publica os
artefatos e o `SHA256SUMS.txt` automaticamente. Para republicar uma tag
existente, use **Actions → Release → Run workflow** e informe a tag.

Antes de criar a tag:

1. Atualize a versão em `package.json` e `package-lock.json`.
2. Registre a mudança no `CHANGELOG.md`.
3. Execute `npm run check` e `npm run dist` localmente.
4. Crie e envie a tag: `git tag -a v1.2.1 -m "Avelog 1.2.1"` e
   `git push origin v1.2.1`.

## Commits

Use mensagens curtas e no imperativo, como `Corrige foco do terminal` ou
`Adiciona tema Grafite claro`. Evite commits que misturem refatorações amplas
com correções não relacionadas.
