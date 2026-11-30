# Provedores
As fontes abaixo são candidatas discutidas, não verificadas no ambiente do usuário. Confirmar documentação e versões antes de codificar.
| Fonte | Estratégia | Limites esperados (não garantidos) |
|---|---|---|
| Codex CLI | RPC/autenticação existente; CodexBar adapter candidato | sessão e semanal, reset |
| Claude Code | mecanismo autorizado CLI/OAuth; CodexBar candidato | sessão (frequentemente 5h), semanal, eventualmente modelo |
| Gemini CLI | consulta autorizada de cotas por modelo; CodexBar candidato | diária ou outra janela; semanal não garantida |
| ChatGPT Web | investigar fonte oficial/autorizada | desconhecido; não equivale ao Codex |
| Claude Web | investigar fonte autorizada e compartilhamento com CLI | não duplicar se comprovadamente compartilhada |
| Gemini Web | investigar fonte oficial/autorizada | desconhecido; não equivale ao CLI |
## Spike inicial
Consultar https://github.com/steipete/CodexBar e releases; confirmar suporte Linux e sintaxe via `codexbar --help` e `codexbar usage --help`. Com sessão já autenticada, validar comandos candidatos `codexbar usage --provider codex --format json` (idem claude e gemini). Não presumir sintaxe nem disponibilidade. Sanitizar fixtures antes de salvar. Registrar versão, campos, unidade, timestamps, erros e escopo da conta. Se indisponível, pesquisar alternativas autorizadas por provedor; não inventar endpoints.
