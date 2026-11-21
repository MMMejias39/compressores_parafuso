# Backlog — Aplicativo Rust `compressor2`

> **Revisão documental (21/11/2026):** documento sincronizado com BKA-07; registros históricos preservados.
> Para o estado atual do projeto, consultar `README.md`, `CONTEXTO_kimi.md` e `CHANGELOG.md` (BKA-07).

Este arquivo contém somente itens pendentes ou em andamento, cada um com evidência atual e verificação executável. Decisões ainda não tomadas ficam em seção separada.

As entregas concluídas são transferidas para `CHANGELOG.md`, com ID, origem, verificação e commit. O histórico cronológico detalhado permanece em `CONTEXTO_app.md`.

## Itens ativos

Nenhum item aberto registrado neste arquivo em 21/11/2026. Candidatos mencionados em contextos ou relatórios antigos só entram aqui depois de verificação direta, conforme a skill `gestao-backlog`.

## Decisões em aberto

Nenhuma decisão registrada neste arquivo.

## Histórico

- **BKA-07 — Sincronização de todos os documentos Markdown:** documentos ativos atualizados e nota de revisão inserida nos 48 arquivos Markdown textuais versionados em 21/11/2026; um OpenDocument binário com extensão `.md` foi preservado; conteúdo histórico mantido; migrado para `CHANGELOG.md`. Commit deste bloco: `docs: atualiza todos os documentos Markdown do repositório`; push autorizado pelo autor.
- **BKA-06 — Cena 3D realista da frota e catálogo internacional:** 22 modelos de 12 fabricantes, 17 GLBs locais, modo Realista ligado à frota editável e correção do buffer combinado; verificado em 21/11/2026 no Chrome com as 12 marcas, acessórios e tecnologias de secagem, 103 testes Rust e 125 Python; migrado para `CHANGELOG.md`. Commit deste bloco: `9daadcc` (`feat: integra frota internacional à visualização 3D realista`).
- **BKA-05 — Integração dos renders ao aplicativo, livro e treinamento:** rotas `/renders` e `/vendor`, GLB interativo no app, três PNGs e downloads, figura 6.2 no Volume II e slide 94/113; verificado em 19/11/2026 com 103 testes Rust e documentos compilados; migrado para `CHANGELOG.md`. Commit deste bloco: `9daadcc` (`feat: integra frota internacional à visualização 3D realista`).
- **BKA-04 — Renders 3D reais de compressores e acessórios via Blender MCP:** Capybala BPY Skill instalada; cena paramétrica, três PNGs Full HD, `.blend` e GLB verificados e apresentados no visualizador em 19/11/2026; migrado para `CHANGELOG.md`. Commit deste bloco: `feat: renderiza compressor e acessórios em Blender via MCP`.
- **BKA-03 — Ilustrações paramétricas realistas dos equipamentos:** implementado e verificado em 19/11/2026, com os 14 modelos, rotações, câmera e PNG real; migrado para `CHANGELOG.md`. Commit deste bloco: `feat: melhora realismo dos equipamentos no layout 3D`.
- **BKA-02 — Importação offline genérica e EKF com observações reais:** implementado e verificado em 18/11/2026, incluindo API real e navegador; migrado para `CHANGELOG.md`. Commit deste bloco: `feat: importa telemetria offline e calcula EKF com observações reais`.
- **BKA-01 — Paletas de trabalho com contraste suavizado:** implementado em 15/11/2026 e migrado para `CHANGELOG.md` em 17/11/2026; commit `c3e2819`.
