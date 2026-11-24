# DESIGN.md — Sistema de design do Vetra

Referência visual principal: a interface interna do aplicativo desktop do Linear (não o
site comercial) — sidebar compacta, superfícies monocromáticas, bordas finas, alta
densidade de informação sem poluição visual. O Vetra usa os mesmos princípios, com
identidade de cor própria; nenhum logotipo ou elemento proprietário do Linear foi
copiado.

## Tokens

Definidos em `src/styles/tokens.css` como propriedades CSS customizadas semânticas,
redefinidas por tema (`:root` = escuro, `:root[data-theme="light"]` = claro, e a mesma
paleta clara sob `@media (prefers-color-scheme: light)` para o modo "automático"), e
expostas ao Tailwind v4 via `@theme inline` — ou seja, uma classe como `bg-surface` ou
`text-secondary` resolve para o tema ativo em tempo real, sem rebuild e sem duplicar
classes por tema.

### Paleta — tema escuro (padrão do projeto)

| Token | Valor | Uso |
|---|---|---|
| `--color-bg` | `#1E1F23` | Fundo da janela |
| `--color-sidebar` | `#202125` | Sidebar e title bar |
| `--color-surface` | `#26272B` | Cards, painéis, linhas de tabela |
| `--color-surface-hover` | `#303136` | Hover / item selecionado |
| `--color-surface-active` | `#34353A` | Item de navegação ativo |
| `--color-border` | `#34353A` | Bordas de 1px |
| `--color-primary` | `#EDEEF0` | Texto principal |
| `--color-secondary` | `#92949D` | Texto secundário |
| `--color-tertiary` | `#6B6D76` | Texto terciário / desabilitado |
| `--color-accent` | `#8585E8` | Ação primária, foco, item ativo |
| `--color-success` | `#63BE91` | Estados positivos |
| `--color-danger` | `#E16C70` | Estados de erro / destrutivos |
| `--color-warning` | `#D9A441` | Avisos (ex.: bateria baixa, "experimental") |

### Paleta — tema claro

Derivada da mesma estrutura semântica, não é uma inversão mecânica: o acento e as cores
de estado foram escurecidos (`#8585E8` → `#5B56D8`, `#63BE91` → `#1A8F61`, `#E16C70` →
`#C8383F`) para manter contraste AA sobre fundo branco, em vez de usar as mesmas
luminosidades do tema escuro.

### Tipografia, espaçamento, forma

- Fonte: Inter Variable, hospedada localmente via `@fontsource-variable/inter` (o app
  funciona offline — nenhuma fonte é buscada de uma CDN).
- Corpo de texto: 13px (`--text-base`). Títulos de seção: 18–20px. Ícones Lucide: 14–18px.
- Sidebar: 220px fixos.
- Bordas: sempre 1px, cor `--color-border`.
- Raio: 4–10px (`--radius-xs` a `--radius-lg`), nunca maior — evita a estética "SaaS
  genérico" de cantos muito arredondados.
- Espaçamento: múltiplos de 4px (escala `--spacing` do Tailwind v4).
- Transições: 100–180ms, `ease-out`.
- Números (bateria, DPI, contadores): `font-variant-numeric: tabular-nums` via a
  utilitária `.tabular-nums`, para não "dançar" largura ao atualizar.

### Movimento reduzido

Respeitado em duas camadas: `@media (prefers-reduced-motion: reduce)` (preferência do
SO) e um atributo manual `[data-reduced-motion="true"]` no `<html>`, controlado pela
página Configurações (`useMotionStore`) para quem quer desativar animações sem mudar a
configuração do sistema operacional inteiro.

## O que evitamos deliberadamente

Gradientes decorativos, glassmorphism, neon, cards gigantes com sombra pesada, títulos
enormes, emojis como ícone de interface, badges em excesso, e qualquer componente que
pareça um template genérico de SaaS. Sombras existem só em elementos de sobreposição
reais (menus, paleta de comandos) via `--shadow-elevated`/`--shadow-overlay`, nunca em
cards estáticos da página.

## Componentes implementados

`TitleBar`, `Sidebar` + `DeviceStatus`, `AppShell`, `CommandPalette` (Ctrl+K, navegação
por teclado, respeita movimento reduzido), `PageHeader`, `EmptyState`, `StubPage` (usado
pelas páginas ainda não implementadas, para manter consistência visual mesmo onde a
funcionalidade real ainda não existe).
