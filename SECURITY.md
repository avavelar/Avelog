# Política de segurança

## Versões suportadas

| Versão | Suporte |
| --- | --- |
| 1.2.x | Sim |
| Anteriores | Não |

## Como relatar uma vulnerabilidade

Não abra uma issue pública para vulnerabilidades. Use o canal privado do
GitHub:

<https://github.com/avavelar/Avelog/security/advisories/new>

Inclua, se possível:

- versão do Avelog e versão do Windows;
- formato usado (`.exe` portátil, `.zip` ou compilação local);
- passos para reproduzir e impacto esperado;
- prova de conceito ou capturas, sem credenciais reais.

Se o canal privado não estiver disponível, abra uma issue pública apenas
informando que deseja relatar um problema de segurança, sem incluir detalhes.

## Escopo

São considerados problemas de segurança:

- vazamento ou gravação insegura de senhas, chaves privadas e passphrases;
- falhas na criptografia DPAPI (`safeStorage`) ou no armazenamento local;
- falhas na verificação de chave de host SSH (TOFU);
- execução de código ou escalada de privilégios via IPC, preload ou terminal;
- inclusão de dependências comprometidas ou artefatos de release adulterados.

Ficam fora do escopo engenharia social, malware já presente na máquina,
acesso físico ao computador e problemas em servidores remotos.

## Divulgação

Pedimos que a divulgação seja coordenada. Assim que a correção estiver
disponível, o crédito será dado no aviso de segurança, caso o autor deseje se
identificar. Não há prazo formal de resposta, mas os relatos são tratados com
prioridade.
