# HARDWARE.md — Attack Shark X11 e a família 0x1D57

Este documento registra o que se sabe, com que confiança, e de onde veio, sobre o protocolo
HID do Attack Shark X11. Tudo abaixo começou como engenharia reversa de terceiros,
publicada sob licenças permissivas — mas, diferente da fase inicial do projeto, parte
dele **já foi validada contra uma unidade real** conectada à máquina de desenvolvimento
(um receptor 2.4GHz `1D57:FA60`, com Device ID `0x55` confirmado — ver "Estado real
observado" abaixo). Leitura de bateria e escrita de polling rate estão confirmadas
funcionando em hardware real; tudo que ainda não foi exercido contra o dispositivo
continua marcado como "implementado a partir de documentação, não testado em campo".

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
- **`mod.rs`** — `capabilities_confirmed()`/`capabilities_unconfirmed()`, construtores de
  relatório para polling rate e DPI (`build_polling_rate_report`, `build_dpi_report`), e
  `AttackSharkX11Driver`: abre as coleções Events (usage page `0x000A`) e Commands
  (`0x000B`) de verdade via `hidapi`, lê a interface Events continuamente em uma thread
  de fundo, e escreve na Commands sob demanda — com a escrita condicionada a
  `DeviceIdentity::Confirmed` (ver abaixo).

**O que ainda não existe:** botões, macros, iluminação, debounce, lift-off distance e
motion sync (o PAW3311 não suporta os dois últimos nativamente, segundo a documentação
da fonte), e leitura de DPI/perfis via o protocolo de autorização de leitura (`0xA0`).
Escrita de DPI e de polling rate têm o ciclo completo leitura+escrita+confirmação
validado contra hardware real (ver "Estado real observado" abaixo) — mas DPI só
configura um estágio ativo por vez nesta versão (editor completo de 8 estágios com
cores fica para a Fase 9).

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

Um receptor 2.4GHz (`displayName` "2.4G Wireless Device", VID:PID `1D57:FA60`) está
fisicamente conectado à máquina de desenvolvimento, com o **driver oficial da Attack
Shark** instalado e, inicialmente, rodando em segundo plano (processo `AttackShark.exe`).

### Identidade confirmada

Assim que o Vetra abre a coleção Events (usage page `0x000A`, interface Windows
`HID\VID_1D57&PID_FA60&MI_02&Col03`) e começa a ler, o dispositivo envia
espontaneamente, a cada poucos segundos, um relatório de bateria com **Device ID
`0x55`** — exatamente o valor documentado para o X11 (ver seção de identificação acima).
Isso confirma que a unidade conectada é, de fato, um Attack Shark X11, não apenas um
sibling da família compartilhando o mesmo PID de receptor.

### Leitura de bateria (confirmado funcionando)

Relatório bruto observado repetidamente: `03 55 40 01 <percentual>` (ex.: `4b` = 75%,
depois `4a` = 74%, drift realista ao longo de minutos) — decodificado pelo Vetra como
`Battery { charging: NotCharging, level: Percentage(75) }`, batendo exatamente com a
estrutura documentada em `docs/messages/battery-status.md` da fonte.

### Escrita de polling rate (confirmado funcionando)

Com o driver oficial fechado (para evitar que os dois softwares escrevessem no
dispositivo ao mesmo tempo), o Vetra enviou o comando `SET_REPORT` de 9 bytes
`06 09 01 02 fd 00 00 00 00` (polling rate = 500Hz, byte `0x02`, checksum
`0xFF-0x02=0xFD`) pela coleção Commands (`usage page 0x000B`), e o dispositivo
respondeu, pela coleção Events, com `03 55 50 00 06` — um `CommandAck` de sucesso para
o Report ID `0x06` — dentro de menos de 1 segundo. A interface mostrou "Polling rate
definido para 500 Hz e confirmado pelo dispositivo" imediatamente após. Este é o
primeiro comando de escrita deste projeto confirmado end-to-end contra hardware real.

### Escrita de DPI (confirmado funcionando)

Validado em uma sessão posterior, desta vez com a unidade conectada por cabo
(`1D57:FA55`, "X11 Mouse") em vez do receptor 2.4GHz. Usando um probe autocontido
(`examples/dpi_probe.rs`, que monta o relatório de 52 bytes à mão em vez de depender da
lib — ver TESTING.md sobre por quê), o Vetra enviou pela coleção Commands o relatório de
DPI de estágio único para 800 DPI:

```
04 38 01 00 00 01 00 00 12 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
ff ff ff 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 02 03 12
```

(`0x12` no offset 8 é o byte de DPI tabelado para 800 DPI, confirmado também pelo teste
automatizado `encodes_documented_default_dpi_values`; `03 12` nos dois últimos bytes é o
checksum de 16 bits documentado.) O dispositivo respondeu pela coleção Events com
`03 55 50 00 04` — `CommandAck` de sucesso para o Report ID `0x04` (DPI) — e, logo em
seguida, um relatório de bateria confirmando a mesma identidade (`03 55 40 03 64`,
carregando, 100%). Este é o segundo comando de escrita deste projeto confirmado
end-to-end contra hardware real, e fecha o item pendente da Fase 7 listado em
TESTING.md.

### Escrita de DPI sobre o receptor 2.4GHz (confirmado funcionando uma vez; falhou logo depois)

Sessão posterior, com apenas o receptor 2.4GHz presente (o cabo havia sido desconectado
entre sessões) — a primeira vez que o layout de 56 bytes (`wireless=true`,
`DPI_REPORT_LEN_WIRELESS`) foi testado contra hardware real, e não via
`examples/dpi_probe.rs` mas pelo caminho de produção completo (automação por
aplicativo → `commands::set_dpi_stage` → `AttackSharkX11Driver::set_dpi_stage`):

- **1ª escrita (800 DPI, ao focar `notepad.exe`):** sucesso. Relatório de 56 bytes
  enviado (`04 38 01 00 00 01 00 00 12 ... 02 03 12 00 00 00 00` — mesmo payload de 52
  bytes do teste anterior, com 4 bytes de padding zerados ao final); dispositivo
  respondeu `03 55 50 00 04` (`CommandAck` sucesso, Report ID `0x04`) normalmente.
- **2ª escrita (1600 DPI, ao focar `mspaint.exe` ~30s depois):** **sem resposta** —
  `send_and_await_ack` estourou o timeout de 1.5s duas vezes seguidas (a automação
  tentou de novo no ciclo seguinte, já que a primeira tentativa não teve sucesso e por
  isso não marcou o perfil como "já aplicado"). Nenhum `CommandAck` apareceu no canal
  Events para nenhuma das duas tentativas, mas os relatórios de bateria continuaram
  chegando normalmente — a conexão em si não caiu.

**Não há explicação definitiva.** Hipóteses, nenhuma confirmada: (a) o driver oficial da
Attack Shark pode ter retomado alguma atividade em segundo plano e disputado o canal
Commands silenciosamente; (b) o firmware pode exigir mais espaçamento entre escritas de
DPI consecutivas do que entre uma escrita de DPI e a anterior de outro tipo (a constante
`INTER_COMMAND_DELAY` de 250ms existe no código mas não é aplicada em lugar nenhum —
ver Fase 11 em ROADMAP.md); (c) uma particularidade do link 2.4GHz (perda de pacote sem
retransmissão) não presente na conexão com fio. **O que isso significa na prática:**
escrita de DPI sobre o receptor sem fio não pode ainda ser chamada de "confirmada" com a
mesma confiança que a escrita com fio — funcionou uma vez, falhou na tentativa seguinte,
e o código trata a falha corretamente (erro propagado, nada fica em estado inconsistente
— ver o log da automação dizendo "falha ao aplicar perfil"), mas a causa raiz da falha
não foi isolada. Antes de confiar nisso em uso diário sobre 2.4GHz, vale repetir o teste
várias vezes, com e sem o driver oficial rodando, medindo o intervalo entre escritas.

### Anomalia observada, não reproduzida

Em uma rodada de teste anterior a essa validação limpa, a interface mostrou
"Polling rate: 1000 Hz" como já definido **antes de qualquer clique intencional em um
botão de polling rate nesta sessão**, enquanto o driver oficial ainda estava rodando.
Não há caminho de código que explique isso sem uma chamada bem-sucedida a
`set_polling_rate` (a confirmação de identidade sozinha nunca grava esse campo). Em um
processo reiniciado do zero, o valor voltou corretamente a "indisponível", e o teste
limpo subsequente (parágrafo acima) funcionou exatamente como esperado. Hipótese mais
provável: o driver oficial, antes de ser fechado, reafirmou o próprio polling rate
salvo do usuário (1000Hz) de forma que coincidiu com uma leitura nossa — mas isso não
deveria ser capaz de alterar nosso `polling_rate_hz`, que só é escrito após um ACK
correlacionado à nossa própria chamada. Registrado aqui sem explicação definitiva; não
reproduzido desde então.
