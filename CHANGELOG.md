# Histórico de versões e correções

> **Revisão documental (02/12/2026):** documento sincronizado com BKA-12; registros históricos preservados.
> Para o estado atual do projeto, consultar `README.md`, `CONTEXTO_kimi.md` e `CHANGELOG.md` (BKA-12).

Este arquivo registra o que foi entregue, a verificação correspondente e o commit de cada bloco. Os backlogs contêm apenas trabalho aberto; `CONTEXTO.md` e `CONTEXTO_app.md` preservam o histórico cronológico detalhado.

A versão global do repositório está em `VERSION` e segue SemVer (`vX.Y.Z`). Durante o desenvolvimento, as entregas entram em **Não lançado**. No fechamento de um marco verificado, versão, changelog, manifestos Cargo e tag são alinhados no mesmo commit, mediante autorização do autor.

## Não lançado

### BKA-15 — Revisão de layout, aparência e sequenciamento do aplicativo Rust

- **Origem:** pedido do autor por uma avaliação e ajuste da interface até o padrão de usabilidade, aparência e sequenciamento de informações.
- **Auditoria:** capturas via Chrome DevTools Protocol em 1600, 1280, 1024 e 768 px, nas nove abas, nos cinco temas, com medição de `scrollWidth`/`clientWidth`, contraste calculado por luminância e console de erros.
- **Correções de layout:** a navegação de nove abas tinha largura mínima de 966 px e estourava o conteúdo em telas menores; passou a usar rótulos curtos (nome completo em `title`/`aria-label`), uma linha a partir de 1024 px e quebra controlada em 768 px. A faixa “Projeto Básico” deixou de ter `min-w-max` e passou a quebrar em vez de cortar o link final; fica oculta fora das abas de projeto. A barra lateral virou gaveta abaixo de 1280 px, com botão hambúrguer, fundo escurecido, fechamento por `Esc` e botão de fechar. Cabeçalho, seletor de tema (agora um `select`), cartões de KPI e grids de treinamento/trilha foram reorganizados para 1024/768 px.
- **Sequenciamento:** a faixa de projeto agora marca a fase correta em cada aba (antes ficava presa na fase anterior), o estado inicial abre no Dashboard com a fase 6 ativa e a troca de aba reseta o scroll do conteúdo. O Modo Treinamento ganhou a sequência explícita 1 (observação) → 2 (leitura e hipótese) → 3 (formulário e parecer), com cartões de orientação na entrada.
- **Aparência e acessibilidade:** corrigidos o `η` que era transformado em `Η` por `text-transform`, o rótulo ambíguo do PDP (agora “PDP da rede (pós-secador)”), textos claros sobre painéis que ficam claros no tema Areia, botões coloridos com texto escuro e o contraste dos cinco temas. Foram adicionados link “Pular para o conteúdo”, foco visível, `aria-current` nas abas, `aria-label` nos sliders, `aria-modal` no painel Modo Aula e fundo de diálogo.
- **Suporte de execução:** a porta passou a ser configurável por `COMPRESSOR2_PORT` (padrão 8080) e o launcher ganhou `--restart`, útil quando uma instância antiga ainda ocupa a porta.
- **Verificação:** `cargo test --workspace` com **114 testes aprovados**; nenhuma aba apresentou overflow horizontal em 1024/768 px; zero falhas de contraste nas nove abas nos temas Areia e Grafite e no Dashboard nos cinco temas; zero exceções/erros de console nas capturas; as telas de Dashboard, Frota, Layout, Treinamento, Modo Aula e a gaveta lateral foram inspecionadas visualmente. O processo de teste na 8081 foi encerrado ao fim da auditoria. Uma instância antiga na 8080, iniciada fora do sandbox, precisa ser encerrada pelo usuário com `./iniciar.sh --restart`.
- **Commit:** pendente de aprovação do autor.

### BKA-14 — Serviço systemd de usuário para o app Rust

