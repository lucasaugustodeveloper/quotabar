# T01 — Sondagem de coleta e bandeja XFCE

Data: 2026-12-07. Ambiente: Linux, XFCE em X11. Este relatório registra somente estrutura e disponibilidade; não contém credenciais, identidade de conta nem valores de cotas.

## Procedimento e resultados

| Verificação | Comando ou método | Resultado |
|---|---|---|
| Codex instalado | `codex --version` | `codex-cli 0.174.0` |
| Claude instalado | `claude --version` | Claude Code `2.1.332` |
| Gemini CLI | busca do executável `gemini` no PATH | indisponível |
| CodexBar CLI | busca do executável `codexbar` no PATH | indisponível; versão local não verificável |
| Codex, limites reais | `python3 scripts/t01_probe_codex.py` | consulta local autorizada funcionou fora do sandbox; só nomes de campos foram impressos |
| XFCE/X11 | `xprop -root _NET_SUPPORTING_WM_CHECK` | servidor X11 acessível fora do sandbox |
| Plugin de bandeja | `xfconf-query -c xfce4-panel -lv` | `systray` presente no painel 0, plugin 6 |

O sandbox desta sessão bloqueou o acesso ao X11 e à configuração do painel. As duas consultas XFCE acima passaram fora dele. A prova do Codex também exigiu execução fora do sandbox. Isso é uma limitação do ambiente de teste, não do host XFCE.

## Matriz de campos observados

`P` = presente na resposta real; `N/V` = não verificado; `—` = fonte indisponível neste ambiente. Presença de um campo não confirma valor preenchido nem semântica além do nome.

| Fonte | Consulta real | Percentual | Duração/unidade | Reset | Conta/plano | Fonte/horário da coleta |
|---|---|---|---|---|---|---|
| Codex app-server, `account/rateLimits/read` | P | `primary.usedPercent`, `secondary.usedPercent` (P) | `windowDurationMins` (P, minutos) | `resetsAt` (P; unidade deve ser validada antes da implementação) | `accountId`, `planType` (P; valores ocultos) | app-server local; horário de coleta pelo cliente, não retornado na estrutura inspecionada |
| Claude Code | N/V | N/V | N/V | N/V | N/V | N/V |
| Gemini CLI | — | — | — | — | — | — |
| CodexBar CLI | — | — | — | — | — | — |

O script da sondagem Codex limita a saída a nomes de campos e códigos de erro. Ele não grava a resposta bruta. As janelas `primary` e `secondary` foram observadas, mas não foram rotuladas como diária ou semanal: a duração retornada deve determinar a apresentação.

## Alternativas autorizadas e sintaxe

- **Codex:** o [app-server oficial](https://github.com/openai/codex/blob/main/codex-rs/app-server/README.md) documenta `account/rateLimits/read`; foi validado com a versão instalada. Candidato principal para o adapter Codex.
- **Claude:** a [documentação oficial do status line](https://code.claude.com/docs/en/statusline) descreve `rate_limits.five_hour` e `rate_limits.seven_day`, com `used_percentage` e `resets_at` em segundos Unix. Os campos só aparecem depois da primeira resposta de API em sessões elegíveis e cada janela pode faltar. Ainda falta validar uma coleta real local sem alterar configuração do usuário. `claude --help` não mostrou um comando de consulta de cotas não interativo.
- **Gemini:** a [documentação oficial](https://github.com/google-gemini/gemini-cli/blob/main/docs/resources/quota-and-pricing.md) aponta `/stats model` para estatísticas da sessão e limites aplicáveis. Não há CLI instalado para testar saída ou automação aqui.
- **CodexBar:** a [documentação de CLI](https://github.com/steipete/CodexBar/blob/main/docs/cli.md) confirma binários Linux e sintaxe `codexbar usage --provider codex --format json` (idem `claude`/`gemini`). A sintaxe foi conferida na documentação, não na instalação local. A [integração Linux](https://github.com/steipete/CodexBar/blob/main/Integrations/Linux/README.md) também existe. Nenhuma fonte CodexBar foi declarada funcional neste host.

## Bandeja: estado da prova

| Comportamento | Estado |
|---|---|
| Plugin `systray` presente | confirmado por configuração do painel |
| Criação de ícone | pendente de teste com aplicativo |
| Atualização de ícone | pendente |
| Clique | pendente |
| Hover/tooltip | pendente |
| Menu nativo | pendente |
| Abertura de janela por menu | pendente |

**Recomendação provisória:** usar o app-server do Codex como primeiro caminho de coleta e manter adapters substituíveis. Para Claude, validar a entrada do status line numa sessão elegível; para Gemini, validar após instalação/autenticação autorizadas. Não iniciar T02 até que o fallback de interação do tray tenha prova ou seja marcado indisponível com teste reproduzível.
