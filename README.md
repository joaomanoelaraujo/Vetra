# Vetra

Software independente de gerenciamento de periféricos para Windows, com suporte
inicial ao mouse **Attack Shark X11**. Não é afiliado ao fabricante do dispositivo.

Construído com Tauri 2 (Rust) + React/TypeScript. Funciona offline, sem conta, sem
telemetria por padrão. A arquitetura separa a interface da camada de protocolo HID por
`capabilities`, para permitir suportar outros modelos/marcas no futuro sem reescrever a
aplicação — ver [ARCHITECTURE.md](./ARCHITECTURE.md).

## Estado do projeto

A maior parte das 12 fases planejadas está implementada e, em boa medida, validada
contra um Attack Shark X11 real — não apenas documentação de terceiros. Isso inclui
leitura ao vivo de bateria (com histórico local, autonomia estimada e limites
configuráveis), escrita de polling rate e DPI com confirmação por ACK do firmware,
perfis locais com alternância automática por aplicativo, um ícone de bandeja que
renderiza a porcentagem de bateria como dígitos, e uma camada nativa de Raw Input para
estatísticas de uso que funciona com a janela principal fechada.

**O que ainda falta, de forma honesta:** botões, macros e iluminação (Fase 8) seguem
bloqueados — não existe protocolo documentado, e avançar exige uma sessão de captura
passiva de tráfego USB contra o software oficial, que ainda não aconteceu. Ver
[ROADMAP.md](./ROADMAP.md) para o status fase a fase, usando uma taxonomia específica
(concluído e validado / implementado sem validação física / parcialmente implementado /
experimental / bloqueado tecnicamente / não iniciado) em vez de um "feito" genérico.

## Desenvolvimento

Pré-requisitos: Node.js 20+, Rust estável, e (no Windows) um linker funcional — ver a
seção "Ambiente de build no Windows" em [ARCHITECTURE.md](./ARCHITECTURE.md) se
`cargo build` falhar ao linkar.

```bash
npm install
npm run tauri dev
```

Testes:

```bash
npm run build                         # type-check (tsc) + build de produção do frontend
cd src-tauri && cargo test --lib --release   # ver TESTING.md: o --release é necessário
                                              # neste toolchain MinGW, não opcional
```

Instalador de distribuição:

```bash
npm run tauri build   # gera MSI/NSIS em src-tauri/target/release/bundle/
```

## Documentação

- [DESIGN.md](./DESIGN.md) — sistema de design, tokens, paleta.
- [ARCHITECTURE.md](./ARCHITECTURE.md) — organização do código, decisões técnicas.
- [HARDWARE.md](./HARDWARE.md) — protocolo do Attack Shark X11, fontes, licenças.
- [ROADMAP.md](./ROADMAP.md) — fases do projeto e o que falta em cada uma.
- [SECURITY.md](./SECURITY.md) — modelo de ameaça e política de segurança.
- [TESTING.md](./TESTING.md) — o que é testado automaticamente vs. em hardware real.
- [CHANGELOG.md](./CHANGELOG.md).
