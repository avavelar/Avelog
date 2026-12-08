# Política de segurança

## Versões suportadas

| Versão | Linha | Suporte |
| --- | --- | --- |
| 1.2.x | Electron (`main`) | Sim, estável |
| 2.0.0-beta.x | Rust + GPUI (`rust-port`) | Sim, experimental (beta atual) |
| Anteriores | — | Não |

A trilha 2.x é experimental: as correções de segurança são aplicadas na beta
mais recente, sem garantia de compatibilidade de dados entre betas. A versão
1.x permanece a linha estável.

## Como relatar uma vulnerabilidade

Não abra uma issue pública para vulnerabilidades. Use o canal privado do
GitHub:

<https://github.com/avavelar/Avelog/security/advisories/new>

Inclua, se possível:

- versão do Avelog e sistema operacional (Windows, macOS ou Linux);
- formato usado (`.exe` portátil, `.zip`, `.AppImage`, `.app` ou compilação
  local);
- passos para reproduzir e impacto esperado;
- prova de conceito ou capturas, sem credenciais reais.

Se o canal privado não estiver disponível, abra uma issue pública apenas
informando que deseja relatar um problema de segurança, sem incluir detalhes.

## Escopo

São considerados problemas de segurança:

- vazamento ou gravação insegura de senhas, chaves privadas e passphrases;
- falhas na criptografia do cofre local (`secrets.enc`/`vault.key`) ou no
  controle de acesso aos arquivos;
- falhas na migração do Avelog 1.x, incluindo DPAPI, `v10`/AES-256-GCM e backups;
- falhas na verificação de chave de host SSH (TOFU);
- falhas no isolamento da beta, como abrir ou sobrescrever o cofre de produção
  sem a confirmação `AVELOG_ALLOW_PRODUCTION=1`;
- execução de código ou escalada de privilégios via terminal, cofre ou
  empacotamento;
- inclusão de dependências comprometidas ou artefatos de release adulterados.

Ficam fora do escopo engenharia social, malware já presente na máquina,
acesso físico ao computador e problemas em servidores remotos.

## Divulgação

Pedimos que a divulgação seja coordenada. Assim que a correção estiver
disponível, o crédito será dado no aviso de segurança, caso o autor deseje se
identificar. Não há prazo formal de resposta, mas os relatos são tratados com
prioridade.