- **Origem:** pedido de 02/12/2026 para o servidor subir com a sessão, já que o sandbox do agente não mantém processos entre chamadas.
- **Entrega:** `compressor2/iniciar.sh` ganhou `--instalar-servico` e `--remover-servico`. A unidade `~/.config/systemd/user/compressor2.service` usa binário e `WorkingDirectory` absolutos, `Restart=on-failure`, `RestartSec=3` e `WantedBy=default.target`; a instalação roda `daemon-reload`, `enable --now` e mostra o `status`, e a remoção desabilita, apaga a unidade e recarrega. `--stop` e `--status` passam a reconhecer o serviço. `compressor2/README.md` documenta o fluxo e o `journalctl`.
- **Verificação:** `bash -n`; geração da unidade com `HOME` temporário e `systemctl` simulado — caminhos absolutos corretos e chamadas `daemon-reload`, `enable --now` e `status`; `--remover-servico` apagou a unidade; `./iniciar.sh` voltou a subir, responder `{"status":"ok","version":"2.0.0"}` e parar pelo PID; `git diff --check` sem erros. O `enable` real não foi executado neste ambiente porque o systemd de usuário não é acessível no sandbox.
- **Commit:** este bloco, com a mensagem `feat: adiciona serviço systemd de usuário para o app Rust`.

### BKA-13 — Launcher local do aplicativo Rust

- **Origem:** retomada de 02/12/2026; o sandbox do agente encerra os processos ao fim de cada chamada (`bwrap --unshare-pid --die-with-parent`), então o servidor precisa ser iniciado pelo terminal do usuário.
- **Entrega:** `compressor2/iniciar.sh` com `--stop`, `--status` e `--instalar-atalho`; usa `target/release/compressor2` ou `target/debug/compressor2`, compila com `cargo build --bin compressor2` se nenhum existir, espera `GET /api/health`, registra PID/log em `target/` e abre o navegador quando há sessão gráfica. `compressor2/Compressor2.desktop` tem caminho absoluto e fica fora do git, mesma convenção de `aplicativo/iniciar_simulador.desktop`; `--instalar-atalho` gera a versão correta em `~/.local/share/applications/`.
- **Documentação:** `compressor2/README.md` e `README.md` passam a citar o launcher; `.gitignore` ignora o `.desktop` específico da máquina.
- **Verificação:** `./iniciar.sh` subiu e respondeu `{"status":"ok","version":"2.0.0"}`; `--status` repetiu o health check; `--stop` encerrou o PID e a porta 8080 ficou fechada; `--instalar-atalho` gerou o `.desktop` correto com `HOME` temporário; `bash -n` e `git diff --check` sem erros.
- **Commit:** este bloco, com a mensagem `chore: adiciona launcher local do aplicativo Rust`.

### BKA-12 — Sincronização de estado e documentação do aplicativo

