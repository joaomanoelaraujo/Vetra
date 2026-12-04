# ROADMAP.md

Status em 2026-11-24. Cada fase começa com um destes seis rótulos — nunca "concluído"
puro e simples quando ainda há requisito pendente, mesmo que o grosso esteja pronto:

- **Concluído e validado** — implementado, testado automaticamente, e confirmado contra
  hardware/sistema real (não só documentação ou dado sintético).
- **Implementado sem validação física** — o código existe e passa nos testes
  automatizados, mas nunca rodou contra o X11 real ou o cenário real que importa.
- **Parcialmente implementado** — parte do escopo da fase está pronta (possivelmente já
  validada), parte não.
- **Experimental** — existe, roda, mas é uma solução alternativa/aproximada, não a
  forma "definitiva" do recurso (ex.: o widget flutuante em vez do ícone nativo).
- **Bloqueado tecnicamente** — não avança sem um recurso externo que ainda não existe
  nesta sessão: protocolo não documentado, ferramenta não instalada, autorização não
  dada. Não é falta de esforço, é uma dependência real.
- **Não iniciado** — nenhum trabalho ainda.

## Fase 1 — Pesquisa técnica, protocolos e viabilidade
**Concluído e validado.** VID/PID, estrutura de relatórios, checksums e limitações de
bateria do X11 documentados em HARDWARE.md, com fontes verificadas (não apenas citadas
de memória).

## Fase 2 — Fundação arquitetural e design system
**Concluído e validado.** Scaffold Tauri 2 + React + TS, tokens de design, shell visual
completo (title bar, sidebar, roteamento, paleta de comandos, temas claro/escuro/
automático).

## Fase 3 — Identificação e comunicação com o X11
**Parcialmente implementado, com o essencial validado em hardware real.** Enumeração HID, identificação exata das
coleções Events/Commands via `hid_probe`, abertura de uma conexão HID viva, leitura
contínua em background e confirmação de identidade por Device ID (`0x55`) estão todos
funcionando contra um X11 real — ver HARDWARE.md. Reconexão automática
(`DeviceManager::scan_and_maintain`, thread de monitoramento independente da UI) está
implementada mas não foi exercida com uma desconexão física real ainda (ver
TESTING.md). **Faltando:** leitura de DPI/perfis via protocolo `0xA0`.

## Fase 4 — Monitoramento de bateria
**Parcialmente implementado, com a leitura ao vivo e a persistência validadas em
hardware real.** Leitura contínua de bateria/carregamento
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
**Parcialmente implementado — mistura de "implementado sem validação física" (ícone
nativo), "experimental" (widget) e "bloqueado tecnicamente" (texto nativo ao lado do
ícone).** Ícone de bandeja (`src-tauri/src/tray.rs`) agora renderiza a
porcentagem de bateria como dígitos desenhados no próprio bitmap do ícone (fonte
bitmap 5x7 com halo escuro para contraste em tema claro/escuro), não só no tooltip —
cor por faixa usando os limites configuráveis do usuário, selo de raio quando
carregando, glifo de mouse (dimmed se desconectado) quando ainda não há leitura.
Ícone fica oculto automaticamente durante apps em tela cheia exclusiva
(`SHQueryUserNotificationState`). Recuperação após reinício do Explorer já vem de
graça da crate `tray-icon` (`WM_TASKBARCREATED`, confirmado lendo o código-fonte da
dependência, não é código deste projeto). Menu de contexto e autostart seguem como
antes. O flyout de clique esquerdo foi removido nesta sessão — relatado como pouco
confiável na prática e nunca confirmado visualmente mesmo antes da remoção; clique
esquerdo agora só chama o mesmo `show_main_window` do item "Abrir Vetra" do menu, sem
caminho de código próprio. **Bloqueado tecnicamente, não um corte de escopo:**
Windows não oferece a terceiros um slot de texto sempre visível ao lado do ícone (isso
é exclusivo dos ícones nativos do sistema — Wi-Fi, volume, bateria); a alternativa
implementada é o widget flutuante experimental (`widget.rs`, Configurações → Bandeja e
widget), desativado por padrão, com posição automática ou manual (offset numérico), mas
**sem persistência de posição arrastada** (corte de escopo deliberado — ver comentário
do módulo). **Legibilidade do ícone a 16px agora checada** (teste de diagnóstico
`tray::tests::dump_icon_previews_for_manual_inspection`, ver TESTING.md): 1-2 dígitos
seguem legíveis, 3 dígitos (100%) colapsam numa mancha, e dois achados novos — o selo
de carregamento e o glifo de mouse perdem definição a 16px. **Ainda não confirmado**:
cor dos dígitos contra o fundo real da bandeja (claro/escuro), comportamento
multi-monitor, ocultação em jogo real — ver TESTING.md.

