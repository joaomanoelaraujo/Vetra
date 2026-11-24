# ROADMAP.md

Status em 2026-11-24. "Feito" significa implementado e testado (automatizado); "feito,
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
**Feito, com leitura ao vivo e persistência validadas em hardware; autonomia estimada
ainda não observada preenchida com dado real.** Leitura contínua de bateria/carregamento
em background: confirmado real. Notificações de bateria baixa/crítica/carga completa:
implementadas, com limites agora personalizáveis pelo usuário (Configurações →
Bateria, validados em `settings.rs`) em vez de fixos em 20%/10%. Histórico de bateria
persiste localmente (`battery_history.rs`, JSON em `app_data_dir()`, amostragem
deduplicada e limitada a ~30 dias), expõe consumo médio (%/h) e uma estimativa de
autonomia restante quando há uma janela de descarga recente o suficiente, registro de
última carga completa, e um gráfico de histórico (sparkline) na página Energia. **Não
observado ainda:** a bateria ficou majoritariamente entre 70-100% durante o
desenvolvimento, então a UI de autonomia estimada nunca foi vista preenchida com um
valor real — só com dados sintéticos nos testes automatizados (ver TESTING.md).

## Fase 5 — Integração com a barra de tarefas
**Implementado sem validação visual final; parcialmente bloqueado por limitação real
da plataforma.** Ícone de bandeja (`src-tauri/src/tray.rs`) agora renderiza a
porcentagem de bateria como dígitos desenhados no próprio bitmap do ícone (fonte
bitmap 5x7 com halo escuro para contraste em tema claro/escuro), não só no tooltip —
cor por faixa usando os limites configuráveis do usuário, selo de raio quando
carregando, glifo de mouse (dimmed se desconectado) quando ainda não há leitura.
Ícone fica oculto automaticamente durante apps em tela cheia exclusiva
(`SHQueryUserNotificationState`). Recuperação após reinício do Explorer já vem de
graça da crate `tray-icon` (`WM_TASKBARCREATED`, confirmado lendo o código-fonte da
dependência, não é código deste projeto). Menu de contexto, flyout (clique esquerdo) e
autostart seguem como antes. **Bloqueado tecnicamente, não um corte de escopo:**
Windows não oferece a terceiros um slot de texto sempre visível ao lado do ícone (isso
é exclusivo dos ícones nativos do sistema — Wi-Fi, volume, bateria); a alternativa
implementada é o widget flutuante experimental (`widget.rs`, Configurações → Bandeja e
widget), desativado por padrão, com posição automática ou manual (offset numérico), mas
**sem persistência de posição arrastada** (corte de escopo deliberado — ver comentário
do módulo). **Não confirmado visualmente ainda**: ninguém olhou a bandeja real depois
desta reescrita — ver TESTING.md para o que falta validar (legibilidade dos dígitos no
tamanho real de 16px, comportamento multi-monitor, ocultação em jogo real).

## Fase 6 — Interface principal e navegação
**Feito** como parte da Fase 2 (as duas foram desenvolvidas juntas, dado que a sidebar e
as páginas precisavam existir para validar o design system).

## Fase 7 — Configurações de desempenho
**Parcial, com polling rate e DPI (escrita) validados em hardware real.** Polling rate:
controle completo na página Desempenho, com escrita real + confirmação por ACK do
firmware testada contra o X11 conectado (125/250/500/1000Hz — ver HARDWARE.md). DPI:
escrita de um único estágio ativo também ligada à UI e validada contra hardware real
(800 DPI, ACK de sucesso — ver HARDWARE.md); o valor mostrado como "DPI atual" reflete
apenas o que a própria sessão escreveu, não uma leitura do dispositivo (protocolo `0xA0`
não implementado). **Faltando:** editor completo de 8 estágios com cores por estágio
(fica para quando perfis puderem guardar mais do que DPI/polling rate — ver Fase 9),
debounce, lift-off distance, configurações de suspensão — nenhum dos três tem protocolo
documentado ainda (ver HARDWARE.md).

