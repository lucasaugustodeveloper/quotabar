# PRD — QuotaBar
## Objetivo
Monitorar cotas reais das assinaturas de IA, com foco em ferramentas CLI. Executar localmente, sem servidor externo. XFCE é a plataforma inicial; não depender de distribuição Linux ou desktop específico no core.
## Requisitos funcionais
- RF01: exibir logo e percentual por provedor na bandeja; padrão proposto: restante da janela principal.
- RF02: clique abre painel compacto; hover mostra resumo quando suportado; fallback por menu nativo.
- RF03: monitorar Codex CLI, Claude Code e Gemini CLI independentemente.
- RF04: apresentar percentual utilizado, restante, nome/duração da janela e tempo para reset. Exibir períodos diário e semanal quando realmente fornecidos; sessão de 5h não é diária.
- RF05: distinguir modelo, conta, fonte CLI/web e plano quando disponíveis.
- RF06: abas CLI, Web e Geral; não duplicar cotas compartilhadas; integrações web opcionais.
- RF07: atualização automática a cada 5 min (configurável), manual e ao abrir se cache vencido; contagem regressiva local a cada segundo.
- RF08: exibir estados conectado, desconectado, expirado, indisponível, erro e dados desatualizados.
- RF09: permitir habilitar provedores e alternar percentual usado/restante e modo compacto/detalhado.
## Não funcionais
Baixo consumo de recursos, credenciais protegidas, sem chamadas de inferência para medir uso, isolamento de falhas por provedor, compatibilidade testável e acessibilidade.
## Escopo posterior
Notificações 75/90/100% de consumo e reset, autostart, temas Moon/Dawn, histórico SQLite, múltiplas contas, novos provedores, Windows/macOS. Web após MVP CLI.
## Aceitação MVP
No XFCE, três provedores podem ser configurados; dados reais disponíveis aparecem com fonte e horário; ausência não vira zero; falha não apaga último resultado válido; nenhuma credencial aparece em logs; painel acessível via clique ou menu.
