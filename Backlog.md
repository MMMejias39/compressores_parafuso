# Backlog — dados e documentos desatualizados

> Revisão: 03/12/2026. Itens abertos, cada um com **Gap** e **Verificação**.
> Backlogs especializados: `Backlog_aplicativo.md`, `Backlog_edicao_completa.md` e `Backlog_volume0.md`.
> Ao fechar, migrar o registro para `CHANGELOG.md` com ID, verificação e commit.

## Itens ativos

- [ ] **LUMA-01 — Corpo inteiro riggado, roupa e gestos de apontar**
  - **Gap:** a Luma atual é um busto 3D recortado; não tem corpo, braços articulados, roupa modelada nem gesto de apontar. A tentativa com a malha CC0 + materiais por região + rotação de vértices foi descartada: braço deformado, roupa "pintada" no corpo e pés sem calçado.
  - **Ferramenta escolhida:** **MPFB 2.0.18** (extensão oficial do Blender, GPL; assets CC0/CC-BY) — gera corpo, rosto, pele, olhos, cabelo, roupas, rig e pesos no viewport, com exportação para Mixamo/GLB. Requer o pacote **MakeHuman system assets**.
  - **Pipeline:** instalar MPFB → carregar o asset pack → mulher morena, olhos verdes, cabelo liso → roupa social → rig Mixamo/Rigify → poses *apontar à esquerda/direita* e *neutra* → render transparente → posicionar à direita, **sem moldura**, mantendo boca por visemas e piscadas.
  - **Verificação:** render de corpo inteiro em 3 poses sem moldura; braços sem deformação; roupa cobrindo tronco/pernas; arquivo servido pelo SPA; screenshot e teste da rota.
  - **Fallback:** [Meshy realistic character generator](https://www.meshy.ai/3d-tools/realistic-character-generator) (GLB riggado), [Ready Player Me](https://readyplayer.me/) / Avaturn (avatar full-body), ou MakeHuman standalone + Mixamo.
  - **Skill a criar:** `personagem-mpfb` em `.agents/skills/` depois de validar o pipeline, com comandos, asset packs, rig e critérios de aceitação.

- [ ] **DOC-01 — Contagem de testes divergente em documentos antigos e ativos**
  - **Gap:** `CONTEXTO_kimi.md`, `CONTEXTO.md` e `SISTEMA_MULTI_MODELOS.md` ainda dizem "26 testes"; o código tem 31 anotações `#[test]` e os READMEs já foram corrigidos.
  - **Verificação:** `grep -rn "26 testes" --include="*.md" .` e `grep -rc "#\[test\]" compressor2/crates --include="*.rs" | awk -F: '{s+=$2} END{print s}'`.
  - **Ação:** atualizar documentos ativos; manter os `CONTEXTO*.md` históricos como estão e registrar a data da correção no changelog.

- [ ] **DOC-02 — Contagem de páginas difere entre `main` e a branch de trabalho**
  - **Gap:** a `main` tem 321 páginas na Edição Completa; a branch local (docs) tem 346. O README da `main` diz 321.
  - **Verificação:** `pdfinfo Enciclopedia_Completa.pdf | grep Pages` em cada branch.
  - **Ação:** ao mergear, atualizar README, capa e tabela de números; conferir `Volume_0`, `Volume_I` e `Volume_II`.

- [ ] **DOC-03 — "26+ tags" sem contagem oficial**
  - **Gap:** README e Tabela 18.1 afirmam 26+ tags, mas o código tem dezenas de literais e a tabela não foi recontada.
  - **Verificação:** contar entradas em `compressor2/crates/sim_core/src/pi_telemetry.rs` e as linhas da Tabela 18.1.
  - **Ação:** fixar a contagem oficial e usar o mesmo número em README, livro e app.

- [ ] **DOC-04 — Galeria sem captura do SPA Rust**
  - **Gap:** a galeria do README tem captura do Streamlit e vistas 3D, mas não a tela do app Rust (`compressor2`).
  - **Verificação:** subir `cargo run --bin compressor2`, abrir `http://localhost:8080` e capturar dashboard/frota.
  - **Ação:** adicionar imagem e legenda; manter as duas capturas.

- [ ] **DOC-05 — Artefatos LaTeX em branches antigas**
  - **Gap:** `.fls` e `.fdb_latexmk` foram removidos da `main`, mas branches antigas podem reintroduzi-los.
  - **Verificação:** `git ls-files | grep -E "\.(fls|fdb_latexmk)$"` deve sair vazio.
  - **Ação:** conferir merges; o `.gitignore` já cobre os padrões.

- [ ] **APP-01 — Apresentação por etapa também no app Rust**
  - **Gap:** o Streamlit já exibe os slides por módulo; a Arena de Treinamento do `compressor2` ainda não tem a apresentação associada.
  - **Verificação:** abrir a aba de treinamento do app Rust e confirmar a ausência.
  - **Ação:** reutilizar o mesmo mapeamento módulo → faixa de páginas e expor no SPA.


- [ ] **OBS-01 — Calibrar as incertezas com certificados reais**
  - **Gap:** as incertezas por unidade e por transporte são premissas ASSUMIDO; o certificado de calibração de cada ponto ainda não é lido.
  - **Verificação:** confrontar `INCERTEZA_POR_UNIDADE` e `TRANSPORTES_PADRAO` com os certificados do ativo piloto.
  - **Ação:** criar tabela de calibração por tag e sobrescrever as premissas.

- [ ] **OBS-02 — Conectar os adaptadores de campo e corporativos**
  - **Gap:** HART, OPC UA, MQTT, Zigbee, Wi-Fi, Modbus, historian, SAP e API estão registrados como previstos, mas sem gateway/conexão real.
  - **Verificação:** `criar_adaptador("opcua").ler([...])` ainda levanta `TransporteIndisponivel`.
  - **Ação:** implementar gateway somente leitura e testar com servidor OPC UA mock.

- [ ] **OBS-03 — Custo de parada por instalação**
  - **Gap:** o custo de parada padrão é zero; o termo de risco fica nulo até o usuário informar o valor.
  - **Verificação:** rodar a aba de observabilidade sem preencher “Custo de parada” e conferir o aviso.
  - **Ação:** cadastrar o valor por ativo/planta e versionar a premissa.

## Histórico

- **APP-00 — Capítulos em apresentação no modo treinamento (Streamlit):** 5 módulos associados às faixas 7–18, 19–25, 26–36, 57–74 e 75–80 da apresentação; slides renderizados em `aplicativo/assets/slides/`; teste `test_trilha_didatica.py`; pendente apenas o equivalente no app Rust (APP-01).
