# Vetra

Software independente de gerenciamento de periféricos para Windows, com suporte
inicial ao mouse **Attack Shark X11**. Não é afiliado ao fabricante do dispositivo.

Construído com Tauri 2 (Rust) + React/TypeScript. Funciona offline, sem conta, sem
telemetria por padrão. A arquitetura separa a interface da camada de protocolo HID por
`capabilities`, para permitir suportar outros modelos/marcas no futuro sem reescrever a
aplicação — ver [ARCHITECTURE.md](./ARCHITECTURE.md).

## Estado do projeto

Em desenvolvimento inicial (Fase 2–3 de 12, ver [ROADMAP.md](./ROADMAP.md)). O shell da
aplicação (janela customizada, sidebar, navegação, paleta de comandos, temas) está
funcional. A comunicação HID com o X11 tem seu protocolo implementado e testado
isoladamente a partir de documentação de terceiros, mas **ainda não foi validada contra
hardware real** — ver [HARDWARE.md](./HARDWARE.md) para o que é fato e o que é
documentação não verificada.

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
npm run build          # type-check (tsc) + build de produção do frontend
cd src-tauri && cargo test   # testes automatizados do protocolo/parsers (ver TESTING.md)
```

## Documentação

- [DESIGN.md](./DESIGN.md) — sistema de design, tokens, paleta.
- [ARCHITECTURE.md](./ARCHITECTURE.md) — organização do código, decisões técnicas.
- [HARDWARE.md](./HARDWARE.md) — protocolo do Attack Shark X11, fontes, licenças.
- [ROADMAP.md](./ROADMAP.md) — fases do projeto e o que falta em cada uma.
- [SECURITY.md](./SECURITY.md) — modelo de ameaça e política de segurança.
- [TESTING.md](./TESTING.md) — o que é testado automaticamente vs. em hardware real.
- [CHANGELOG.md](./CHANGELOG.md).
