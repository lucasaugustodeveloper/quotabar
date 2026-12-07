# T12 — Recursos opcionais e distribuição Linux

## Alertas e preferências

Em **Configurações**, escolha Rosé Pine Moon ou Dawn, ative alertas do Codex e, se desejar, o início com a sessão. Alertas ficam desligados por padrão. Use **Testar notificação** para verificar se a sessão aceita avisos. O autostart é aplicado imediatamente; as demais preferências são aplicadas em **Salvar**. Com uma leitura já acima de um limite ao iniciar o app, não há aviso retroativo.

## Pacotes

Na raiz do projeto, com as dependências do [README](../README.md):

```sh
pnpm install --frozen-lockfile
pnpm --filter @quotabar/desktop tauri build
```

Os artefatos x86_64 ficam em `target/release/bundle/appimage/` e `target/release/bundle/deb/`. O DEB integra um atalho e ícone de aplicativo. A receita AUR de desenvolvimento está em [`packaging/aur/PKGBUILD`](../packaging/aur/PKGBUILD). Antes de publicar `quotabar-git`, enviar esta revisão ao repositório remoto, atualizar `pkgver` e gerar `.SRCINFO` com `makepkg --printsrcinfo`. A receita instala um binário compilado do código-fonte; não publica nem instala automaticamente no sistema do usuário.

## Validação em 2026-12-07

- 28 testes Rust e 12 testes TypeScript passaram; typecheck, lint, formatação e Clippy passaram.
- Tauri gerou `QuotaBar_0.1.0_amd64.AppImage` (106,70 MiB) e `QuotaBar_0.1.0_amd64.deb` (6,04 MiB). A estrutura do DEB contém binário, atalho, ícone e licença em `/usr/share/doc/quota-bar/copyright`. O DEB não foi instalado neste host Manjaro.
- No XFCE/X11, o AppImage iniciou e abriu a janela pelo ícone. Moon permanece como padrão; Dawn renderizou no painel com configuração temporária e sem coleta de cotas. A preferência de alertas foi salva e relida do arquivo temporário.
- O autostart foi ativado e desativado pela interface. A entrada criada pelo AppImage apontou para o arquivo AppImage, e foi removida no fim do teste. O botão **Testar notificação** foi acionado sem erro no app; a aparição visual do aviso não foi registrada.
- `bash -n` e `makepkg --printsrcinfo` validaram a receita AUR. `makepkg --verifysource --nodeps` clonou e validou a origem GitHub. Para testar esta revisão ainda não enviada ao remoto, uma cópia temporária do workspace foi usada com `makepkg --noextract --nodeps --force --noconfirm --nosign`.
- **Falha encontrada em 2026-12-07:** a primeira receita compilava com `cargo build --release` sem `tauri/custom-protocol`. O build e os testes passavam, mas o executável abria uma página branca com `Could not connect to localhost: Connection refused`, pois tentava usar `devUrl` (`localhost:5173`). O aviso de referência ao caminho temporário vinha desse modo de desenvolvimento.
- **Correção verificada:** `build()` e `check()` agora usam `--features tauri/custom-protocol`. O `makepkg` completo passou novamente no Manjaro: 12 testes TypeScript, 28 testes Rust e pacote `quotabar-git-0.1.0.r14.g4c6d62f-2-x86_64.pkg.tar.zst` com binário, atalho, ícone e licença. Extraí esse arquivo e confirmei visualmente o painel Dawn aberto pelo ícone da bandeja no XFCE, sem servidor Vite. O aviso de caminho temporário não apareceu no novo build.
- `--nodeps` pulou a conferência de dependências pelo pacman porque o host usa ferramentas instaladas fora do gerenciador de pacotes. Ainda faltam build em Arch puro e publicação no AUR.
- Somente XFCE está instalado neste host (`/usr/share/xsessions/xfce.desktop`). Testes de bandeja, notificação e autostart em GNOME, KDE e Cinnamon continuam pendentes de ambientes próprios.