- **Origem:** retomada de 02/12/2026, após o BKA-11, a pedido do autor: fechar as divergências documentais e, em seguida, atualizar a documentação do aplicativo.
- **Divergências fechadas:** (i) os blocos BKA-08 a BKA-11 não constavam em `CONTEXTO.md`/`CONTEXTO_app.md`, que terminavam em 21/11; (ii) contagens congeladas — Volume 0 de 36 para **37 equações**; Volume I de 87 para **94 páginas**; Volume II de 227 para **232 páginas**, de 228 para **236 equações** (233 no corpo + 3 no apêndice) e de 36 para **37 figuras**; (iii) o `dicas_ollama.md` ainda dava os itens 2 e 4 como pendentes, embora o BKA-10 os tivesse entregado em 22/11; (iv) o `melhorias_gemini.md` dizia que o UKF "não é mencionado", contradizendo o próprio cabeçalho; (v) a documentação do app não citava `fadiga.py` nem `trilha_didatica.py` e descrevia o Modo Treinamento com 2 sub-abas, quando ele tem 3; (vi) o docstring de `cenarios_falha.py` dizia 56 mecanismos, mas a Tabela 28.2 tem 59 (49 restantes, não 46).
- **Contextos:** `CONTEXTO.md` recebeu a entrada de BKA-09/BKA-10/BKA-11 no livro e no treinamento (22/11/2026); `CONTEXTO_app.md` recebeu BKA-08 (Modo Aula) e BKA-11 (exergia nos dois apps), além desta sessão. Nenhuma entrada histórica foi reescrita.
- **Documentação do aplicativo:** `aplicativo/README.md` ganhou `fadiga.py` e `trilha_didatica.py` na estrutura e a descrição das 3 sub-abas do Modo Treinamento; `GUIA_CODIGO.md` ganhou as seções de `fadiga.py` (Miner/Basquin + GP, Eqs. 19.6–19.10), `trilha_didatica.py` (módulos, quizzes e progresso) e `cenarios_falha.py`, e a seção de frota passou a citar o RUL por fadiga; `IMPLEMENTACAO.md` e `MANUTENCAO.md` foram sincronizados. O docstring de `cenarios_falha.py` foi corrigido de 56 para **59 mecanismos** (49 restantes), alinhado à Tabela 28.2. `README.md`, `AGENTS.md`, `CONTEXTO_kimi.md`, `SISTEMA_MULTI_MODELOS.md`, `dicas_ollama.md` e `melhorias_gemini.md` receberam as contagens e os status corrigidos.
- **Verificação:** contagens medidas na fonte — `pdfinfo` com 42/94/232/352 páginas, 37 labels `eq:v0`, 236 labels `eq:s` (233 no corpo + 3 no apêndice) e 37 labels `fig:`; `venv/bin/pytest tests/ -q` com **130 passed**; `AppTest` com o Modo Treinamento ativo sem exceções (21 abas, 6 subcabeçalhos incluindo a Arena); as 5 abas abertas no Chrome headless via CDP com **0 exceções e 0 erros de console**; `git diff --check` sem erros. Nenhum arquivo `.tex`, teste ou lógica de simulação foi alterado; a única mudança em código foi o docstring de `cenarios_falha.py`.
- **Commit:** este bloco, com a mensagem `docs: sincroniza estado e documentação do aplicativo`.

### BKA-11 — Cascata de exergia por componente no livro e nos dois aplicativos

- **Origem:** frente B1 da proposta de otimização exergética aprovada pelo autor (sessão de 22/11/2026) — o pilar exergia do objetivo declarado para o aplicativo.
- **Livro (22/11/2026):** nova Subseção 17.6 "Cascata de Exergia por Componente e Eficiência Exergética" com as Equações 17.7 (ψ do ar úmido por kg de ar seco, avaliando a ψ da Eq. 17.3 como gás ideal com o c̄p da Eq. 10.8 e o constante gasoso R_ar(1+w/0,622) da Eq. 10.6), 17.8 (exergia de fluxo no nó), 17.9 (balanço de destruição por componente) e 17.10 (identidade telescópica Σİ = Ẇ_el − Ė_G, que torna computável a η_ex da Eq. 17.4); Tabela 17.2 com o balanço dos 8 componentes (filtro de admissão, LP, intercooler, HP, aftercooler, separador, secador PSA, motor/transmissão) e a fonte física dominante de cada destruição; três simplificações declaradas (exergia química da umidade negligenciada; calor rejeitado à água contado como destruído; purga/condensado como perda do componente). A numeração física exigiu renumerar a equação em caixa da Diretriz de 17.7 para 17.11, com labels e `\eqref` reencadeados (label = número exibido em todos).
- **Aplicativo Python:** novo módulo `compressor_sim/exergia.py` (funções puras citando as Eqs. 17.7–17.10, reusando `cp_umido`/`R_AR`/`CP_AR`, kwargs `t0`/`p0` para o ambiente ajustável), seção "⚡ Cascata de Exergia" no Dashboard com gráfico da destruição ordenada, métricas η_ex e İ_total, e a classe `TestExergia` com 5 testes (ψ≈0 no estado morto; consistência da Eq. 17.10 ≤ 2%; η_ex ∈ (0,1); destruições não negativas; monotonicidade sistêmica com fouling).
- **Aplicativo Rust:** novo módulo `sim_core::exergia` espelhado, campo aditivo `"exergia"` na resposta de `/api/simular` (consumidores antigos intactos), seção "⚡ Grassmann — exergia por componente (Eq. 17.9)" no Dashboard com barras horizontais ordenadas e cartões "η_ex (Eq. 17.4)" e "İ_total (Eq. 17.10)", e 5 testes espelhados incluindo o de paridade.
- **Paridade Python × Rust:** bit a bit no cenário de referência — η_ex = 0,67876, İ_total = 13,6546 kW, Ė_G = 28,8511 kW, Ẇ_el = 42,5057 kW e as 8 destruições idênticas (maior: secador PSA 5,2287 kW pela purga; depois intercooler 2,7711 e aftercooler 2,0240 kW).
- **Verificação:** Volume II compilado 3× — 232 páginas, 0 erros, 0 referências indefinidas, 0 labels duplicados, baseline de 36 overfulls preservado (máx. 2,01 pt); varreduras de aspas (24/24) e hardcode de equação (18/18) sem regressão; páginas 116–118 inspecionadas com `pdftoppm`; Edição Completa regenerada e compilada 3× — 352 páginas, baseline de 38 overfulls, subseção presente no outline (`mutool`); `venv/bin/pytest tests/ -q` com **130 passed** e `AppTest` sem exceções; `cargo test --workspace` com **114 passed** (85 `sim_core`, 18 app, 6 `rotor_design` — inclui os 5 de exergia com a paridade ±0,5%); `node --check` no bloco de script extraído; no Chrome, `/api/simular` devolveu o campo `exergia`, a seção Grassmann renderizou com as 8 barras ordenadas (PSA dominante) e os cartões η_ex = 67,9% e İ_total = 13,66 kW, com o layout vizinho intacto; servidor encerrado ao fim. Documentos de status (README, `compressor2/README.md`, `aplicativo/README.md`, `GUIA_CODIGO.md`, `SISTEMA_MULTI_MODELOS.md`, `CONTEXTO_kimi.md`) sincronizados com as contagens 130/114.
- **Commit:** `e5386a3` (`feat: implementa cascata de exergia nos aplicativos Python e Rust`) e `73ae3a2` (`docs: adiciona a cascata de exergia ao Volume II e sincroniza status`).