## Fase 6 — Interface principal e navegação
**Concluído e validado**, como parte da Fase 2 (as duas foram desenvolvidas juntas, dado que a sidebar e
as páginas precisavam existir para validar o design system).

## Fase 7 — Configurações de desempenho
**Parcialmente implementado, com polling rate e DPI (escrita) validados em hardware
real; o restante bloqueado tecnicamente.** Polling rate:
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
**Bloqueado tecnicamente.** Não existe, em nenhuma fonte encontrada, documentação do
protocolo para botões/macros/iluminação/debounce/suspensão do X11 (ver HARDWARE.md). A
única forma honesta de avançar é captura passiva de tráfego USB do software oficial
contra o dispositivo real — isso exige Wireshark + USBPcap (nenhum dos dois instalado
nesta máquina) e uma sessão elevada (administrador), nenhum dos quais esta sessão
consegue obter sozinha. Não é "não iniciado" por falta de esforço — é uma dependência
real de ferramenta/autorização que falta destravar.

## Fase 9 — Perfis inteligentes
**Parcialmente implementado — CRUD de perfis concluído e validado; automação por app
testada de ponta a ponta contra hardware real, com um resultado misto.** Perfis são
software, não armazenamento on-device: `profiles.rs` (JSON em `app_data_dir()`) agrupa
o que o Vetra já sabe escrever de verdade no X11 (DPI de um estágio, polling rate);
"aplicar" um perfil reenvia os mesmos comandos validados em hardware na Fase 7, não
grava nada na memória do próprio mouse — isso exigiria um protocolo de perfis on-device
que não está documentado (ver HARDWARE.md). Página Perfis: CRUD completo (criar, editar,
excluir, aplicar agora). Página Automações: alternância automática por aplicativo em
primeiro plano — detecção via Win32 (`GetForegroundWindow`/`QueryFullProcessImageNameW`,
`automation.rs`), desativada por padrão, só troca DPI/polling rate quando um perfil tem
um executável vinculado e um dispositivo confirmado está conectado. **Testado de ponta a
ponta nesta sessão** (dois perfis reais vinculados a `notepad.exe`/`mspaint.exe`,
alternância de foco real via Win32): a detecção e a primeira troca de DPI funcionaram
com ACK real do dispositivo; uma segunda troca, momentos depois, não recebeu ACK (erro
tratado corretamente, não um crash) — ver HARDWARE.md para os detalhes, sem causa raiz
confirmada. **Faltando:** qualquer coisa que dependa de botões/macros/iluminação
(Fase 8) nos perfis, perfis armazenados no próprio dispositivo, e entender a falha
intermitente de escrita observada no teste.

## Fase 10 — Diagnóstico e estatísticas
**Parcialmente implementado — a parte WebView está concluída e validada (é só API de
navegador); a camada nativa de Raw Input existe e compila mas nunca foi exercida contra
o dispositivo real.** Página de Diagnóstico mostra enumeração HID real e bruta de propósito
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
**Parcialmente implementado, com boa parte concluída e validada por teste.** Os
princípios (permissões mínimas no Tauri, validação de entrada, sem administrador) guiam
o código desde o início — ver SECURITY.md. Nesta sessão: validação de entrada nos
comandos novos, persistência atômica (escreve em arquivo temporário + `rename`) com
recuperação testada de JSON corrompido/ausente, correlação de ACK revisada (nunca
confunde o ACK de outro comando com o esperado) e coberta por teste direto, fuzzing
offline dos parsers (20 mil entradas aleatórias cada, sem tocar hardware), auditoria das
permissões Tauri e das dependências (ver SECURITY.md). Suíte de testes automatizados
cresceu de 11 para 48. **Faltando:** verificação de assinatura de atualizações
(mecanismo de atualização em si ainda não existe — Fase 12), benchmark real de CPU/RAM
sob uso ativo (ver TESTING.md para os números de idle já coletados).

## Fase 12 — Instalador, documentação e distribuição
**Parcialmente implementado, com o instalador NSIS concluído e validado de ponta a
ponta.** `npm run tauri build` executado nesta sessão, gerou MSI (7,98 MiB) e NSIS
(2,10 MiB). O NSIS foi instalado silenciosamente (`/S`, por usuário, sem precisar de
administrador), o binário instalado rodou fora do ambiente de desenvolvimento e
reconheceu o mouse real normalmente, e foi desinstalado sem deixar arquivos, atalho ou
entrada de registro para trás — ver TESTING.md. Documentação-base mantida atualizada a
cada fase, incluindo este arquivo. **Faltando:** validar o instalador MSI (só o NSIS foi
testado), assinatura de código do instalador (deliberadamente não feita — ver
SECURITY.md, não inventar certificado), mecanismo de auto-atualização.
