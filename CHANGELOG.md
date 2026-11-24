# CHANGELOG.md

Formato livre por enquanto (sem versões publicadas ainda). Entradas em ordem
cronológica inversa.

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
