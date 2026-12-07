# Design
Tema inicial Rosé Pine: base #191724, surface #1f1d2e, overlay #26233a, muted #6e6a86, subtle #908caa, text #e0def4, love #eb6f92, gold #f6c177, rose #ebbcba, pine #31748f, foam #9ccfd8, iris #c4a7e7.
## Bandeja
Indicador Codex transparente, sem borda ou fundo: três barras em gradiente e percentuais restantes das janelas primária (S) e secundária (W), conforme a referência visual ajustada pelo usuário. S/W identificam as posições na arte, sem confirmar períodos de sessão ou semana. No início e quando algum valor faltar, mostrar N/D. O estado de cache antigo permanece no menu e no tooltip. O host pode reduzir a arte à altura da bandeja, então menu e popup continuam acessíveis para leitura detalhada. Não pressupor largura livre nem rotular as janelas como períodos confirmados sem duração fornecida pela fonte.
## Popup
Cabeçalho QuotaBar, configurações, abas CLI/Web/Geral, seletor usado/restante. Cards por provedor com logo, nome, plano opcional, status, barras por janela, percentual usado e restante, reset relativo e absoluto, fonte, atualização e botão atualizar. Cota compartilhada identificada sem duplicação. Tooltip resumido quando suportado. Janela compacta adaptada à área disponível, navegação por teclado, sem depender exclusivamente de cores.
## Estados
Loading inicial, sucesso, parcial, indisponível, autenticação expirada, erro, cache antigo. Dados simulados somente em fixtures claramente marcadas. Temas Moon e Dawn selecionáveis nas configurações; Moon é o padrão.
