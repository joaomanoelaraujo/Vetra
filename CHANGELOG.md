# CHANGELOG.md

Formato livre por enquanto (sem versões publicadas ainda). Entradas em ordem
cronológica inversa.

## 2026-11-24 — Flyout removido, ilustração do mouse, legibilidade do ícone de bandeja checada

- **Flyout removido (Fase 5):** relatado como pouco confiável na prática e nunca
  confirmado visualmente mesmo antes da remoção; clique esquerdo no ícone agora chama o
  mesmo `show_main_window` do item "Abrir Vetra" do menu — sem janela/código próprio
  para manter. `FlyoutApp.tsx`, a janela `flyout` e o comando `show_main_window` (o do
  frontend, distinto da função interna de mesmo nome em `tray.rs`) foram removidos.
- **Correção de protocolo (Fase 7):** o byte de motion-sync/ripple no relatório de DPI
  estava zerado por suposição ("recurso não suportado"); o exemplo documentado de
  relatório padrão (usado pelo próprio teste
  `protocol::tests::dpi_checksum_matches_documented_default_report`) tem esse byte em
  `0x01`, não `0x00` — ajustado para bater com o valor documentado, não um valor
  inventado. Relatado como sintoma: sensor "lento" em qualquer DPI após escrita pelo
  app.
- **Ilustração do mouse na Visão Geral:** `components/device/MousePreview.tsx`, SVG
  line-art (não uma foto do produto), com o indicador de DPI colorido pelo nível de
  bateria e um selo de raio quando carregando.
- **Legibilidade do ícone de bandeja a 16px, checada sem depender de captura de tela do
  desktop:** novo teste de diagnóstico (`tray::tests::dump_icon_previews_for_manual_inspection`,
  `#[ignore]`) renderiza `render_tray_icon` a 32px e a um downscale de 16px para seis
  cenários. 1-2 dígitos continuam legíveis; 3 dígitos (100%) colapsam numa mancha
  (esperado); dois achados novos: o selo de carregamento e o glifo de mouse
  (desconectado/sem leitura) perdem definição nesse tamanho — ver TESTING.md.

## 2026-11-24 — Instalador validado, automação testada contra hardware real

- **Instalador (Fase 12):** `npm run tauri build` gerou MSI e NSIS; o NSIS foi
  instalado (silencioso, por usuário, sem admin), rodou fora do ambiente de
  desenvolvimento reconhecendo o mouse real, e desinstalou sem deixar rastro —
  validado de ponta a ponta, não só configuração inspecionada.
- **Automação por app testada contra hardware real (Fase 9):** dois perfis reais
  vinculados a `notepad.exe`/`mspaint.exe`, alternância de foco real via Win32 (com o
  truque do Alt para contornar a proteção anti-roubo-de-foco do Windows). A primeira
  troca de DPI teve ACK real do dispositivo; uma segunda, momentos depois, não recebeu
  resposta — achado real, documentado em HARDWARE.md sem causa raiz confirmada (não é
  um bug óbvio: o tratamento de erro já fez o esperado).
- **Fechar para a bandeja validado sem clique manual:** `WM_CLOSE` enviado direto ao
  HWND nativo via Win32 confirmou que o processo sobrevive e a janela esconde.
- Benchmark de CPU/RAM idle: ~29MB, <1% CPU.

## 2026-11-24 — Auditoria visual (Fase 7)

Revisão de código de todas as páginas (sem captura de tela — nenhuma ferramenta de
automação de GUI disponível nesta sessão), achou e corrigiu 4 problemas reais: dados
obsoletos hardcoded no flyout (autonomia/DPI), limites de bateria hardcoded na página
Energia ignorando a configuração do usuário, um switch "Iniciar minimizado" que não
fazia nada quando clicado (virou funcionalidade real), e um buraco de navegação por
teclado na paleta de comandos (Tab perdia o destaque visual do item selecionado).

## 2026-11-24 — Raw Input nativo para estatísticas, correção de fechar-para-bandeja