### BKA-10 — Ponte pedagógica e Glossário de Notação no Volume II

- **Origem:** proposta de melhorias para o objetivo de ensino (sessão de 22/11/2026); itens 2 e 4 pendentes de `dicas_ollama.md` e lacuna de notação registrada nos contextos.
- **Entrega em 22/11/2026:** nova Subseção 1.4 "Pré-Requisitos e Mapa de Leitura" com a Tabela 1.1 (pré-requisitos de leitura por parte nos Volumes 0 e I) e nota explícita declarando a lacuna de fundamentos probabilísticos com remissão a `\cite{simon}`; parágrafo "Leitura prévia" nos Caps. 19–24, posicionado após os Símbolos do capítulo e antes dos Objetivos de Aprendizagem; nova seção "Glossário de Notação" após o Glossário de Anglicismos, com longtable de 13 colisões reais de símbolo entre domínios (α, β, δ, ε, θ, μ, ρ, σ, τ, φ, k, f e a família λ/Λ/ℓ) e a resolução adotada em cada caso, com `\section*` + `\phantomsection` + `\addcontentsline` + `\markboth` no padrão do Índice de Símbolos.
- **Verificação:** Volume II compilado 3× — 230 páginas, 0 erros, 0 referências indefinidas, 0 labels duplicados, baseline de 36 overfulls preservado (máx. 2,01 pt); varreduras de aspas retas (24/24) e hardcode de equação (18/18) sem regressão contra o snapshot; Tabela 1.1, Leitura prévia dos Caps. 19/21 e as duas páginas do glossário inspecionadas com `pdftoppm`; Edição Completa regenerada por `scripts/gerar_edicao_completa.py` e compilada 3× — 350 páginas, baseline de 38 overfulls preservado, "Glossário de Notação" presente no outline conferido com `mutool`.
- **Commit:** `10104e2` (`docs: reforça didática do Volume II e da apresentação de treinamento`).

### BKA-09 — Módulo de fabricantes declarado no deck mestre da apresentação

