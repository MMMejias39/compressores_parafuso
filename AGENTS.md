# AGENTS.md — instruções para agentes de IA neste repositório

> **Revisão documental (02/12/2026):** documento sincronizado com BKA-12; registros históricos preservados.
> Para o estado atual do projeto, consultar `README.md`, `CONTEXTO_kimi.md` e `CHANGELOG.md` (BKA-12).

*(Qualquer agente — Kimi Code, Qwen Code, Codex, GLM, DeepSeek, Sabiá ou
outro — começa por aqui. Documento em PT-BR, que é o idioma do projeto.)*

## O que é este repositório

Coleção *Enciclopédia de Máquinas Rotodinâmicas* (Volumes 0, I, II em LaTeX)
+ simulador Python (`aplicativo/`) + implementação Rust (`compressor2/`) +
CAD paramétrico de rotores de parafuso (`cad/pecas/`).

## Leia antes de trabalhar

1. `README.md` — visão geral do ecossistema.
2. `CONTEXTO_kimi.md` — ponto de entrada de sessão: convenções, estado
   atual, postura esperada (vale para qualquer IA, apesar do nome).
3. `CONTEXTO.md` (livros) / `CONTEXTO_app.md` (apps) — histórico cronológico;
   ler o fim.
4. Skills do projeto em `.agents/skills/` — **carregue a skill do domínio
   antes de mexer nele**:
   - `redacao-tecnica` — prosa/equações dos volumes `.tex`
   - `qa-compilacao-latex` — compilar e verificar documentos LaTeX
   - `gestao-backlog` — levantar/fechar itens de backlog
   - `calibracao-revisor-externo` — tratar achados de revisores externos
   - `cad-rotores-parafuso` — CAD FreeCAD/Blender dos rotores
   - `analise-estrutural` — resistência/rigidez/fadiga de peças, conta de mão × FEA
   - `mecanica-equipamentos-rotativos` — prática industrial de máquinas rotativas
     (perfis de rotor, folgas, deflexão, normas) — julgar desenhos de rotores
   - `desenho-tecnico-mecanico` — engenharia e representação de figuras 2D/3D:
     vistas, cortes, cotas, hierarquia visual e validação no PDF
   - `capybala-bpy-skill` — modelagem/renderização Blender com QA geométrico,
     materiais procedurais, iluminação e revisão da imagem (fonte externa MIT,
     `.tools/skills/capybala-bpy-skill`)
   - `developing-with-streamlit` — app Python Streamlit

## Regras permanentes

- **Commits periódicos, mediante aprovação do autor na hora** (regra de
  01/11/2026): propor o commit quando um bloco de trabalho verificado
  fechar; commitar após o "sim" do autor. Mensagens em PT-BR no estilo
  conventional (`feat:`, `fix:`, `docs:`, `chore:`). **Push só com pedido
  explícito.**
- **Backlogs só com trabalho aberto.** Ao implementar, fechar o item no arquivo
  de origem com sua verificação. Ao concluir o bloco, transferir o registro para
  `CHANGELOG.md` com ID, origem, data, verificação e commit; manter decisões em
  aberto separadas de itens executáveis. Não reescrever os contextos cronológicos.
- **Versão global SemVer.** `VERSION` é a referência legível da versão `vX.Y.Z`
  de todo o repositório; `CHANGELOG.md` registra entregas em `Não lançado` até o
  fechamento do marco. PATCH corrige/documenta, MINOR acrescenta bloco funcional
  compatível e MAJOR introduz incompatibilidade. Em cada marco versionado,
  sincronizar `VERSION`, `CHANGELOG.md`, `compressor2/Cargo.toml`, `Cargo.lock` e
  a versão exposta pela API no mesmo commit. Criar tag anotada `vX.Y.Z` somente
  após verificação e aprovação do autor na hora; push da tag só com pedido explícito.
- **Certeza < 100% ⇒ procurar skill primeiro**; se não houver, buscar na
  Web / artigos técnicos especializados ANTES de construir, e registrar o
  aprendizado na skill especialista depois.
- Manter histórico e aprendizado nos `.md` de contexto (CONTEXTO.md,
  CONTEXTO_app.md, skills) — outras IAs continuam o trabalho a partir deles.
- Livro: compilar `pdflatex` 3× e inspecionar visualmente (`pdftoppm`) o que
  mudou. App Python: `aplicativo/venv/bin/pytest tests/`. App Rust:
  `cargo test --workspace`. Ao alterar a montagem realista de GLBs, rodar
  `node scripts/validar_glb_realista.mjs` e o percurso Chrome documentado em
  `CONTEXTO_kimi.md`; não validar somente a existência dos arquivos.
- Nunca editar `Enciclopedia_Completa.tex` à mão (gerado); nunca reativar as
  funções `fig_rotores()`/`fig_psa()` de `scripts/gen_figuras.py`.
- `arquivos_apoio/` não se toca sem pedido explícito do autor.

## Ferramentas MCP do projeto

- `freecad` / `freecad-mechanical` (`tools/freecad-mcp/`, portas
  9877/9878) — CAD paramétrico; staging de arquivos via
  `~/snap/freecad/common/freecad-mcp/io/` (snap strict não lê $HOME).
- `freecad-robust` / `freecad-neka` — servidores externos em
  `.tools/mcp/venvs/`; ambos usam a porta 9875, então não iniciar suas pontes
  simultaneamente. O Robust usa XML-RPC e pareamento no perfil versionado do snap.
- `blender-ahuja` (porta 9876) / `blender-sandra` (headless) — cena viva ou
  automação em lote; não iniciar dois servidores para a mesma instância do Blender.
- `cad-text-to-cad` — viewer e fluxos `cad` locais; telemetria desativada.
- `blender-mcp` — cena Blender viva (GUI aberta).
