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
  commands.rs   comandos Tauri expostos ao frontend
  state.rs      AppState gerenciado pelo Tauri (Mutex<DeviceManager>)
  lib.rs        monta o app, plugins, comandos

src/
  components/layout/   TitleBar, Sidebar, DeviceStatus, AppShell
  components/command/  CommandPalette (Ctrl+K)
  components/ui/       PageHeader, EmptyState, StubPage
  pages/{device,customization,tools,system}/   uma página por item da sidebar
  store/        Zustand: themeStore, motionStore, deviceStore
  lib/          tipos compartilhados com o backend (types.ts) e helpers de janela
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
