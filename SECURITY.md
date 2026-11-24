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
- **Persistência local é só isso — local.** Histórico de bateria e configurações
  (`battery_history.rs`, `settings.rs`) gravam apenas em `app_data_dir()`, nunca saem da
  máquina, e não guardam nada sensível (percentuais de bateria, timestamps, dois
  inteiros de limite). As estatísticas de uso opcionais (Fase 10) seguem o mesmo
  princípio — desativadas por padrão, e mesmo ativas não escrevem em lugar nenhum fora
  do perfil local do app.
- **Detecção de app em primeiro plano usa o menor privilégio necessário.**
  `automation.rs` abre o processo da janela em primeiro plano só com
  `PROCESS_QUERY_LIMITED_INFORMATION` (não exige administrador, não dá acesso de
  leitura/escrita de memória do processo alvo) e só para ler o caminho do executável —
  nunca injeta, nunca lê memória, nunca envia mensagens para a janela. Roda apenas
  quando o usuário liga a automação explicitamente (desligada por padrão).
- **Entrada validada nos comandos que aceitam números do usuário.** Limites de bateria
  são rejeitados fora de `1..=99` ou se o crítico não for estritamente menor que o fraco
  (`AppSettings::with_thresholds`); o estágio de DPI é rejeitado se não existir na tabela
  do dispositivo (`NUM_DPI_STAGES`); o próprio valor de DPI é rejeitado pelo encoder do
  protocolo se não for um múltiplo de 50 dentro da faixa suportada — nenhum desses
  comandos encaminha um número não validado direto para um relatório HID.
- **Raw Input nunca registra o teclado.** `raw_input.rs` só chama
  `RegisterRawInputDevices` para a página de uso genérica de mouse (`0x01`/`0x02`) — não
  existe, neste módulo, nenhum caminho de código capaz de ver um evento de teclado,
  muito menos logar teclas. Opt-in, desligado por padrão.
- **Persistência atômica, com recuperação de arquivo corrompido testada.**
  `persist.rs` (usado por `settings.rs`, `battery_history.rs`, `profiles.rs`) escreve em
  um arquivo temporário e troca com `rename` (atômico no NTFS) em vez de sobrescrever o
  arquivo final direto — uma queda de energia no meio da escrita não pode mais corromper
  a configuração salva. Um JSON corrompido ou ausente sempre cai para o valor padrão
  (`load_or_default`), nunca propaga o erro de parse — comportamento coberto por teste
  (`persist::tests`).
- **Correlação de ACK revisada e testada.** `send_and_await_ack` sempre relê o último ACK
  do estado compartilhado e só aceita o que casa com o Report ID esperado — um ACK
  perdido/atrasado de outro comando (inclusive do driver oficial, se estiver rodando ao
  mesmo tempo) nunca é confundido com o nosso. Como todo escritor precisa segurar o
  mutex do `DeviceManager` durante toda a escrita+espera, não existem duas escritas
  concorrentes para correlacionar — só ACKs alheios, que o teste
  `a_stray_ack_for_a_different_report_id_overwrites_last_ack_with_itself` cobre.
- **Fuzzing offline dos parsers.** `events::parse_event` e os codificadores de
  `protocol.rs` (`encode_dpi`, `dpi_checksum`, `polling_rate_to_byte/from_byte`) agora
  têm um teste que os bombardeia com 20.000 entradas aleatórias (PRNG determinístico,
  sem dependência de fuzzing externa) verificando apenas "nunca entra em pânico" — sem
  qualquer interação com hardware físico. Isso já pegou um bug real de teste (não do
  parser) durante o desenvolvimento desta sessão.
- **Desconexão durante escrita já é tratada.** `send_feature_report` retorna `Err`
  (propagado como `HidError`) se o dispositivo cair no meio de uma escrita — não há
  `unwrap`/pânico nesse caminho; a UI recebe a mensagem de erro normalmente.
- **Serialização de comandos HID já existe.** Toda escrita (`set_dpi_stage`,
  `set_polling_rate`, aplicação de perfil) segura o mutex de `DeviceManager` do início ao
  fim da espera por ACK — duas escritas nunca correm ao mesmo tempo, mesmo com a UI e a
  automação por aplicativo tentando escrever "simultaneamente".

## Revisão desta sessão (Fase 11)

- **Permissões Tauri auditadas.** `core:default` (em `capabilities/default.json`) foi
  verificado contra o código-fonte da crate `tauri` 2.12.7: cobre só metadados de
  app/evento/imagem/menu/path/recursos/bandeja/webview/janela — nenhum plugin de
  filesystem, shell, HTTP, SQL ou clipboard está sequer nas dependências (`Cargo.toml`
  só tem `opener`, `notification`, `autostart`), então a superfície real independe desse
  conjunto ser "default" ou enumerado item a item. As permissões de janela continuam
  listadas explicitamente, como antes.
- **Dependências revisadas** (`cargo tree -d`): as duplicatas de versão existentes
  (`bitflags`, `time`, etc.) são todas internas ao próprio Tauri e seus plugins — nada
  que este projeto escolheu ou poderia resolver sem recortar o Tauri em si. As
  dependências adicionadas por este projeto (`windows-sys`, `thiserror`, `image`,
  `hidapi`, `serde`/`serde_json`, `log`) são crates amplamente usadas, sem sinais de
  abandono. `cargo-audit` não está instalado neste ambiente (precisaria de acesso à
  rede para instalar) — não executado.

## Ainda não implementado

- Verificação de assinatura de atualizações (o próprio mecanismo de atualização ainda
  não existe — Fase 12; ver nota explícita sobre não inventar certificados).
- Prevenção de conflito de escrita com o driver oficial da Attack Shark: inerentemente
  não solucionável por software (dois processos escrevendo no mesmo HID sempre podem
  colidir) — mitigado apenas pela janela de escrita curta e pela espera de ACK, nunca
  "resolvido".
- Benchmark real de CPU/RAM: ver TESTING.md para os números desta sessão e o que ainda
  falta medir (Raw Input ativo sob uso real, não só idle).

## Relatando um problema

Este é um projeto de desenvolvimento inicial sem canal de divulgação coordenada ainda
estabelecido. Abra uma issue descrevendo o problema; para algo sensível, evite incluir
detalhes de exploração completos até haver um processo formal.
