# Histórico de versões e correções

Este arquivo registra o que foi entregue, a verificação correspondente e o commit de cada bloco. Os backlogs contêm apenas trabalho aberto; `CONTEXTO.md` e `CONTEXTO_app.md` preservam o histórico cronológico detalhado.

A versão global do repositório está em `VERSION` e segue SemVer (`vX.Y.Z`). Durante o desenvolvimento, as entregas entram em **Não lançado**. No fechamento de um marco verificado, versão, changelog, manifestos Cargo e tag são alinhados no mesmo commit, mediante autorização do autor.

## Não lançado

### BKA-04 — Renders 3D reais de compressores e acessórios via Blender MCP

- **Origem:** pedido explícito do autor por imagens 3D mais realistas e uso dos MCPs de geração/renderização.
- **Skill instalada:** [Capybala BPY Skill](https://github.com/capybala18/capybala-bpy-skill), licença MIT, commit `adf8247`, em `.tools/skills/capybala-bpy-skill`, ligada em `.agents/skills/`.
- **Entrega em 19/11/2026:** cena paramétrica executada pelo MCP `blender-ahuja`, com 181 objetos, 15 materiais, iluminação de estúdio e Cycles. Compressor ZT 75 VSD no envelope catalogado de 2,880 × 1,450 × 2,184 m, vaso vertical, duas torres PSA e dois filtros. Portas, dobradiças, parafusos, venezianas, ventiladores, controlador, bocais e manifolds são geometria, não uma imagem vetorial ou texto-para-imagem.
- **Arquivos:** `figuras_blender/compressores/compressor_zt75_vsd.png`, `conjunto_compressor_acessorios.png` e `acessorios.png`, todos em 1920×1080 e 256 amostras; `compressor_estudio.blend` para edição e `compressor_estudio.glb` para inspeção interativa. Fontes reproduzíveis em `scripts/bl_compressor_estudio.py` e `scripts/bl_exportar_compressor_glb.py`.
- **Verificação:** três PNGs inspecionados; envelope do compressor confirmado por asserções no Blender e por probe dimensional. Corrigidos shaders dependentes do idioma do Blender, escala das caixas, exposição, display e contexto de exportação GLB. O GLB foi exportado com 176 objetos e aberto no visualizador `cad-text-to-cad`.
- **Commit:** este bloco, com a mensagem `feat: renderiza compressor e acessórios em Blender via MCP`.

### BKA-03 — Ilustrações paramétricas realistas dos equipamentos

- **Origem:** pedido do autor e `Backlog_aplicativo.md`.
- **Entrega em 19/11/2026:** substituição dos blocos e cilindros simples da axonométrica por ilustrações próprias de pacotes industriais. Compressores receberam skid, carenagem, juntas de painel, venezianas, controlador e cores ilustrativas por fabricante; vasos e torres receberam cabeçotes arredondados, suportes e acabamento metálico; torres PSA têm manifolds; secadoras por refrigeração/tambor e filtros têm representações distintas. Envelopes, posições, rotações, colisões e DXF permanecem inalterados. Não foram copiadas fotos nem afirmadas posições OEM de portas ou bocais.
- **Revisão externa calibrada:** Gemini Pro não respondeu por créditos esgotados. GLM 5.3 e Deepseek v4.1, via Ollama Cloud, revisaram o plano. Foram aceitas as recomendações convergentes de silhueta, diferenciação por forma, ordenação determinística e declaração dos limites. Não se adotaram sugestões incompatíveis com os dados, como vaso pulmão horizontal ou supressão das dimensões documentadas.
- **Verificação:** `cargo test --workspace` com **102 testes aprovados**; `node --check` e `git diff --check` aprovados. Todos os 14 modelos foram renderizados no Chrome, com rotações 0/90/180/270° e câmera nos quatro quadrantes. A frota de três fabricantes e cinco acessórios ficou sem colisões e sem exceções JavaScript. O botão real exportou PNG 2400×1600, inspecionado junto com as capturas antes/depois nos temas claro e escuro; o contraste do subtítulo foi corrigido e reinspecionado.
- **Commit:** este bloco, com a mensagem `feat: melhora realismo dos equipamentos no layout 3D`.

### BKA-02 — Importação offline genérica e EKF com observações reais

- **Origem:** `Backlog_aplicativo.md`.
- **Entrega em 18/11/2026:** importação local de CSV/JSON nos formatos longo e largo, sem conexão ou SDK do PI; aliases configuráveis, conversões explícitas de unidades, validação de qualidade/timestamps e alinhamento temporal com tolerância. A rota `POST /api/pi/importar/analisar` executa o EKF com as observações importadas e informa NIS, incertezas, histórico e canais ausentes, sem indicadores fixos ou declaração automática de segurança. O diagnóstico multimecanismo usa somente tags compatíveis e informa quando os canais não discriminam as hipóteses.
- **Correções físicas:** `ekf::medicao_2()` passou a ler a entrada HP (`res.nos[3]`) para `T_HP_in`; o snapshot PI teve corrigidos os mapeamentos de sucção LP, descargas LP/HP, saída do aftercooler e PDP. O classificador passou a aceitar snapshots externos e a parear hipóteses pelo sufixo físico da tag.
- **Interface:** formulário de aliases, tolerância e incertezas; prévia normalizada; resultados calculados e erros explícitos. A inspeção visual encontrou e corrigiu o contraste dos cartões e mensagens nos quatro temas.
- **Verificação:** `cargo test --workspace` com **102 testes aprovados** (80 `sim_core`, 16 app/API e 6 `rotor_design`), incluindo parser, aliases, unidades, qualidade, alinhamento, canal de temperatura e sensibilidade a observações distintas. Servidor real respondeu `200` a CSV longo com aliases/conversões e JSON largo, com estimativas EKF diferentes, e `422` para canal obrigatório ausente. No Chrome: exemplo com seis amostras, upload CSV com duas amostras, diagnóstico, prévia e erro por canal ausente; zero exceções JavaScript. `node --check` e `git diff --check` aprovados; capturas inspecionadas nos temas Areia, Claro, Grafite e Escuro.
- **Commit:** este bloco, com a mensagem `feat: importa telemetria offline e calcula EKF com observações reais`.

## v2.0.0 — 2026-11-17

Linha de base do versionamento global, compatível com a versão `2.0.0` já usada pelo workspace Rust. A tag desta linha de base só é criada no novo commit de organização, após autorização explícita; nenhuma versão foi aplicada retroativamente a commits antigos.

### Organização do projeto

- Backlogs ativos separados do histórico de entregas.
- Criados o histórico central em `CHANGELOG.md` e o identificador global em `VERSION`.
- A versão devolvida por `/api/health` passa a vir do manifesto Cargo, em vez de uma string fixa.
- O fluxo de fechamento, versionamento e arquivamento passa a constar nas instruções do repositório.

**Verificação deste bloco:** `cargo test --workspace` com 88 testes aprovados (70 `sim_core`, 12 app e 6 `rotor_design`), incluindo a comparação entre `/api/health`, `CARGO_PKG_VERSION` e `VERSION`. Chamada real a `/api/health` respondeu `status: ok` e `version: 2.0.0`; o servidor temporário foi encerrado. `git diff --check` sem erros e `arquivos_apoio/` sem alterações. O `cargo fmt --check` do workspace continua apontando o baseline de formatação preexistente; somente a linha nova foi ajustada, sem reformatação oportunista.

### Registros históricos migrados

Os registros abaixo foram concluídos antes da criação do versionamento global. Datas, testes e inspeções citados são a **verificação histórica registrada na época**, não uma reexecução destes cenários em 17/11/2026.

#### BKA-01 — Paletas de trabalho com contraste suavizado

- **Origem:** `Backlog_aplicativo.md`.
- **Entrega em 15/11/2026:** temas Areia e Grafite, sem preto ou branco puros, persistidos em `localStorage`. O modo automático escolhe as variantes suaves; canvases 2D/3D e título do PNG acompanham a paleta. Os temas Claro e Escuro originais foram mantidos.
- **Verificação histórica:** 87 testes Rust aprovados, JavaScript validado com `node --check`, persistência após recarga e ausência de exceções confirmadas no Chrome.
- **Commit:** `c3e2819` (`feat: configura frota, utilidades e projeto básico`).

#### B0-01 a B0-08 — Conteúdo e acabamento do Volume 0

- **Origem:** `Backlog_volume0.md`.
- **Entrega em 12/09/2026:**
  - **B0-01:** números complexos, identidade de Euler e fasores, com as condições de linearidade e frequência única.
  - **B0-02:** derivada material e apresentação de equações diferenciais parciais e condições de contorno.
  - **B0-03:** convenção de Einstein, delta de Kronecker, divergência, rotacional e teorema da divergência.
  - **B0-04:** autovalores, autovetores e sua interpretação física.
  - **B0-05:** dois exercícios resolvidos por capítulo, totalizando 18.
  - **B0-06:** séries geométricas, convergência e aplicações.
  - **B0-07:** figura vetorial da capa, representando o percurso Volume 0 → I → II.
  - **B0-08:** consistência dos símbolos gregos, distinguindo ohm como unidade e não como grandeza.
- **Correções de conformidade entregues no mesmo bloco:** `\clearpage` antes dos dez capítulos; listas de figuras e tabelas; remoção das auto-referências de equação; correções de prosa, citações e frases truncadas.
- **Verificação histórica:** 42 páginas, 36 equações, 7 figuras, 7 tabelas e 18 exercícios; três compilações sem erros, overfulls ou referências indefinidas; varredura de auto-referência sem ocorrências e inspeção visual das páginas alteradas.
- **Commits:** `5210d92` (criação do Volume 0) e `7db0080` (implementação do backlog).

#### Edição Completa — marcadores, âncoras e bloqueio de compilação

- **Origem:** `Backlog_edicao_completa.md`.
- **Entrega em 16/09/2026:** pacote `bookmark` para recalcular a hierarquia do outline e âncoras únicas por volume para seções, equações, figuras e tabelas. Volumes 0, I e II passaram a aparecer como entradas irmãs de nível máximo.
- **Correção em 26/09/2026:** o gerador de nomenclatura passou a reconhecer `\section{\textbf{...}}` com chaves aninhadas. O defeito anterior inseria tabelas dentro do argumento da seção em 13 capítulos. O Volume II foi regenerado pelo gerador corrigido; o cabeçalho do Capítulo 9 também voltou à posição correta.
- **Verificação histórica:** três compilações do Volume II e da Edição Completa; ausência de erros, referências indefinidas e labels duplicados além do `page.1` conhecido; baselines de overfull preservados; páginas alteradas e sumário inspecionados; outline conferido com `mutool` e os três volumes no mesmo nível.
- **Commits:** `809c6f6` (hierarquia e âncoras), `6a06bd1` (registro do backlog) e `15fe25e` (correção do bloqueio e regeneração).
- **Não arquivado como concluído:** a escolha do nível das Partes internas do Volume II no outline permanece como decisão aberta em `Backlog_edicao_completa.md`.
