# QuotaBar
Monitor local de cotas de IA para a bandeja do sistema. Linux/XFCE primeiro, arquitetura portátil. CLI primeiro (Codex, Claude Code, Gemini CLI); web opcional.

## Estado
T01–T09 concluídas no escopo Codex. O workspace contém um app Tauri, um core Rust independente, contratos TypeScript/Rust, um adapter Codex validado em consulta real sanitizada e scheduler/cache testados com coletor e relógio controlados. O scheduler alimenta o menu e a tela Rosé Pine; Claude, Gemini e Web aparecem como indisponíveis até terem integrações próprias. Preferências locais e atualização manual estão disponíveis. O AppImage x86_64 foi iniciado no XFCE/X11; veja o procedimento e os limites do smoke test em [docs/T09-APPIMAGE.md](docs/T09-APPIMAGE.md). Consulte [docs/TASKS.md](docs/TASKS.md), [docs/T01-SPIKE.md](docs/T01-SPIKE.md), [ADR-003](docs/decisions/ADR-003.md), [ADR-004](docs/decisions/ADR-004.md), [ADR-005](docs/decisions/ADR-005.md) e [ADR-006](docs/decisions/ADR-006.md).

T12 está em andamento: alertas opcionais para o Codex, autostart, temas Moon/Dawn e pacotes AppImage/DEB foram implementados; há uma receita AUR local. Testes em outros desktops e publicação no AUR permanecem pendentes. Veja [docs/T12-DISTRIBUTION.md](docs/T12-DISTRIBUTION.md) e [ADR-007](docs/decisions/ADR-007.md). Claude, Gemini e Web continuam sem integração.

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
