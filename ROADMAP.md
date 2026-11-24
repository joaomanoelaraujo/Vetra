# ROADMAP.md

Status em 2026-11-23. "Feito" significa implementado e testado (automatizado); "feito,
não validado em hardware" significa que o código existe e passa nos testes automatizados
mas nunca rodou contra um X11 real.

## Fase 1 — Pesquisa técnica, protocolos e viabilidade
**Feito.** VID/PID, estrutura de relatórios, checksums e limitações de bateria do X11
documentados em HARDWARE.md, com fontes verificadas (não apenas citadas de memória).

## Fase 2 — Fundação arquitetural e design system
**Feito.** Scaffold Tauri 2 + React + TS, tokens de design, shell visual completo
(title bar, sidebar, roteamento, paleta de comandos, temas claro/escuro/automático).

## Fase 3 — Identificação e comunicação com o X11
**Feito e validado em hardware real.** Enumeração HID, identificação exata das
coleções Events/Commands via `hid_probe`, abertura de uma conexão HID viva, leitura
contínua em background e confirmação de identidade por Device ID (`0x55`) estão todos
funcionando contra um X11 real — ver HARDWARE.md. Reconexão automática
(`DeviceManager::scan_and_maintain`, thread de monitoramento independente da UI) está
implementada mas não foi exercida com uma desconexão física real ainda (ver
TESTING.md). **Faltando:** leitura de DPI/perfis via protocolo `0xA0`.

## Fase 4 — Monitoramento de bateria
**Parcial, com leitura ao vivo validada em hardware.** Leitura contínua de
bateria/carregamento em background: feito e confirmado real (Energia mostra o valor
reportado pelo próprio mouse, atualizado a cada poucos segundos). Notificação de
bateria baixa (abaixo de 20%) e crítica (abaixo de 10%): implementada na UI (banners na
página Energia), mas sem notificação nativa do Windows ainda. **Faltando:** persistência
de histórico, consumo médio, autonomia estimada, registro de última carga completa,
notificação nativa do Windows, limites personalizáveis.

## Fase 5 — Integração com a barra de tarefas
**Não iniciado.** Vai exigir decidir entre API nativa de bandeja (confiável, mas sem
garantia de posição) e um widget experimental ancorado — ver observações em
ARCHITECTURE.md quando essa fase começar; nenhuma promessa de posicionamento permanente
ao lado dos ícones do sistema será feita, porque a API do Windows não garante isso.

## Fase 6 — Interface principal e navegação
**Feito** como parte da Fase 2 (as duas foram desenvolvidas juntas, dado que a sidebar e
as páginas precisavam existir para validar o design system).

## Fase 7 — Configurações de desempenho
**Parcial, com a primeira escrita validada em hardware real.** Polling rate: controle
completo na página Desempenho, com escrita real + confirmação por ACK do firmware
testada contra o X11 conectado (125/250/500/1000Hz — ver HARDWARE.md). **Faltando:**
DPI (protocolo de escrita já implementado e testado automaticamente, falta ligar à UI e
testar contra hardware), debounce, lift-off distance, configurações de suspensão.

## Fase 8 — Botões, macros e iluminação
**Não iniciado.**

## Fase 9 — Perfis inteligentes
**Não iniciado.**

## Fase 10 — Diagnóstico e estatísticas
**Parcial.** Página de Diagnóstico mostra enumeração HID real e bruta de propósito
(inclusive dispositivos não suportados). Testes de botão/scroll, polling rate observado
e estatísticas de uso: não iniciados.

## Fase 11 — Segurança, testes e otimização
**Não iniciado** como fase dedicada, mas os princípios (permissões mínimas no Tauri,
validação de entrada, sem administrador) já guiam o código desde o início — ver
SECURITY.md.

## Fase 12 — Instalador, documentação e distribuição
**Não iniciado.** Documentação-base (este conjunto de arquivos) feita.