- **Origem:** proposta de melhorias (sessão de 22/11/2026); fragilidade estrutural verificada: `08_fabricantes.tex` era incluído por `\input` aninhado dentro de `07_consolidacao.tex`, invisível ao mestre.
- **Entrega em 22/11/2026:** módulo 07 dividido em `07a_consolidacao.tex` (revisão, oficina comercial, clínica preditiva) e `07b_consolidacao.tex` (prática avançada, avaliação, gabaritos e encerramento); deck mestre passa a declarar os 12 módulos na ordem da agenda (`07a` → `08_fabricantes` → `07b`); tabela de módulos de `treinamento.md` atualizada.
- **Verificação:** apresentação compilada 3× — 113 páginas, 0 erros, 0 overfull, ordem de seções do `.toc` idêntica à anterior com "Comparação de fabricantes" na p. 91; páginas 1 e 91 inspecionadas com `pdftoppm`.
- **Commit:** `10104e2` (`docs: reforça didática do Volume II e da apresentação de treinamento`).

### BKA-08 — Currículo T1/T2/T3 e Modo Aula no aplicativo Rust

- **Origem:** proposta de melhorias para o objetivo de aprendizagem (sessão de 22/11/2026).
- **Entrega em 22/11/2026:** catálogo compartilhado `catalogo/curriculo.json` com três trilhas — T1 Operação & Manutenção (ativa, 6 módulos amarrados ao curso real e à trilha didática), T2 Engenharia de Sistemas de Ar Comprimido (9 módulos, livro+aplicativo) e T3 Gêmeo Digital & ML Aplicado (9 módulos, pré-requisito T2) — cada módulo com referências exatas de capítulo, aba/fase/rotas do aplicativo, material do curso e critério de conclusão; módulo `sim_core::curriculo` com structs tipadas, catálogo embutido por `include_str!` e validações (contagens 6/9/9, pré-requisitos e abas/fases em conjuntos válidos); rota `GET /api/curriculo`; painel "Modo Aula" na interface com seletor de trilhas, cartões por módulo com chip de estado, barra de progresso, checkbox "Concluído" e navegação "Abrir no app" (`setTab` + `irParaFase`), com persistência em `localStorage` (`aula_concluidas`, `aula_trilha`).
- **Verificação:** `cargo test --workspace` com **109 testes aprovados** (85 `sim_core`, 18 app, 6 `rotor_design`), incluindo 5 validações do catálogo e o teste da rota; JS novo sem backticks e sem a sequência `"#`, sintaxe conferida com `node --check` no bloco extraído; no Chrome, `/api/curriculo` respondeu `200` com as três trilhas, o painel abriu com T1 ativa e T2/T3 planejadas, a troca para T3 mostrou 9 checkboxes e progresso 0/9 → 1/9 após marcar um módulo, a recarga da página preservou trilha ativa e módulo concluído via `localStorage`, o botão "Abrir no app" destacou a fase 6 do projeto básico, e o coletor de exceções instalado na página não registrou nenhum erro; captura do painel inspecionada.
- **Commit:** `dcd25fb` (`feat: adiciona currículo de trilhas e modo aula ao aplicativo`).

### BKA-07 — Sincronização de todos os documentos Markdown

- **Origem:** pedido explícito e reiterado do autor para atualizar todos os `.md` após a entrega e o push da biblioteca 3D internacional.
- **Entrega em 21/11/2026:** auditoria dos 49 arquivos `.md` versionados. Os documentos ativos receberam o estado atual de 22 modelos/12 fabricantes, 17 GLBs, 103 testes Rust e 125 Python, além das orientações de validação e do fluxo realista da frota. Todos os 48 documentos Markdown textuais receberam uma nota de revisão datada apontando para `README.md`, `CONTEXTO_kimi.md` e `CHANGELOG.md`.
- **Limites da revisão:** o conteúdo histórico e as decisões anteriores foram preservados. `arquivos_apoio/referências extras para as fórmulas.md` é um OpenDocument binário, como já registrado na versão `(convertido).md`; não recebeu texto para evitar corrupção. A versão convertida foi atualizada. Nenhum código, dado ou documento LaTeX foi alterado.
- **Verificação:** cobertura de 48/48 arquivos Markdown textuais com a nota, uma exceção binária confirmada pela assinatura `PK`, varredura de números congelados nos documentos ativos e `git diff --check`; sem testes adicionais por se tratar exclusivamente de documentação.
- **Commit:** este bloco, com a mensagem `docs: atualiza todos os documentos Markdown do repositório`; push autorizado junto ao bloco.

### BKA-06 — Cena 3D realista da frota e catálogo internacional

