# Regras
- Não inventar cotas, horários, limites ou suporte; null/N/D quando ausentes.
- Não confundir uso web, API paga e CLI; não somar cotas heterogêneas.
- Priorizar mecanismos oficiais e autorizados; web experimental apenas com consentimento, sem contornar controles de acesso. Não extrair cookies automaticamente.
- Nunca registrar segredos, armazenar senhas ou enviar credenciais para terceiros. Usar armazenamento seguro se necessário, respeitando permissões locais.
- Validar respostas externas; subprocessos sem shell; IPC com capacidades mínimas; evitar comandos arbitrários e HTML remoto.
- Testes com fixtures sanitizadas, mocks e relógio injetável. Cobrir falhas, resets, dados ausentes, cache e deduplicação.
- TypeScript strict, oxlint, oxfmt; Rust fmt/clippy; CI com testes. Commits pequenos e documentação atualizada.
- Não declarar integração funcional sem teste real autorizado. Não usar chamadas de geração para consultar cotas.
