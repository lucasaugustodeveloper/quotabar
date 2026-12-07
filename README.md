# QuotaBar
Monitor local de cotas de IA para a bandeja do sistema. Linux/XFCE primeiro, arquitetura portátil. CLI primeiro (Codex, Claude Code, Gemini CLI); web opcional.

## Estado
T01 concluída com lacunas de fonte documentadas; Fase 1 em implementação, limitada ao Codex. O workspace contém um app Tauri mínimo, um core Rust independente e contratos TypeScript/Rust testados com fixtures de exemplo. A coleta e a bandeja ainda não estão conectadas; consulte [docs/TASKS.md](docs/TASKS.md) e [docs/T01-SPIKE.md](docs/T01-SPIKE.md).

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
