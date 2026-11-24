# CHANGELOG.md

Formato livre por enquanto (sem versões publicadas ainda). Entradas em ordem
cronológica inversa.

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
