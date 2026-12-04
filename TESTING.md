# TESTING.md

Este projeto distingue três categorias, e cada afirmação de "funciona" neste repositório
deve dizer qual delas se aplica:

1. **Teste automatizado** — roda sem hardware, verifica lógica pura (parsing, checksum,
   encoding). Prova que o código faz o que o teste descreve; não prova que o protocolo
   real do dispositivo é esse.
2. **Simulação** — exercita um caminho de código com dados forjados (ex.: um relatório
   HID construído à mão), sem um dispositivo real por trás. Útil para UI e para lógica
   de mais alto nível, mas carrega o mesmo limite do item acima.
3. **Teste em hardware real** — rodou contra um Attack Shark X11 (ou dispositivo
   compatível) de verdade, conectado. É a única categoria que valida o protocolo em si.

## O que existe hoje

### Automatizado (Rust)

`cd src-tauri && cargo test --lib --release` — 48 testes (ver nota sobre `--release`
logo abaixo):

- `drivers::attack_shark_x11::events::tests` (5): parser de eventos
  (bateria/carregamento, confirmação de comando, troca de perfil, e um caso de Device ID
  não reconhecido) contra os exemplos hexadecimais publicados na documentação de origem.
- `drivers::attack_shark_x11::protocol::tests` (6): `encode_dpi` contra os valores
  padrão de fábrica documentados (800/1600/2400/3200/5000 DPI), limites da tabela,
  rejeição de valores fora de faixa/passo, round-trip de polling rate, e — o teste mais
  importante da lista — `dpi_checksum` contra o payload de 47 bytes do relatório padrão
  documentado em `dpi-protocol.md`, confirmando byte a byte que a transcrição da tabela
  `DPI_TABLE` neste repositório bate com a fonte.
- `settings::tests` (4): limites de bateria padrão, rejeição de limites fora de
  `1..=99`, rejeição de limite crítico maior ou igual ao limite de bateria fraca,
  aceitação de limites válidos.
- `battery_history::tests` (8): nenhuma estimativa de autonomia sem histórico ou com
  uma única amostra, cálculo de taxa de descarga e autonomia a partir de uma janela
  limpa de descarga, uma amostra "carregando" interrompendo a janela usada na
  estimativa, nenhuma estimativa enquanto carregando, atualização do timestamp de
  última carga completa a cada observação ≥99%, deduplicação de amostras e o limite de
  retenção (`MAX_SAMPLES`).
- `profiles::tests` (5): rejeição de nome vazio, rejeição de DPI/polling rate fora dos
  valores válidos, CRUD completo (criar/listar/editar/excluir), busca case-insensitive
  por executável vinculado, e falha ao editar um perfil inexistente.
- `tray::tests` (4), `raw_input::tests` (5): ver suas respectivas seções abaixo.
- `persist::tests` (4): round-trip de escrita atômica, fallback para o padrão com
  arquivo ausente, fallback para o padrão com JSON corrompido, e que a escrita atômica
  nunca deixa um `.tmp` para trás nem um arquivo parcialmente escrito.
- `attack_shark_x11::tests` (4, no `mod.rs`): um `CommandAck` confirma identidade e
  registra a si mesmo; um ACK "estranho" (report ID diferente) sobrescreve
  `last_ack` com ele mesmo em vez de ser ignorado silenciosamente (é assim que
  `send_and_await_ack` nunca confunde o ACK de outro comando com o seu — ver
  SECURITY.md); um relatório não reconhecido só rebaixa a identidade enquanto ela
  ainda não foi confirmada; nunca rebaixa uma identidade já confirmada.
- **Fuzzing offline** (Fase 11, `events::tests::parse_event_never_panics_on_random_bytes`,
  `protocol::tests::encoders_never_panic_on_arbitrary_input`): 20.000 entradas aleatórias
  cada (PRNG determinístico, semente fixa — sem dependência de fuzzing externa, sem
  tocar hardware), verificando só "nunca entra em pânico". Pegou um erro real no próprio
  teste (expectativa errada sobre o retorno de `parse_event` para relatórios vazios)
  durante o desenvolvimento desta sessão — o parser em si já estava correto.