- **Raw Input (Fase 10):** `raw_input.rs`, camada nativa Windows (não um hook global
  `SetWindowsHookEx`) que conta cliques/scroll/movimento do Attack Shark X11
  especificamente (filtro por VID/PID via `GetRawInputDeviceInfoW`), system-wide,
  mesmo com a janela principal fechada. Nunca registra a página de uso do teclado —
  não existe caminho de código que veja uma tecla. Opt-in, desligado por padrão.
  Integrado em Diagnóstico (taxa observada) e Estatísticas (nova seção "Contagem do
  sistema", ao lado da contagem local no WebView já existente, não a substituindo).
- **Correção importante:** fechar a janela principal (botão "X" da barra de título
  customizada) estava derrubando o processo inteiro, matando a thread de
  monitoramento em background — direto contra o que o projeto sempre disse que fazia.
  Agora só esconde a janela; "Sair" no menu da bandeja é o único jeito de encerrar.
- 5 novos testes (decodificação pura de flags de botão/scroll do Raw Input), suíte em
  37.

## 2026-11-24 — Ícone de bandeja com dígitos, widget flutuante, auditoria de consolidação

Início de uma auditoria pedida explicitamente para não deixar fases marcadas como
"concluídas" com lacunas reais. Primeira entrega: bandeja do sistema.

- **Ícone de bandeja (Fase 5):** reescrito para desenhar a porcentagem de bateria como
  dígitos no próprio bitmap (fonte bitmap 5x7, halo escuro para contraste claro/escuro)
  em vez de só no tooltip — o pedido original era "quero a porcentagem sempre visível
  sem passar o mouse". Cor por faixa usa os limites configuráveis do usuário. Ocultação
  automática durante tela cheia exclusiva (`SHQueryUserNotificationState`).
- **Limitação documentada, não escondida:** Windows não dá a apps de terceiros um slot
  de texto sempre visível ao lado do ícone (isso é exclusivo dos ícones nativos do
  sistema) — ver ROADMAP.md e SettingsPage para a explicação dada ao usuário.
- **Widget flutuante experimental (`widget.rs`, `WidgetApp.tsx`):** alternativa opt-in
  independente da bandeja, posição automática (canto inferior direito do monitor
  principal) ou manual, sem persistência de posição arrastada nesta versão.
- **Recuperação após reinício do Explorer:** confirmado, lendo o código-fonte da
  dependência `tray-icon`, que já é tratada pela própria crate — nada a implementar.
- 4 novos testes (`tray::tests`), suíte em 32.

## 2026-11-24 — Bateria persistente, DPI ligado e validado, diagnóstico/estatísticas

- **Bateria (Fase 4):** histórico local (`battery_history.rs`, JSON em
  `app_data_dir()`), consumo médio e autonomia estimada a partir de uma janela de
  descarga recente, registro de última carga completa, limites de notificação
  (fraca/crítica) agora configuráveis pelo usuário (Configurações → Bateria,
  `settings.rs`) em vez de fixos em 20%/10%. Sparkline de histórico na página Energia.
- **DPI (Fase 7):** `AttackSharkX11Driver::set_dpi_stage` implementado e ligado à UI
  (Desempenho) e à Visão geral; validado contra hardware real por cabo (800 DPI, ACK de
  sucesso do Report ID `0x04`) — ver HARDWARE.md. Só um estágio ativo por vez nesta
  versão.
- **Diagnóstico e Estatísticas (Fase 10):** laboratório de teste de cliques/scroll/taxa
  de eventos observada (Diagnóstico); contadores opcionais de uso — cliques, scroll,
  distância, tempo ativo — persistidos localmente, desativados por padrão
  (Estatísticas). Ambos no nível do WebView, não do protocolo HID nem de um hook global
  do Windows — ver TESTING.md para a limitação por extenso.
- **Testes:** suíte cresceu de 11 para 23 testes automatizados. Descoberta de
  toolchain: o binário de `cargo test --lib` em modo debug trava com
  `STATUS_ENTRYPOINT_NOT_FOUND` neste ambiente GNU/MinGW assim que a lib cresce o
  suficiente; `--release` contorna — ver ARCHITECTURE.md e TESTING.md.
- **Segurança (Fase 11):** validação de entrada nos comandos novos (limites de bateria,
  estágio de DPI); SECURITY.md atualizado.
- **Distribuição (Fase 12):** configuração de bundle do Tauri (`tauri.conf.json`)
  inspecionada e confirmada correta; `npm run tauri build` ainda não executado nesta
  sessão.
- **Perfis e automação (Fase 9):** perfis locais (`profiles.rs`) agrupando DPI/polling
  rate, com CRUD completo na página Perfis e aplicação com um clique reusando os
  comandos de escrita já validados. Alternância automática por aplicativo em primeiro
  plano (página Automações), desligada por padrão — detecção via Win32
  (`automation.rs`, nova dependência `windows-sys`, só leitura, sem elevação). Suíte de
  testes foi de 23 para 28.

## 2026-11-23 — Comunicação HID real com o Attack Shark X11

Marco: primeira leitura e primeira escrita confirmadas contra um Attack Shark X11 real
(Device ID `0x55` observado), não apenas contra documentação — ver HARDWARE.md para
bytes brutos e discussão completa.

- `hid_probe` (novo exemplo Rust): identificou as coleções HID reais do receptor
  2.4GHz conectado; Events (`usage_page 0x000A`) e Commands (`0x000B`) bateram
  exatamente com o documentado pela fonte.
- `AttackSharkX11Driver` passou a abrir essas coleções de verdade, ler a interface
  Events continuamente em uma thread de fundo, e escrever na Commands sob demanda.
- `DeviceIdentity` (novo): leitura/escrita só são liberadas depois que um evento real
  confirma o Device ID esperado — necessário porque o PID do receptor 2.4GHz é
  compartilhado por vários modelos da família, não só o X11.
- `DeviceManager::scan_and_maintain`: thread de monitoramento em segundo plano,
  independente da renderização da UI, que conecta automaticamente a um dispositivo
  reconhecido e detecta quando a conexão cai.
- Leitura de bateria ao vivo (Visão geral, Energia, status na sidebar) e escrita de
  polling rate com confirmação por ACK do firmware (Desempenho) — ambos testados
  contra o hardware real, com o driver oficial da Attack Shark fechado para evitar
  disputa de escrita entre os dois softwares.
- 6 novos testes automatizados para `protocol::encode_dpi`/checksums (11 no total).
- Descoberta: o driver oficial "Attack Shark Driver" estava rodando em segundo plano
  nesta máquina e se comunicando com o mouse — relevante para comparação futura e para
  entender por que eventos inesperados (`CommandAck` para comandos não enviados por
  nós) apareciam nos logs antes de ele ser fechado.
- Anomalia registrada (não bloqueante, não reproduzida): uma leitura momentânea de
  "polling rate = 1000Hz" apareceu antes de qualquer escrita intencional nesta sessão;
  um processo reiniciado do zero não reproduziu o comportamento — ver HARDWARE.md.

## 2026-11-23 — Início do projeto

- Pesquisa técnica do protocolo HID do Attack Shark X11 (fontes verificadas, licenças
  conferidas) — ver HARDWARE.md.
- Scaffold Tauri 2 + React + TypeScript + Vite + Tailwind v4.
- Design system inicial (tokens de cor/tipografia/espaçamento, temas claro/escuro/
  automático) — ver DESIGN.md.
- Shell da aplicação: janela customizada (sem moldura nativa, controles próprios),
  sidebar com as seções do briefing, roteamento, paleta de comandos (Ctrl+K).
- Backend Rust: abstração de dispositivo por capabilities (`device::DeviceCapabilities`,
  `DeviceDriver`, `DeviceManager`), transporte HID genérico via `hidapi`, e o primeiro
  driver (`drivers::attack_shark_x11`) com parser de eventos testado e construtores de
  comando para DPI/polling rate — ainda não ligados a uma conexão HID viva.
- Página de Diagnóstico com enumeração HID real (testada contra hardware desta máquina).
- Correção durante o desenvolvimento: o tipo de conexão (USB vs. receptor 2.4GHz) estava
  sendo sempre reportado como USB na enumeração; corrigido para refletir o
  `KnownDevice` reconhecido.
