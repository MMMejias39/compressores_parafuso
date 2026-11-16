# Backlog — Aplicativo Rust `compressor2`

Itens de melhoria do aplicativo, com verificação executável e status no próprio
arquivo. O histórico cronológico permanece em `CONTEXTO_app.md`.

### BKA-01 — Paletas de trabalho com contraste suavizado
- **Onde é exigido:** seletor de tema e folha de estilo de
  `compressor2/crates/app/src/main.rs`, usados em todas as fases do projeto e
  durante sessões prolongadas de monitoramento.
- **Gap (evidência de 15/11/2026):** inspeção do seletor encontrou somente
  `light`, `dark` e `auto`; o tema claro usa `#ffffff` e `#f8fafc`, e o escuro
  usa `#0b1329`, `#0f172a` e `#f8fafc`. O autor relatou desconforto com os dois
  modos e pediu mais opções sem preto/branco puros.
- **Ação:** acrescentar paletas clara e escura suavizadas, persistentes em
  `localStorage`, manter os modos originais e fazer `auto` escolher as variantes
  suaves conforme a preferência do sistema. Incluir também os canvases 2D/3D.
- **Verificação:** `node --check` no JavaScript extraído; selecionar cada tema
  no Chrome, recarregar e confirmar persistência, contraste legível, fundos dos
  canvases e ausência de exceções JavaScript; `cargo test --workspace` verde.
- **Prioridade:** P3 — conforto e acessibilidade visual de uso contínuo, sem
  alterar os cálculos ou o fluxo funcional.
- **Status:** implementado (15/11/2026) — temas Areia e Grafite adicionados,
  persistência após recarga confirmada, canvases e título do PNG ajustados à
  paleta; 87 testes Rust aprovados, JavaScript sem exceções no Chrome.
