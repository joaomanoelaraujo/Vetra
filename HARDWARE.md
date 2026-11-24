# HARDWARE.md — Attack Shark X11 e a família 0x1D57

Este documento registra o que se sabe, com que confiança, e de onde veio, sobre o protocolo
HID do Attack Shark X11. **Nenhuma unidade física do X11 foi conectada durante o
desenvolvimento inicial deste projeto.** Tudo abaixo vem de engenharia reversa de
terceiros, publicada sob licenças permissivas, e ainda não foi validado contra hardware
real por este projeto. Trate o driver (`src-tauri/src/drivers/attack_shark_x11/`) como
**implementado a partir de documentação, não testado em campo**.

Um receptor 2.4GHz compatível com esta família de dispositivos (VID:PID `1D57:FA60`) foi
detectado conectado à máquina de desenvolvimento durante a Fase 2/3 — ver "Estado real
observado" abaixo.

## Identificação (confirmado)

| Modelo | Conexão | VID:PID |
|---|---|---|
| Attack Shark X11 | USB (cabo) | `1D57:FA55` |
| Attack Shark X11 | Receptor 2.4GHz | `1D57:FA60` |

O VID `0x1D57` é um identificador genérico usado por um ODM chinês em diversos periféricos
de marcas diferentes (Attack Shark, e possivelmente outras). **O PID do receptor 2.4GHz
(`0xFA60`) é compartilhado entre vários modelos da família** (X3, R1, X6, X11...); o
receptor identifica qual mouse está de fato parado nele através de um byte de "Device ID"
dentro do próprio protocolo (`0x55` para o X11), não pelo PID USB. Isso significa que a
mera presença de `1D57:FA60` no sistema **não garante** que o mouse emparelhado seja um
X11 — nosso código marca o dispositivo como "reconhecido" otimisticamente quando vê esse
PID, mas qualquer leitura de estado real precisa confirmar o Device ID `0x55` no primeiro
evento recebido antes de confiar na conexão.

## Fontes

Todas MIT, compatíveis com um projeto de licença permissiva:

- **HarukaYamamoto0/attack-shark-x11-driver** — driver TypeScript original, com
  documentação de protocolo extremamente detalhada em `docs/` (estrutura de relatórios,
  tabelas de DPI, eventos assíncronos) e fotos da placa. Fonte primária deste projeto.
  <https://github.com/HarukaYamamoto0/attack-shark-x11-driver>
- **libratbag PR #1822** ("Add Attack Shark driver and Attack Shark X11 Device profile") —
  port em C para o libratbag (projeto também MIT), usado como segunda fonte para
  cruzar os tamanhos de buffer e Report IDs. PR aberta, não mergeada; o autor relatou ter
  danificado sua unidade de teste e pausado o trabalho.
  <https://github.com/libratbag/libratbag/pull/1822>

Referência **não reutilizável como código** (apenas para entender fatos, nunca copiada):
**OpenMouse-Project/mouse-protocol**, licenciado AGPLv3 (copyleft, incompatível com
licença permissiva).

## O que o driver implementa hoje

Tudo em `src-tauri/src/drivers/attack_shark_x11/`:

- **`protocol.rs`** — constantes de protocolo, checksum de DPI (soma de 16 bits) e de
  polling rate (complemento `0xFF - valor`), e a tabela `DPI_TABLE` portada de
  `DPI_3311` (`dpi-map.ts`), cobrindo 50–10.000 DPI em passos de 50. A tabela original
  tem uma segunda faixa (acima de 12.000 DPI) que reaproveita bytes já usados
  combinados com bitmasks extras — **não portada** por falta de confiança na
  interpretação sem hardware para validar. O sensor PAW3311 do X11 tem teto nativo
  de ~10.000 CPI, então a faixa coberta já representa o range real do sensor.
- **`events.rs`** — parser do relatório assíncrono de 5 bytes
  `[report_id, device_id, event_code, param1, param2]`: bateria/carregamento
  (`0x40`/`0x41`), confirmação de comando (`0x50`), troca de perfil (`0x80`). Testado
  com `cargo test` contra os exemplos hexadecimais documentados pela fonte — **isso é
  um teste automatizado contra exemplos publicados, não um teste em hardware real.**
- **`mod.rs`** — `capabilities()` (quais flags este build confirma), construtores de
  relatório para polling rate e DPI (`build_polling_rate_report`,
  `build_dpi_report`), e o cache de estado alimentado por `handle_event`.

**O que ainda não existe:** leitura/escrita ao vivo via HID (abrir o `HidDevice`,
escrever o feature report, ler o relatório de interrupção em uma thread de fundo),
botões, macros, iluminação, debounce, lift-off distance e motion sync (o PAW3311 não
suporta os dois últimos nativamente, segundo a documentação da fonte).

## Limitações de bateria (confirmado pela fonte)

- O evento de bateria (`0x40`/`0x41`) reporta uma porcentagem real (`param2`, 0–100),
  não apenas níveis discretos — mas a própria fonte descreve a leitura como "um tanto
  imprecisa".
- **Não existe, em nenhuma fonte encontrada, um sinal que distinga "carregando via
  cabo" de "conectado por cabo mas não carregando".** O protocolo expõe apenas três
  estados (`0x01` carga completa, `0x02` totalmente carregado, `0x03` carregando/modo
  com fio) — nosso código mapeia isso honestamente, sem inferir carregamento a partir
  do tipo de conexão.
- O evento de "carga completa" (`03 55 40 02 64`) é enviado **uma única vez**; se
  perdido, não há como recuperá-lo depois — qualquer histórico de carga precisa
  persistir esse evento assim que chegar.

## Estado real observado nesta máquina

Durante o desenvolvimento, `cargo run`/`tauri dev` enumerou um dispositivo HID real com
`displayName` "2.4G Wireless Device" e VID:PID `1D57:FA60` conectado à máquina — ou
seja, um receptor 2.4GHz compatível com esta família está fisicamente presente. O mouse
em si (se houver) não foi identificado nem testado; nenhuma leitura de bateria, DPI ou
polling rate foi tentada contra ele. Isso é citado aqui como ponto de partida honesto
para a próxima fase de implementação de I/O ao vivo, não como confirmação de que o
protocolo funciona.
