# T01 — Sondagem de coleta e bandeja XFCE

Data: 2026-12-07. Ambiente: Linux, XFCE em X11. Este relatório registra somente estrutura e disponibilidade; não contém credenciais, identidade de conta nem valores de cotas.

## Procedimento e resultados

| Verificação | Comando ou método | Resultado |
|---|---|---|
| Codex instalado | `codex --version` | `codex-cli 0.174.0` |
| Claude instalado | `claude --version` | Claude Code `2.1.332` |
| Gemini CLI | busca do executável `gemini` no PATH | indisponível |
| CodexBar CLI | busca do executável `codexbar` no PATH | indisponível; versão local não verificável |
| Codex, limites reais | `python3 scripts/t01_probe_codex.py` | consulta local autorizada funcionou; somente nomes de campos e classificação da escala do reset foram impressos |
| XFCE/X11 | `xprop -root _NET_SUPPORTING_WM_CHECK` | servidor X11 acessível fora do sandbox |
| Plugin de bandeja | `xfconf-query -c xfce4-panel -lv` | `systray` presente no painel 0, plugin 6 |

Na primeira sessão, o sandbox bloqueou o acesso ao X11, à configuração do painel e à prova do Codex; as consultas passaram fora dele. Na continuação da T01, o X11 e a prova do Codex funcionaram no sandbox, mas o barramento D-Bus da sessão e o aplicativo gráfico exigiram execução fora dele. Essas diferenças são limitações do ambiente de teste, não prova de incompatibilidade do XFCE.

## Matriz de campos observados

`P` = presente na resposta real; `N/V` = não verificado; `—` = fonte indisponível neste ambiente. Presença de um campo não confirma valor preenchido nem semântica além do nome.

| Fonte | Consulta real | Percentual | Duração/unidade | Reset | Conta/plano | Fonte/horário da coleta |
|---|---|---|---|---|---|---|
| Codex app-server, `account/rateLimits/read` | P | `primary.usedPercent`, `secondary.usedPercent` (P) | `windowDurationMins` (P, minutos) | `resetsAt` (P; valores numéricos na escala de segundos Unix, sem valores registrados) | `accountId`, `planType` (P; valores ocultos) | app-server local; horário de coleta pelo cliente, não retornado na estrutura inspecionada |
| Claude Code | N/V; não há coleta não interativa de cotas validada neste host | N/V | N/V | N/V | N/V | N/V |
| Gemini CLI | — | — | — | — | — | — |
| CodexBar CLI | — | — | — | — | — | — |

O script da sondagem Codex limita a saída a nomes de campos, códigos de erro e classificação da escala de `resetsAt`. Ele não grava a resposta bruta. A escala numérica é compatível com segundos Unix; o adapter ainda deve validar tipo e faixa de cada resposta. As janelas `primary` e `secondary` foram observadas, mas não foram rotuladas como diária ou semanal: a duração retornada deve determinar a apresentação.

## Alternativas autorizadas e sintaxe

- **Codex:** o [app-server oficial](https://github.com/openai/codex/blob/main/codex-rs/app-server/README.md) documenta `account/rateLimits/read`; foi validado com a versão instalada. Candidato principal para o adapter Codex.
- **Claude:** a [documentação oficial do status line](https://code.claude.com/docs/en/statusline) descreve `rate_limits.five_hour` e `rate_limits.seven_day`, com `used_percentage` e `resets_at` em segundos Unix. Os campos só aparecem depois da primeira resposta de API em sessões elegíveis e cada janela pode faltar. `claude --version` confirmou `2.1.332`; `claude --help` não mostrou comando de consulta de cotas não interativo. Não houve coleta real local validada sem iniciar sessão de inferência ou alterar a configuração do usuário. Neste host, a fonte fica **não verificada para coleta automática**.
- **Gemini:** a [documentação oficial](https://github.com/google-gemini/gemini-cli/blob/main/docs/resources/quota-and-pricing.md) aponta `/stats model` para estatísticas da sessão e limites aplicáveis. Não há CLI instalado para testar saída ou automação aqui.
- **CodexBar:** a [documentação de CLI](https://github.com/steipete/CodexBar/blob/main/docs/cli.md) confirma binários Linux e sintaxe `codexbar usage --provider codex --format json` (idem `claude`/`gemini`). A sintaxe foi conferida na documentação, não na instalação local. A [integração Linux](https://github.com/steipete/CodexBar/blob/main/Integrations/Linux/README.md) também existe. Nenhuma fonte CodexBar foi declarada funcional neste host.

## Bandeja: prova no XFCE/X11

Executável de sondagem: `cargo run -p quotabar-desktop --bin t01_tray_spike --features tray-spike`. A feature habilita `tauri/tray-icon` e `tauri/linux-ksni` somente para a sondagem; o app principal ainda não implementa a bandeja. O ícone usa cores fixas de teste, sem cotas simuladas. O serviço `org.kde.StatusNotifierWatcher` registrou o item, e o painel mostrou o quadrado rosa após a atualização automática de cinco segundos. A consulta D-Bus à propriedade `IconPixmap` confirmou a nova cor.

| Comportamento | Estado |
|---|---|
| Plugin `systray` presente | confirmado por configuração do painel |
| Criação de ícone | confirmado: item registrado no StatusNotifierWatcher e visível no painel |
| Atualização de ícone | confirmada: `IconPixmap` e quadrado visível mudaram de pine para love |
| Clique esquerdo | confirmado: `Activate` emitiu `TrayIconEvent::Click` e abriu a janela |
| Hover/tooltip | texto `QuotaBar T01` exposto pela propriedade D-Bus `ToolTip`; tooltip visual não apareceu no painel após hover, portanto não é base confiável da UX neste host |
| Menu nativo | confirmado visualmente pelo clique direito; `Abrir QuotaBar` e `Sair` expostos em `/MenuBar` |
| Abertura de janela por menu | confirmada: com a janela inicialmente oculta, o evento do item `Abrir QuotaBar` executou o callback e a janela apareceu no gerenciador de janelas |

**Recomendação:** usar o app-server oficial do Codex como primeiro caminho de coleta e manter adapters substituíveis. Para o XFCE testado, usar StatusNotifierItem via `linux-ksni`, com clique para abrir e item de menu como fallback; apresentar informação essencial no painel, sem depender de hover. Claude continua sem fonte automática validada neste host; validar a entrada do status line numa sessão elegível antes de implementar seu adapter. Gemini depende de instalação e autenticação autorizadas. Nenhuma dessas fontes deve aparecer como funcional antes de teste real.