## Fase 8 — Botões, macros e iluminação
**Não iniciado.**

## Fase 9 — Perfis inteligentes
**Feito no escopo possível hoje — perfis são software, não armazenamento on-device.**
Perfis locais (`profiles.rs`, JSON em `app_data_dir()`) agrupam o que o Vetra já sabe
escrever de verdade no X11 (DPI de um estágio, polling rate); "aplicar" um perfil
reenvia os mesmos comandos validados em hardware na Fase 7, não grava nada na memória
do próprio mouse — isso exigiria um protocolo de perfis on-device que não está
documentado (ver HARDWARE.md). Página Perfis: CRUD completo (criar, editar, excluir,
aplicar agora). Página Automações: alternância automática por aplicativo em primeiro
plano — detecção via Win32 (`GetForegroundWindow`/`QueryFullProcessImageNameW`,
`automation.rs`, novo dependency `windows-sys`), desativada por padrão, só troca
DPI/polling rate quando um perfil tem um executável vinculado e um dispositivo
confirmado está conectado. **Faltando:** qualquer coisa que dependa de botões/macros/
iluminação (Fase 8) nos perfis, e perfis armazenados no próprio dispositivo.

## Fase 10 — Diagnóstico e estatísticas
**Feito, com uma camada nativa adicionada depois da limitação original ser
identificada.** Página de Diagnóstico mostra enumeração HID real e bruta de propósito
(inclusive dispositivos não suportados), um laboratório de teste de cliques/scroll no
WebView, e a taxa de relatório observada via Raw Input. Página de Estatísticas:
contadores opcionais (desativados por padrão) de duas fontes —
(1) **Raw Input nativo** (`raw_input.rs`): cliques, scroll e distância contados
system-wide, filtrados pelo VID/PID exato do Attack Shark X11, via a API Raw Input do
Windows (não um hook global `SetWindowsHookEx`, mais leve, e que nunca registra a
página de uso do teclado — não há caminho de código que veja uma tecla), funciona com a
janela principal fechada; (2) **contagem local no WebView** (a implementação original),
mantida como conferência cruzada, que só conta com a janela em primeiro plano. **Não**
confundir "taxa observada" (relatórios/segundo efetivamente entregues, de qualquer
fonte) com uma medição elétrica exata do polling rate configurado. Ver TESTING.md para
o que ainda falta validar com hardware/uso real.

## Fase 11 — Segurança, testes e otimização
**Parcial.** Os princípios (permissões mínimas no Tauri, validação de entrada, sem
administrador) guiam o código desde o início — ver SECURITY.md. Validação de entrada
adicionada para os comandos novos desta fase (limites de bateria com
`AppSettings::with_thresholds`, estágio de DPI limitado a `NUM_DPI_STAGES`). Suíte de
testes automatizados cresceu de 11 para 23 (ver TESTING.md, inclusive a descoberta e o
contorno de um bug de toolchain que travava o binário de teste em modo debug neste
ambiente MinGW). **Faltando:** timeouts/política de reconexão explícitos na camada de
transporte, verificação de assinatura de atualizações (mecanismo de atualização em si
ainda não existe), fuzzing do parsing de protocolo contra entradas adversariais.

## Fase 12 — Instalador, documentação e distribuição
**Parcial.** `tauri.conf.json` já tem `bundle.active: true` com `targets: "all"` e
ícones configurados — `npm run tauri build` produz instaladores (MSI/NSIS no Windows)
sem configuração adicional; não foi executado nesta sessão (build de release com LTO é
demorado) para não consumir a sessão inteira nisso, mas a configuração foi inspecionada
e está correta. Documentação-base (este conjunto de arquivos) mantida atualizada a cada
fase. **Faltando:** assinatura de código do instalador, mecanismo de auto-atualização,
e de fato rodar `npm run tauri build` uma vez para confirmar o instalador gerado abre e
instala corretamente.