- **Origem:** o autor pediu a biblioteca no painel superior do aplicativo, integrada à configuração da frota, e ampliou o escopo para fabricantes chineses, europeus e de outros continentes.
- **Catálogo em 21/11/2026:** 22 modelos de 12 fabricantes, com país de origem opcional no Rust/Python e fontes documentais por item. Além de Atlas Copco, Kaeser, Ingersoll Rand e Gardner Denver, entraram Denair e Kaishan (China), Hanbell (Taiwan), ELGi (Índia), Hitachi (Japão), CompAir (Reino Unido), Boge (Alemanha) e Schulz (Brasil).
- **Biblioteca 3D:** 17 GLBs próprios em `figuras_blender/compressores/modelos/`: 12 referências de fabricante e cinco tipos de acessórios, gerados por `scripts/gerar_modelos_marcas.mjs` com Blender MCP, dimensões conferidas e fatores PBR explícitos. São ilustrações paramétricas ajustadas ao envelope selecionado, não réplicas OEM nem desenhos de montagem.
- **Integração:** o painel 3D superior alterna **Esquemático/Realista**. `compressor2/assets/layout-realista.js` monta localmente a cena da composição atual, com compressores, posições, rotações, vasos, filtros e torres/pacotes de secagem; o download entrega o GLB combinado. O `model-viewer` e os ativos continuam locais.
- **Correção do bloqueio:** a junção inicial criava vários buffers sem URI, embora o chunk BIN pertença somente ao buffer 0. O validador encontrou 4.294 intervalos/referências inválidos, origem do `RangeError: Invalid typed array length: 1200` e da tela branca. A montagem passou a usar um único buffer, offsets absolutos nos `bufferViews` e alinhamento de 4 bytes; falhas do visualizador agora produzem mensagem explícita.
- **Verificação:** `scripts/validar_glb_realista.mjs` aprovou os 17 arquivos de origem e a cena combinada (1.485 nodes, 4.640 accessors, 31.166.028 bytes). No Chrome, `scripts/validar_layout_realista_chrome.mjs` abriu cada uma das 12 marcas e a frota com 12 compressores + 5 acessórios; validou câmera, edição de X/rotação, retorno ao esquemático e PSA/tambor/refrigeração, com zero exceções, erros de console ou HTTP 400+. Capturas individuais e da frota foram inspecionadas. **103 testes Rust e 125 Python aprovados**; `node --check` e `git diff --check` sem erros.
- **Commit:** `9daadcc` (`feat: integra frota internacional à visualização 3D realista`).

### BKA-05 — Integração dos renders ao aplicativo, livro e treinamento

- **Origem:** o autor apontou que os arquivos soltos não constituíam funcionalidade integrada e pediu uso também no livro e no treinamento.
- **Aplicativo em 19/11/2026:** o servidor Rust passou a servir os PNGs, `.blend` e GLB em `/renders` e o componente `@google/model-viewer` 4.4.0 em `/vendor`. A área **Render 3D** do Layout exibe o GLB interativo, três renders Full HD e downloads, identificados como referência paramétrica, não como cena gerada da frota atual. O componente e sua licença Apache 2.0 estão incorporados localmente, sem CDN ou links temporários.
- **Livro e treinamento:** a Figura 6.2 entrou no Capítulo 6 com o conjunto compressor/vaso/PSA/filtros e seus limites de representação. O módulo de fabricantes recebeu um slide de leitura visual, agora 94/113. `treinamento.md` registra a origem própria e os limites. A Edição Completa foi regenerada pelo script, nunca editada manualmente.
- **Verificação:** **103 testes Rust aprovados**. No Chrome: GLB carregado com HTTP 200, três imagens abertas, rotação do modelo e downloads validados, zero exceções JavaScript. Todos os 14 materiais do GLB têm fatores PBR explícitos após correção no pipeline. Volume II compilado 3× com 227 páginas e 36 overfulls no baseline; Edição Completa com 346 páginas e 38; apresentação com 113 slides e zero overfull hbox/vbox após ajuste do cronograma. Figuras e páginas inspecionadas por `pdftoppm`.
- **Commit:** `9daadcc` (`feat: integra frota internacional à visualização 3D realista`).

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
