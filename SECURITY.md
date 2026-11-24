# SECURITY.md

## Modelo de ameaça

O Vetra fala com um dispositivo HID USB local. As superfícies de risco relevantes são:
(1) comandos HID malformados ou não validados sendo enviados a um dispositivo, (2) a
aplicação sendo usada para falar com um dispositivo HID que não é o esperado, e (3) uma
futura atualização automática entregando um binário adulterado.

## Práticas adotadas desde o início

- **Nenhum comando HID é enviado sem um driver que o documente explicitamente.** A
  camada de transporte (`hid::HidTransport`) não interpreta bytes; só um `DeviceDriver`
  concreto (ex.: `drivers::attack_shark_x11`) constrói e envia relatórios, e só para os
  Report IDs que esse driver efetivamente documenta — ver HARDWARE.md para o que isso
  cobre hoje.
- **Reconhecimento por VID/PID, nunca ação automática irrestrita.** `DeviceManager`
  enumera todo dispositivo HID (até para o propósito de diagnóstico), mas só marca como
  "reconhecido" quem bate com a tabela estática de `known_devices()`. Um dispositivo não
  reconhecido nunca recebe um comando.
- **Permissões mínimas no Tauri.** `src-tauri/capabilities/default.json` lista
  explicitamente cada permissão de janela usada (mostrar, esconder, fechar, minimizar,
  maximizar, arrastar) — não usa um conjunto amplo por conveniência.
- **Sem necessidade de administrador para uso cotidiano.** A comunicação HID via
  `hidapi` não exige elevação no Windows para os relatórios de feature usados aqui.
- **Sem telemetria por padrão, funciona offline.** Nenhuma chamada de rede é feita pela
  aplicação em tempo de execução (fontes de pesquisa como as listadas em HARDWARE.md
  foram consultadas durante o desenvolvimento, nunca pela aplicação em si).

## Ainda não implementado (Fase 11)

- Timeouts e política de reconexão explícitos na camada de transporte.
- Verificação de assinatura de atualizações (o próprio mecanismo de atualização ainda
  não existe — Fase 12).
- Revisão de segurança dedicada do código de parsing de protocolo contra entradas
  adversariais (hoje os testes cobrem os exemplos documentados pela fonte, não fuzzing).

## Relatando um problema

Este é um projeto de desenvolvimento inicial sem canal de divulgação coordenada ainda
estabelecido. Abra uma issue descrevendo o problema; para algo sensível, evite incluir
detalhes de exploração completos até haver um processo formal.
