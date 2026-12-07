# Arquitetura
## Stack proposta
Tauri 2, Rust, Tokio, Reqwest, Serde, React, TypeScript, Vite, Tailwind CSS, shadcn/ui, Zustand, Zod, pnpm, Cargo Workspace, Biome, Clippy, Vitest, Cargo Test, GitHub Actions. Keyring/Secret Service quando necessário. SQLite somente para histórico futuro. Licença MIT sugerida, a confirmar.
## Fluxo
Tray/popup -> comandos IPC Tauri -> core (scheduler/cache) -> registry -> adapters CLI/web -> fontes externas. Eventos retornam snapshots à UI. Core não importa Tauri. Plataforma isola integração nativa. CodexBar CLI é candidato a adapter inicial, não dependência arquitetural obrigatória.
## Estrutura alvo
apps/desktop/{src,src-tauri}; crates/{core,providers,credentials,platform}; packages/{ui,contracts}; tests; docs. Começar pequeno e extrair módulos conforme necessidade.
## Contrato conceitual
ProviderUsage: provider (codex|claude|gemini), source (cli|web), plan?, account?, status, windows[], updatedAt?, error?. UsageWindow: id, label, period (session|daily|weekly|monthly|custom), durationSeconds?, usedPercent?, remainingPercent?, resetsAt? (ISO 8601 UTC), model?, sharedQuotaId?. Campos desconhecidos são null; timestamps absolutos; percentuais 0–100. Não inferir compartilhamento sem evidência. Cache por conta/fonte; deduplicar apenas identidade de cota confirmada.
## Operação
Consultas em paralelo com timeout, sem sobreposição por fonte, backoff com jitter e respeito a rate limits. Cache último sucesso e estado de erro separados. UI recalcula reset localmente; ao expirar, consultar fonte sem assumir renovação. Subprocessos sem shell, argumentos fixos, saída validada e limite de tamanho.
## Plataforma
XFCE StatusNotifierItem/AppIndicator conforme host. Tauri no Linux pode não suportar clique/hover/texto personalizado em todos os trays: testar ícone dinâmico, menu nativo e janela aberta por ação de menu. Se necessário, adapter de painel XFCE separado e opcional. GNOME depende de suporte a indicadores; KDE/Cinnamon/Waybar a validar. AppImage e DEB gerados localmente; receita AUR preparada e ainda não publicada. Windows/macOS futuros. Não prometer binário universal.
