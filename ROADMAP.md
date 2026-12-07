# Roadmap de desenvolvimento — QuotaBar

Este roadmap organiza o desenvolvimento incremental do QuotaBar. O produto começa como monitor local de cotas de ferramentas CLI no Linux/XFCE; integrações web e expansão de plataformas ficam para depois do MVP. A ordem respeita as dependências registradas em [docs/TASKS.md](docs/TASKS.md).

## Princípios de execução

- Validar provedores e bandeja no ambiente real antes de firmar a arquitetura de integração.
- Tratar fontes e campos como desconhecidos até validação documental e técnica. Ausência de dado aparece como N/D, nunca como zero.
- Preservar o último resultado válido quando uma consulta falhar e mostrar claramente erro ou desatualização.
- Manter credenciais locais, protegidas e fora de logs, fixtures e artefatos.
- Construir uma tarefa por vez. Atualizar `docs/TASKS.md` somente depois de executar os testes da tarefa; decisões arquiteturais novas devem ser registradas em ADR.
- Fixtures devem ser sanitizadas e identificadas como exemplos; não representam dados reais.

## Fases

### Fase 0 — Prova de viabilidade (T01)

**Objetivo:** resolver os maiores riscos antes do desenvolvimento do produto: acesso autorizado aos dados dos três CLIs e comportamento do tray em XFCE.

**Trabalho:**

1. Registrar versões e disponibilidade dos CLIs/CodexBar candidatos, sem expor dados de autenticação.
2. Conferir documentação e sintaxe instalada dos comandos candidatos para Codex, Claude Code e Gemini CLI.
3. Com sessões já autenticadas e autorização local, consultar cada fonte disponível e registrar os campos, unidades, timestamps, janelas, erros e escopo de conta observados.
4. Verificar separadamente ícone, atualização de ícone, clique, hover, menu nativo e abertura de janela no XFCE; anotar diferenças do host.
5. Sanitizar qualquer saída usada como fixture. Pesquisar uma alternativa autorizada por provedor quando o candidato não funcionar.

**Saídas:** relatório reproduzível de comandos/versões e matriz de campos por provedor; limitações conhecidas de bandeja; recomendação de integração com evidências e lacunas explícitas.

**Critério de saída:** caminhos de coleta e fallback de interação estão demonstrados ou claramente marcados como indisponíveis. Nenhuma integração é declarada funcional sem teste real autorizado. Mudança material de stack/escopo precisa de justificativa e aprovação do usuário.

### Fase 1 — Fundação técnica e contratos (T02–T03)

**Objetivo:** criar uma base compilável e contratos que representem dados incompletos com segurança.

**Trabalho:**

- Configurar workspace com Tauri 2, Rust, React, TypeScript, Vite e pnpm segundo a arquitetura aprovada; documentar dependências nativas necessárias.
- Configurar verificações de formatação, lint e testes locais/CI previstos, sem adicionar ferramentas ou mudar stack sem necessidade justificada.
- Definir tipos compartilhados para `ProviderUsage` e `UsageWindow`, estados, fonte, timestamps UTC e campos opcionais.
- Validar limites percentuais, períodos e valores ausentes; criar fixtures sanitizadas para sucesso parcial, erro, indisponibilidade e cache antigo.
- Manter `core` independente de Tauri e separar contratos de adapters.

**Dependências:** T01.

**Critério de saída:** workspace compila e verificações passam; contratos aceitam campos desconhecidos sem inventar valores; fixtures e testes cobrem estados parciais básicos.

### Fase 2 — Coleta CLI e núcleo de atualização (T04–T05)

**Objetivo:** obter dados reais de forma isolada por provedor e mantê-los disponíveis sem mascarar falhas.

**Trabalho:**

- Implementar adapters substituíveis para as fontes CLI confirmadas em T01.
- Executar subprocessos sem shell, com argumentos fixos, timeout, limite de saída e validação de respostas.
- Normalizar resultados para os contratos; preservar conta, plano, modelo e fonte apenas quando fornecidos.
- Isolar falhas: erro num provedor não impede os demais de atualizar.
- Criar scheduler configurável (padrão de cinco minutos), atualização sob demanda, consulta ao abrir quando o cache venceu, prevenção de sobreposição, backoff com jitter e respeito a limites da fonte.
- Manter último sucesso separado do estado atual da consulta; sinalizar dados desatualizados sem apagá-los.
- Calcular contagem regressiva localmente e consultar a fonte ao chegar ao reset, sem presumir renovação.

**Dependências:** T02 e T03 para T04; T04 para T05.

**Critério de saída:** adapters validados para fontes disponíveis, falhas isoladas, sem segredo em logs, cache e atualização observáveis em testes com fixtures/mocks e relógio controlável.

### Fase 3 — Bandeja e experiência principal (T06–T08)

**Objetivo:** tornar o estado acessível no XFCE e apresentar dados compreensíveis, inclusive quando incompletos.

**Trabalho:**

