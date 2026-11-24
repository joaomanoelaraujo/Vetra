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

`cd src-tauri && cargo test` — 11 testes:

- `drivers::attack_shark_x11::events::tests` (5): parser de eventos
  (bateria/carregamento, confirmação de comando, troca de perfil, e um caso de Device ID
  não reconhecido) contra os exemplos hexadecimais publicados na documentação de origem.
- `drivers::attack_shark_x11::protocol::tests` (6): `encode_dpi` contra os valores
  padrão de fábrica documentados (800/1600/2400/3200/5000 DPI), limites da tabela,
  rejeição de valores fora de faixa/passo, round-trip de polling rate, e — o teste mais
  importante da lista — `dpi_checksum` contra o payload de 47 bytes do relatório padrão
  documentado em `dpi-protocol.md`, confirmando byte a byte que a transcrição da tabela
  `DPI_TABLE` neste repositório bate com a fonte.

**Não** coberto: os construtores de relatório completos (`build_dpi_report`,
`build_polling_rate_report`) contra o exemplo de 52 bytes documentado — os testes acima
validam as peças (checksum, encode_dpi) isoladamente, não a montagem final byte a byte.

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

**Não** testado contra hardware real ainda: escrita de DPI (`build_dpi_report`),
qualquer leitura via o protocolo de autorização `0xA0`, reconexão após desconexão
física real (só a detecção de erro de leitura foi exercida indiretamente), e
comportamento quando um sibling não-X11 da família está conectado (a lógica de
`DeviceIdentity::Mismatch` existe mas nunca viu um dispositivo real que a acione).

## O que falta antes de qualquer PR que mexa no driver do X11

- Um teste de round-trip: construir um relatório completo com `build_dpi_report`, e
  confirmar que os 52 bytes batem exatamente com o exemplo documentado em
  `docs/protocols/dpi-protocol.md` da fonte (hoje só as peças — checksum, encode_dpi —
  são testadas isoladamente, não a montagem final).
- Testar a escrita de DPI contra hardware real antes de declará-la funcional (seguindo
  o mesmo padrão usado para polling rate: oficial driver fechado, tracing ativado,
  resultado documentado aqui e em HARDWARE.md — incluindo falhas).
- Testar fisicamente desconectar/reconectar o dispositivo para validar
  `DeviceManager::scan_and_maintain` e `AttackSharkX11Driver::is_alive` de ponta a
  ponta — hoje só foi revisado por código, não exercido com um desplugue real.
