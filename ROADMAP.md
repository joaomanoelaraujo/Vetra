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
**Parcial.** Enumeração HID real e reconhecimento de VID:PID: feito e testado contra
hardware (um receptor 2.4GHz compatível está conectado na máquina de desenvolvimento).
Parser de eventos e construtores de comando: feitos, testados só contra os exemplos
documentados pela fonte. **Faltando:** abrir uma conexão HID viva, ler eventos de
verdade, escrever um comando de verdade no dispositivo.

## Fase 4 — Monitoramento de bateria
**Não iniciado** além do parser de eventos (Fase 3). Falta: leitura contínua em
background, persistência de histórico, cálculo de autonomia só quando houver dados
suficientes, notificações de limite.

## Fase 5 — Integração com a barra de tarefas
**Não iniciado.** Vai exigir decidir entre API nativa de bandeja (confiável, mas sem
garantia de posição) e um widget experimental ancorado — ver observações em
ARCHITECTURE.md quando essa fase começar; nenhuma promessa de posicionamento permanente
ao lado dos ícones do sistema será feita, porque a API do Windows não garante isso.

## Fase 6 — Interface principal e navegação
**Feito** como parte da Fase 2 (as duas foram desenvolvidas juntas, dado que a sidebar e
as páginas precisavam existir para validar o design system).

## Fase 7 — Configurações de desempenho
**Não iniciado.** Protocolo de DPI/polling já implementado (Fase 3); falta ligar à UI.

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