- Implementar o tray e menu/popup usando a alternativa que passou pela prova de viabilidade; manter fallback funcional para hosts com limitações.
- Construir painel compacto com abas CLI, Web e Geral; a aba Web pode inicialmente indicar indisponibilidade sem simular cotas.
- Aplicar tema Rosé Pine, cards por provedor, janelas de uso, progresso, resets relativo/absoluto, fonte e horário da atualização.
- Permitir alternância entre percentual usado/restante e modo compacto/detalhado.
- Representar estados conectado, desconectado, expirado, indisponível, erro e desatualizado sem depender apenas de cor.
- Não duplicar cotas compartilhadas sem identidade comprovada; mostrar N/D para informação ausente.
- Adicionar configurações para habilitar provedores e intervalo de atualização, além de atualização manual; persistir preferências sem segredos.
- Verificar navegação por teclado, contraste, escala e adaptação à área disponível.

**Dependências:** T02 e T01 para T06; T05 e T06 para T07; T07 para T08.

**Critério de saída:** no XFCE, painel e dados são acessíveis por clique ou fallback de menu; dados válidos e estados de falha são legíveis; preferências continuam após reiniciar.

### Fase 4 — MVP reproduzível (T09)

**Objetivo:** fechar o fluxo principal e permitir que outra pessoa reproduza a instalação e a validação.

**Trabalho:**

- Integrar testes do fluxo desde coleta até apresentação, incluindo ausência de campos, reset, cache, falha parcial e deduplicação comprovada.
- Executar smoke test em XFCE com fontes autorizadas disponíveis e registrar limitações do ambiente.
- Preparar AppImage inicial e instruções de dependências, configuração, execução e diagnóstico.
- Revisar logs e artefatos para assegurar que credenciais e dados pessoais não vazem.

**Dependências:** T08.

**Critério de saída:** critérios de aceitação MVP do PRD atendidos; instalação e smoke test reproduzíveis; nenhuma fonte é apresentada como funcional sem evidência real autorizada.

### Fase 5 — Descoberta e implementação web (T10–T11)

**Objetivo:** investigar integrações web sem comprometer o MVP CLI nem contornar mecanismos de acesso.

**Trabalho:**

- Pesquisar fontes oficiais/autorizadas para ChatGPT, Claude e Gemini Web.
- Documentar campos, escopo, autenticação permitida, limites e se a cota é compartilhada com o CLI; não extrair cookies automaticamente.
- Separar uso web, API paga e uso CLI; não somar cotas heterogêneas.
- Implementar somente fontes cuja viabilidade e autorização estejam estabelecidas, com consentimento quando necessário.

**Dependências:** T09 para T10; T10 para T11.

**Critério de saída:** relatório de viabilidade por serviço; integrações implementadas têm fonte e limitações visíveis e passam validação real autorizada. Fontes inviáveis permanecem explicitamente indisponíveis.

### Fase 6 — Melhorias posteriores (T12–T13)

**Objetivo:** ampliar conveniência, histórico e cobertura após estabilizar o fluxo básico.

**Trabalho candidato:** notificações em 75/90/100% e no reset; autostart; temas Moon/Dawn; distribuição DEB/AUR; validação em KDE, Cinnamon e outros hosts; histórico local SQLite; múltiplas contas; provedores adicionais; suporte Windows/macOS.

**Dependências:** base MVP concluída; cada iniciativa deve confirmar seu próprio escopo, requisitos de plataforma e impacto sobre credenciais/dados. Windows/macOS não fazem parte do compromisso inicial XFCE.

**Critério de saída:** cada recurso é entregue e documentado isoladamente, com testes específicos e sem degradar o uso local de baixo consumo.

## Marcos de produto

| Marco | Conteúdo | Evidência de conclusão |
|---|---|---|
| Viabilidade confirmada | T01 | Matriz de fontes reais e prova de interação XFCE |
| Núcleo pronto | T02–T05 | Workspace, contratos, adapters, cache e scheduler verificados |
| MVP utilizável | T06–T09 | Tray/painel XFCE, configurações, smoke test e AppImage |
| Web avaliada | T10 | Fontes autorizadas e compartilhamento documentados |
| Web seletiva | T11 | Apenas integrações viáveis implementadas e validadas |
| Expansão | T12–T13 | Recursos posteriores entregues por etapas |

## Fora do compromisso do MVP

- Cotas web antes da investigação e validação da Fase 5.
- Valores garantidos, limites inferidos ou renovação presumida de cotas.
- Servidor externo, inferência para medir uso ou extração automática de cookies.
- Suporte universal a bandejas ou binário universal para distribuições Linux.
- Windows, macOS, histórico, múltiplas contas e notificações como requisitos para liberar o MVP.

## Relação com o backlog

O backlog operacional continua em `docs/TASKS.md`, que é a referência para seleção da próxima tarefa e seus critérios de aceite. Este roadmap explica a sequência e os marcos; não marca tarefas como concluídas. A primeira tarefa a executar permanece T01.
