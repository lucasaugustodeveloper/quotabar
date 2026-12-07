# QuotaBar
Monitor local de cotas de IA para a bandeja do sistema. Linux/XFCE primeiro, arquitetura portátil. CLI primeiro (Codex, Claude Code, Gemini CLI); web opcional.

## Estado
T01–T04 concluídas no escopo Codex. O workspace contém um app Tauri mínimo, um core Rust independente, contratos TypeScript/Rust e um adapter Codex validado em consulta real sanitizada. O adapter ainda não está conectado ao app; scheduler/cache (T05) e bandeja integrada (T06) são as próximas tarefas. Consulte [docs/TASKS.md](docs/TASKS.md), [docs/T01-SPIKE.md](docs/T01-SPIKE.md) e [ADR-003](docs/decisions/ADR-003.md).

## Desenvolvimento local
Requer Rust estável, Cargo, Node.js LTS, pnpm 11 e as [dependências nativas do Tauri 2 no Linux](https://v2.tauri.app/start/prerequisites/). Neste host, GTK 3, WebKit2GTK 4.1 e Ayatana AppIndicator foram encontrados via `pkg-config`. Não instale dependências globais automaticamente.

```sh
pnpm install
pnpm test
pnpm typecheck
pnpm lint
pnpm format:check
pnpm build
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

`pnpm --filter @quotabar/desktop tauri dev` abre o app mínimo. As fixtures em `tests/fixtures` são exemplos sanitizados, não medições reais.

`cargo run -p quotabar-core --example codex_probe --locked` consulta o Codex local e imprime apenas estado e presença de campos, sem valores de cotas ou identidade. Requer uma sessão Codex já autenticada e acesso de escrita aos arquivos locais que o Codex usa.
