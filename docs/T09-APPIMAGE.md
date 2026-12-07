# T09 — Teste integrado e AppImage

## Pré-requisitos

- Linux x86_64 com as dependências de compilação do Tauri 2 (GTK 3, WebKit2GTK 4.1 e Ayatana AppIndicator), Rust/Cargo, Node.js e pnpm 11.
- Acesso à rede durante o primeiro empacotamento: o `appimagetool` baixa o runtime do AppImage. A compilação do binário, por si só, não confirma que o pacote foi criado.
- Para reproduzir o teste visual, uma sessão XFCE/X11 com painel e plugin de bandeja. A coleta de cotas requer Codex CLI instalado e uma sessão local já autorizada; sem isso, o estado esperado é indisponível ou erro, nunca zero inventado.

## Gerar o pacote

Na raiz do repositório:

```sh
pnpm install --frozen-lockfile
pnpm --filter @quotabar/desktop tauri build
```

O arquivo gerado é `target/release/bundle/appimage/QuotaBar_0.1.0_amd64.AppImage`. Execute-o na sessão gráfica:

```sh
./target/release/bundle/appimage/QuotaBar_0.1.0_amd64.AppImage
```

O nome incorpora versão e arquitetura, portanto pode mudar. O AppImage não demonstra compatibilidade com todas as distribuições ou ambientes gráficos.

## Smoke test XFCE/X11

1. Inicie o AppImage e confirme que o ícone QuotaBar aparece na bandeja.
2. Abra a janela pelo ícone ou pela ação `Abrir QuotaBar` do menu. Confira que o painel renderiza e apresenta estado e fonte dos provedores. Claude e Gemini devem aparecer sem cotas enquanto não houver adapters.
3. Confira o resumo Codex no menu, a alternância usado/restante e a contagem regressiva local. Sem coleta válida, os valores devem permanecer N/D.
4. Abra as configurações, altere uma preferência, salve e reinicie o app para conferir persistência. Restaure a preferência anterior ao terminar. Acione `Atualizar agora` e confira o horário/estado da atualização.
5. Feche a janela e confirme que ela some enquanto o ícone permanece na bandeja. Reabra pelo ícone e encerre pelo menu `Sair`.

Não copie para relatórios os valores de cota, identificadores de conta, arquivos de autenticação ou saída bruta do provedor.

## Validação em 2026-12-07

- `cargo test --workspace --locked`: 25 testes passaram, incluindo o fluxo normalização → scheduler/cache → resumo do tray → snapshot serializado, e a preservação do último sucesso após falha.
- `pnpm test`: 11 testes passaram. `pnpm typecheck`, `pnpm lint`, `pnpm format:check`, `pnpm build`, `cargo fmt --all -- --check` e `cargo clippy --workspace --all-targets --locked -- -D warnings` passaram.
- `pnpm --filter @quotabar/desktop tauri build` gerou o AppImage de 105,81 MiB. No sandbox sem rede, a etapa `linuxdeploy` falhou ao baixar o runtime; com acesso à rede, concluiu.
- O AppImage recém-gerado iniciou no XFCE/X11 do host. O item `quotabar` apareceu no `StatusNotifierWatcher`; sua ativação abriu a janela, que renderizou dados Codex disponíveis e estados indisponíveis para Claude e Gemini. O pedido de fechar ocultou a janela e manteve o item da bandeja registrado.
- A alternância usado/restante mudou os rótulos e as barras. `Atualizar agora` reiniciou o horário de atualização exibido. O modo compacto foi salvo, permaneceu ativo após reiniciar o AppImage e foi restaurado ao valor inicial. A ação `Sair` do menu encerrou o processo.