**Não** coberto: os construtores de relatório completos (`build_dpi_report`,
`build_polling_rate_report`) contra o exemplo de 52 bytes documentado — os testes acima
validam as peças (checksum, encode_dpi) isoladamente, não a montagem final byte a byte
(essa montagem final, porém, **foi** validada contra hardware real — ver HARDWARE.md).

#### Por que `--release` e não só `cargo test --lib`

Neste ambiente (toolchain MinGW/GNU, ver ARCHITECTURE.md "Ambiente de build no
Windows"), o binário de teste em modo debug falha ao iniciar com
`STATUS_ENTRYPOINT_NOT_FOUND` assim que código suficiente é compilado nele — confirmado
por bissecção nesta sessão: o problema não existia com 15 testes (eventos + protocolo +
`settings`), apareceu ao adicionar o módulo `battery_history` (aritmética de ponto
flutuante), é determinístico (reproduzido em um `CARGO_TARGET_DIR` totalmente limpo, não
é cache corrompido), afeta igualmente um `example` novo que dependa da lib (`dpi_probe`
original, descartado por isso — ver seu comentário de módulo), mas **não** afeta o
binário real do app (`vetra.exe`, testado abrindo-o diretamente) nem `hid_probe.rs` (que
não depende de `vetra_lib`). Tudo aponta para uma interação entre o bug de merge de
manifesto do `windres`/binutils já documentado em ARCHITECTURE.md e a compilação em modo
debug especificamente para binários secundários (testes, exemplos) que linkam a lib —
não um bug de lógica: `cargo test --lib --release` roda os mesmos testes (hoje 48) e
passa limpo. Se outra máquina tiver o toolchain MSVC (ver ARCHITECTURE.md), isso
provavelmente não se aplica — vale checar `cargo test --lib` simples lá primeiro.

### Automatizado (frontend)

Type-check via `npm run build` (tsc + vite build). Nenhum teste Vitest foi escrito
ainda, apesar de estar na stack planejada — as páginas atuais são majoritariamente
apresentação de estado vindo do backend, então o maior risco ainda está do lado Rust.

### Hardware real

Confirmado contra um Attack Shark X11 real (Device ID `0x55` observado) conectado a
esta máquina de desenvolvimento — detalhes completos, bytes brutos e discussão em
HARDWARE.md ("Estado real observado nesta máquina"):

- **Enumeração HID** — `hid::HidTransport::enumerate` / comando `list_hid_devices`.
- **Identificação de interfaces** — `examples/hid_probe.rs` confirmou que as
  coleções Windows mapeiam exatamente para o documentado: Events em `usage_page
  0x000A`, Commands em `0x000B`.
- **Leitura de bateria ao vivo** — relatórios `03 55 40 01 <pct>` recebidos
  repetidamente pela thread de fundo e decodificados corretamente.
- **Escrita de polling rate com confirmação** — comando `06 09 01 02 fd 00 00 00 00`
  (500Hz) enviado pela coleção Commands; dispositivo respondeu com ACK de sucesso
  (`03 55 50 00 06`) pela coleção Events; UI atualizada em menos de 1 segundo.
- **Escrita de DPI com confirmação** — relatório de 52 bytes para 800 DPI (estágio
  único) enviado pela coleção Commands; dispositivo respondeu com ACK de sucesso
  (`03 55 50 00 04`) pela coleção Events — ver HARDWARE.md para os bytes completos.
  Validado via `examples/dpi_probe.rs`, não pela UI do app diretamente nesta sessão.

**Não** testado contra hardware real ainda: qualquer leitura via o protocolo de
autorização `0xA0`, reconexão após desconexão física real (só a detecção de erro de
leitura foi exercida indiretamente), e comportamento quando um sibling não-X11 da
família está conectado (a lógica de `DeviceIdentity::Mismatch` existe mas nunca viu um
dispositivo real que a acione).

### Persistência local (histórico de bateria, limites configuráveis)

Persistência local (`battery_history.rs`, `settings.rs`) é testada automaticamente
(lógica de amostragem, dedução de janela de descarga, limites) e foi exercida de forma
indireta contra dados reais: o app rodou conectado ao X11 real o suficiente para gravar
amostras de bateria de verdade em `battery-history.json` (ver caminho via
`tauri::path().app_data_dir()`) — mas **não** o suficiente para observar uma janela de
descarga real (a bateria ficou a maior parte do tempo entre 70-100%, frequentemente
carregando), então a UI de autonomia estimada ainda não foi vista preenchida com um
valor real, só testada com dados sintéticos nos testes automatizados.

### Integração com o Windows (ícone de bandeja, widget, notificações)

`tray::setup_tray` roda durante `setup()` sem retornar erro, e o app inicializa
normalmente com ele — evidência indireta de que o ícone foi registrado (uma falha ali
propagaria via `?`). Testes automatizados novos (`tray::tests`, 4) cobrem: renderização
sem pânico em toda a faixa 0-255%, que uma leitura conectada desenha dígitos, que
desconectado desenha o glifo dimmed em vez de dígitos, e que a cor dos dígitos respeita
os limites configurados pelo usuário — mas **nenhum teste automatizado olha os pixels
resultantes** (seria frágil acoplar testes à arte exata); isso só a visão humana
resolve.

**Legibilidade a 16px — checado nesta sessão, sem precisar de captura de tela do
desktop real:** `render_tray_icon` é uma função pura (`TrayVisual -> Image`), então o
teste `tray::tests::dump_icon_previews_for_manual_inspection` (`#[ignore]`, rodar com
`cargo test --release tray::tests::dump_icon_previews -- --ignored`) gera o ícone a
32px nativo e um downscale a 16px (filtro Triangle/bilinear, aproximando o que o
Windows faz) para seis cenários, salvos em `target/tray-icon-preview/`. Resultado,
olhando os `_16.png`:
- **1-2 dígitos (8%, 15%, 74%) continuam legíveis a 16px** — confirma a expectativa.
- **3 dígitos (100%) colapsam numa mancha ilegível a 16px** — confirma o pior caso já
  suspeitado, agora visto de fato, não só inferido.
- **Achado novo, não suspeitado antes:** o selo de raio (carregando) praticamente
  desaparece a 16px quando sobreposto a dois dígitos (`connected_15pct_low_charging`) —
  o contraste que funciona a 32px não sobrevive ao downscale. Vale considerar mover o
  selo para não competir com os dígitos, ou aceitar que o tooltip (que já mostra
  "carregando") é quem carrega essa informação na prática.
- **Achado novo:** o glifo de mouse (estado sem leitura ainda / desconectado) também
  perde definição a 16px — vira um contorno fraco, não claramente reconhecível como um
  mouse. Reduz a utilidade do glifo exatamente no caso em que ele deveria comunicar
  "aguardando" ou "desconectado".

**Ainda não confirmado (não dá para checar sem o ambiente real):**
- Cor dos dígitos (verde/âmbar/vermelho) contra o fundo real da bandeja em tema claro e
  escuro do Windows (o halo escuro foi projetado para isso; a aproximação acima usa um
  fundo escuro sintético, não a bandeja de verdade).
- Ocultação automática durante um jogo em tela cheia de verdade (a chamada
  `SHQueryUserNotificationState` está implementada e não lança erro em build, mas
  nunca rodou com um jogo real em primeiro plano).
- Comportamento com múltiplos monitores (o posicionamento do widget usa o monitor
  atual do cursor/janela principal; nunca testado com um monitor secundário).
- Recuperação após `explorer.exe` reiniciar: a tentativa anterior de resolver isso com
  código próprio foi descartada depois de confirmar, lendo o código-fonte da
  dependência `tray-icon` 0.25.1, que ela já trata `WM_TASKBARCREATED` sozinha — mas
  isso nunca foi observado ao vivo (reiniciar o Explorer de propósito para testar não
  foi feito, por ser um processo de outro software que este projeto evita encerrar).
- Widget flutuante (`widget.rs`): nunca visto renderizado; a posição automática usa o
  monitor principal, calculada mas não comparada visualmente contra o canto real da
  bandeja.

O flyout de clique esquerdo foi removido nesta sessão (relatado como pouco confiável e
nunca confirmado visualmente — ver ROADMAP.md Fase 5); clique esquerdo agora chama o
mesmo `show_main_window` já usado pelo item "Abrir Vetra" do menu, não um caminho de
código novo. As notificações nativas de bateria baixa/crítica/completa seguem com o
mesmo status de antes: código revisado, não visto rodando.

### Perfis e automação

`profiles.rs` tem cobertura automatizada completa para CRUD/validação (ver acima).
**Testado de ponta a ponta contra o sistema real nesta sessão:** com dois perfis de
teste vinculados a `notepad.exe`/`mspaint.exe` e automação ativada, o foreground foi
alternado de verdade entre as duas janelas (via `SetForegroundWindow` + o truque de
tecla Alt para contornar a proteção anti-roubo-de-foco do Windows — uma chamada direta
sem isso é silenciosamente ignorada, o que também vale saber para qualquer automação de
teste futura). Resultado:
- Detecção do executável em primeiro plano: funcionou corretamente nas duas direções.
- Aplicação do perfil ao detectar `notepad.exe`: sucesso, com ACK real do dispositivo
  (ver HARDWARE.md).
- Aplicação do perfil ao detectar `mspaint.exe`: a detecção funcionou (log confirma a
  tentativa), mas a escrita de DPI em si não recebeu ACK — ver HARDWARE.md ("Escrita de
  DPI sobre o receptor 2.4GHz") para os detalhes e hipóteses. A automação tratou a
  falha corretamente (log de erro, nada quebrou).

**Ainda não testado:** alternância com um dispositivo conectado por cabo (só o receptor
2.4GHz estava presente nesta rodada), e repetição suficiente para saber se a falha da
segunda escrita é consistente ou esporádica.

### Diagnóstico e estatísticas (laboratório de cliques/scroll, Raw Input, contadores)

Duas camadas distintas, cada uma com seu próprio status:

- O "laboratório de cliques, scroll e taxa de eventos" (Diagnóstico) reage a eventos de
  ponteiro padrão do WebView, não a uma captura USB bruta. A "taxa observada" ali é
  limitada por como o SO/WebView agrupa eventos de ponteiro para renderização — sub-
  reporta taxas acima de ~125-250Hz; serve como checagem relativa, não absoluta.
- **Raw Input nativo (`raw_input.rs`)** — testado automaticamente só na parte pura
  (decodificação de `usButtonFlags`/`usButtonData`, 5 testes), já que o resto depende de
  uma janela de mensagem real do Windows e um dispositivo físico gerando eventos.
  **Não testado contra o sistema real ainda:** registrar o listener de verdade, gerar
  cliques/scroll/movimento com o X11 físico e confirmar que os contadores sobem, que o
  filtro por VID/PID exclui outros mouses conectados, que funciona com a janela
  principal fechada, e que não interfere em jogos (a doc do módulo explica por que
  Raw Input foi escolhido em vez de `SetWindowsHookEx` — menor invasividade — mas isso
  nunca foi medido ao vivo, incluindo impacto real de CPU/latência). Ver Fase 11 para o
  pedido de benchmark pendente.
- Os contadores de Estatísticas no WebView (cliques, scroll, distância, tempo ativo) só
  contam enquanto a janela do Vetra está em primeiro plano — mantidos como conferência
  cruzada do Raw Input, não substituídos por ele.

### Instalador (Fase 12)

`npm run tauri build` executado de ponta a ponta nesta sessão (baixou WiX3 e NSIS na
primeira vez — precisa de rede). Gerou os dois instaladores:
- `Vetra_0.1.0_x64_en-US.msi` (7,98 MiB)
- `Vetra_0.1.0_x64-setup.exe` (2,10 MiB)

Validado com o NSIS (instalação silenciosa, `/S`):
- **Instalação:** por usuário (sem precisar de administrador), em
  `%LOCALAPPDATA%\Vetra`; atalho criado no Menu Iniciar.
- **Inicialização sem ambiente de desenvolvimento:** o `vetra.exe` instalado (fora de
  qualquer pasta do projeto, sem `cargo`/`npm` no caminho) rodou e carregou a interface
  normalmente.
- **Reconhecimento do mouse:** o binário instalado detectou o receptor 2.4GHz conectado
  e leu a bateria ao vivo (97%, não carregando) — mesmo comportamento do build de
  desenvolvimento.
- **Desinstalação:** silenciosa (`/S`) via `uninstall.exe` gerado; confirmado que a
  pasta de instalação, o atalho do Menu Iniciar e a entrada de registro em
  Add/Remove Programs foram todos removidos — nada ficou para trás.

**Não testado:** o instalador MSI (só o NSIS foi exercido), "iniciar minimizado" via
autostart real após reinício do Windows, e qualquer coisa que dependa de assinatura de
código (deliberadamente fora de escopo — ver SECURITY.md).

### Fechar a janela e manter o monitoramento ativo (Fase 5/Fase 11)

Validado nesta sessão sem precisar de um clique manual na barra de título: lançado o
binário de debug, localizado o HWND da janela "Vetra" nativa, e enviado `WM_CLOSE` via
`PostMessage` do Win32 diretamente — o mesmo sinal que qualquer affordance de fechar
(nativa ou o botão customizado da TitleBar) acaba gerando no nível do sistema. Resultado:
o processo continuou rodando (`Get-Process` encontrou o PID normalmente) e
`IsWindowVisible` passou a `False` — confirma que `on_window_event` está de fato
interceptando o fechamento e escondendo a janela em vez de deixar o app encerrar, não só
"parece certo" na leitura do código.

### Benchmark de CPU/RAM

Medido nesta sessão com o binário de release real (`cargo build --release`, LTO +
`codegen-units=1`, com o mesmo Attack Shark X11 conectado e enviando relatórios de
bateria continuamente), janela principal **escondida** (o estado padrão quando
minimizado para a bandeja):

| Métrica | Valor observado (idle, ~40s) |
|---|---|
| RAM (working set) | ~29 MB, estável |
| CPU médio | < 1% (≈0,1s de CPU por 15s de parede) |
| Threads | 23-25 |

Isso cobre o caso de uso mais comum (app rodando em segundo plano, só a thread de
monitoramento de 2s ativa). **Não medido ainda:** consumo com a janela principal
visível e renderizando, com o Raw Input ligado durante uso ativo do mouse, ou com a
automação por aplicativo ativa alternando perfis — todos exigem alguém interagindo de
verdade com a janela, o que esta sessão não automatiza.

## O que falta antes de qualquer PR que mexa no driver do X11

- Um teste de round-trip: construir um relatório completo com `build_dpi_report`, e
  confirmar que os 52 bytes batem exatamente com o exemplo documentado em
  `docs/protocols/dpi-protocol.md` da fonte (hoje só as peças — checksum, encode_dpi —
  são testadas isoladamente, não a montagem final; a montagem final *foi* validada
  manualmente contra hardware real, mas isso não substitui um teste automatizado fixo).
- Validar a escrita de DPI a partir da própria UI do app (Desempenho), não só via
  `examples/dpi_probe.rs` — o teste atual confirma o protocolo, não o caminho
  `commands::set_dpi_stage` → `AttackSharkX11Driver::set_dpi_stage` ponta a ponta contra
  hardware (esse caminho só tem cobertura automatizada com um driver real plugado, que
  os testes de unidade não exercitam).
- Testar fisicamente desconectar/reconectar o dispositivo para validar
  `DeviceManager::scan_and_maintain` e `AttackSharkX11Driver::is_alive` de ponta a
  ponta — hoje só foi revisado por código, não exercido com um desplugue real.
