# ARCHITECTURE.md

## Visão geral

Tauri 2 (Rust) + React/TypeScript. O backend Rust é organizado por responsabilidade, não
por modelo de dispositivo — adicionar uma marca/modelo nova não deve exigir tocar na UI
nem no gerenciador de dispositivos, só adicionar um driver novo.

```
src-tauri/src/
  device/       abstração central: DeviceInfo, DeviceCapabilities, DeviceState,
                trait DeviceDriver, DeviceManager (enumeração + driver ativo)
  hid/          transporte HID genérico (hidapi), não sabe nada de protocolo
  drivers/      um módulo por modelo suportado; cada um implementa DeviceDriver
    attack_shark_x11/   protocolo, eventos, driver do X11 (ver HARDWARE.md)
  battery_history.rs  histórico local de bateria, autonomia estimada (Fase 4)
  settings.rs   configurações persistidas do usuário (limites de bateria, automação)
  profiles.rs   perfis locais de DPI/polling rate, CRUD (Fase 9)
  automation.rs detecção do app em primeiro plano (Win32), usada pela automação
  tray.rs       ícone de bandeja dinâmico, flyout, menu de contexto (Fase 5)
  commands.rs   comandos Tauri expostos ao frontend
  state.rs      AppState gerenciado pelo Tauri (Mutex por subsistema)
  lib.rs        monta o app, plugins, comandos, thread de monitoramento em background

src/
  components/layout/   TitleBar, Sidebar, DeviceStatus, AppShell
  components/command/  CommandPalette (Ctrl+K)
  components/charts/   BatterySparkline (ver a skill `dataviz` antes de adicionar outro)
  components/ui/       PageHeader, EmptyState, StubPage
  pages/{device,customization,tools,system}/   uma página por item da sidebar
  store/        Zustand: themeStore, motionStore, deviceStore, profilesStore,
                statisticsStore (persistido via localStorage, opt-in)
  lib/          tipos compartilhados com o backend (types.ts) e helpers de janela
  FlyoutApp.tsx janela compacta separada, aberta pelo clique no ícone de bandeja
```

## Por que capabilities, não feature flags por marca

`DeviceCapabilities` é um conjunto de flags booleanas (e algumas numéricas, como
`lighting_zones`) que um driver preenche com o que **confirmou** que o protocolo
suporta — nunca com o que "provavelmente" suporta. A UI lê essas flags e se adapta
(oculta ou desabilita), em vez de ter `if (modelo === "x11")` espalhado pelas páginas.
Isso é o que permite, no papel, adicionar um segundo mouse sem reescrever as páginas —
ainda não testado com um segundo driver real, então tratem isso como a intenção
arquitetural, não como algo validado com dois modelos simultâneos.

## Fronteira HID

`hid::HidTransport` só enumera e abre dispositivos HID brutos via `hidapi`. Ele não sabe
o que é um Report ID 0x04 nem o que fazer com os bytes — isso é inteiramente
responsabilidade de `drivers::attack_shark_x11` (ou de um futuro driver de outro
modelo). Essa separação é o que o item 19 do briefing pede ("não envie comandos HID
desconhecidos") — nenhum comando sai da camada de transporte sem passar primeiro por um
driver que sabe exatamente o que aquele byte significa.

## Estado atual (ver ROADMAP.md para o que falta)

Implementado e funcional: enumeração HID real (testada contra hardware de verdade
conectado nesta máquina — ver HARDWARE.md), reconhecimento do VID:PID do X11, parser de
eventos de bateria/ack/perfil (testado com `cargo test`, não com hardware), shell visual
completo (title bar customizada, sidebar, roteamento, paleta de comandos, tema
claro/escuro/automático).

Não implementado ainda: abrir e manter uma conexão HID viva com um driver ativo,
qualquer escrita de comando real no dispositivo, persistência (perfis, histórico de
bateria, configurações), e o indicador de bandeja do Windows.

## Ambiente de build no Windows (importante para quem clonar este repo)

Esta máquina de desenvolvimento **não tinha o Visual Studio Build Tools instalado**, só
Rust com o toolchain MSVC padrão — que não linka sem `link.exe`/`cl.exe`. A solução
adotada foi trocar para o toolchain GNU do Rust:

```
rustup override set stable-x86_64-pc-windows-gnu   # já aplicado neste repo
```

Isso exige um linker MinGW-w64 completo (`gcc`, `dlltool`, `ld`, `as`) — foi instalado
via `winget install BrechtSanders.WinLibs.POSIX.UCRT` e uma cópia física (não um
link/junction — `collect2`/`ld` resolvem o caminho real e quebram com espaços) foi
colocada em `C:\devtools\mingw64`, adicionada ao `PATH` do usuário.

Além disso, `.cargo/config.toml` redireciona `target-dir` para
`C:/devtools/build/vetra-target`, fora da árvore do projeto: o caminho do projeto
contém `OneDrive - Loft Construtora`, e o `" - "` solto nesse nome quebra o
pré-processamento de linha de comando do `windres` (bug de binutils, não do Vetra) ao
compilar o recurso de ícone/versão do executável.

Se outra máquina já tiver o Visual Studio Build Tools (workload "Desenvolvimento para
desktop com C++"), o toolchain MSVC padrão deve funcionar sem nenhum desse workaround —
nesse caso, remova o `rustup override` e o `.cargo/config.toml` deste diretório.

Efeito colateral do mesmo bug de merge de manifesto: nesta toolchain GNU, o binário de
`cargo test --lib` em modo **debug** trava ao iniciar (`STATUS_ENTRYPOINT_NOT_FOUND`)
assim que a lib cresce o suficiente — e o mesmo acontece com qualquer `example` que
linke a lib. O binário real do app (`vetra.exe`) não é afetado. Use
`cargo test --lib --release` neste ambiente; ver TESTING.md para a bissecção completa.
