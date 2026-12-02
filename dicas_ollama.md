# DICAS OLLAMA — Ambiente de IA local/cloud do projeto

> **Revisão documental (02/12/2026):** documento sincronizado com BKA-12; registros históricos preservados.
> Para o estado atual do projeto, consultar `README.md`, `CONTEXTO_kimi.md` e `CHANGELOG.md` (BKA-12).
_Gerado em 12/09/2026. **Revisado em 12/09/2026 pelo Kimi K2.7 Code**,
**reverificado em 13/09/2026**, **reverificado de novo em 26/09/2026** e
**item 5 implementado em 27/09/2026** (cada item conferido por busca direta
nos arquivos `.tex`; ver o estado individual abaixo)._

> **Reverificação de 26/09/2026** (mesma sessão que corrigiu o bloqueio do
> `compressores.tex` registrado em `Backlog_edicao_completa.md`): itens 2, 3,
> 4 e 5 seguem em **0 ocorrências** — nenhuma sessão entre 13/09 e 26/09
> tocou essas lacunas. O item 6 ganhou uma nuance real: `UKF`/`Unscented`
> agora **é mencionado em prosa** no Cap. 20 (linha ~3385, ao lado do MHE já
> registrado), mas ainda sem equacionamento próprio — ver a atualização no
> próprio item 6 abaixo.

> **27/09/2026:** item 5 implementado — Objetivos de Aprendizagem e
> Exercícios Resolvidos nos nove capítulos da Parte II (Caps. 19–27), com
> dois ajustes de escopo decididos com o autor antes de escrever (ver o
> próprio item 5 abaixo e `CONTEXTO.md`). Itens 2, 3, 4 e 7 seguem pendentes,
> sem mudança desde 26/09/2026.

> **15/11/2026:** fechada **somente** a subparte **hierarquia de fidelidade**
> do item 6, com a nova Subseção 23.9 de `compressores.tex` (frente BK-14).
> As demais subpartes do item 6 (validação contra dados reais; latência/
> sincronização; UKF/MHE sem equação) e os itens 2, 3, 4 e 7 seguem como
> estavam — nada além dessa subparte foi tocado. Verificação em
> `CONTEXTO.md`, "Hierarquia de fidelidade no Cap. 23 (15/11/2026)".

> **02/12/2026:** os itens **2 e 4 foram implementados em 22/11/2026 pelo
> BKA-10** (Tabela 1.1 em `compressores.tex:181` e Glossário de Notação em
> `compressores.tex:5737`) e tiveram o status corrigido neste arquivo.
> Seguem pendentes os itens **3** e **7**; o item **6** continua parcial
> (validação contra dados reais e UKF/MHE sem equação). O item 1 recebeu a
> contagem de páginas atual do Volume I (94) sem alterar o registro histórico
> de 12/09/2026.

## 1. Ambiente disponível (Aliware M16 — 8 GB VRAM + 32 GB RAM)
- **Roteador automático:** `~/bin/ai "pergunta"` (escolhe modelo por qualidade → velocidade → disponibilidade, com fallback). `ai status` mostra a matriz; `ai rota "pergunta"` mostra a cadeia. *(Verificado: existe em `~/bin/ai`.)*
- **Locais (100% GPU, sem quota):** `gemma4-e4b-mtp` (multimodal, 64K ctx, 172 tok/s), `llama3.1:8b` (49), `qwen2.5-coder:7b` (53), `qwen2.5:7b` (52).
- **Cloud via conta Ollama:** `glm-5.3-flash:cloud` (multimodal, 1M ctx, 2,8 s), `glm-5.3:cloud` (coding fronteira, 2,7 s), `deepseek-v4.1-flash:cloud` (9,4 s), `kimi-k2.7-code:cloud` (4,2 s).
- **CLIs pagas:** `claude` (Fable 5.1 — topo em coding/agentic) | `gemini` (créditos esgotados) | `qwen-cli` (config quebrada; **ausente do PATH** na verificação de 12/09).
- Ex.: `ollama run glm-5.3-flash:cloud "revise este capítulo: $(cat cap.tex)"`.

## 2. Benchmark aplicado (questão de raciocínio; correta = 156 km)
- ✔️ Corretos: glm-5.3 (2,7 s), glm-5.3-flash (2,8 s), kimi (4,2 s), deepseek (9,4 s), claude (5,0 s), gemma4 (21 s incl. load; 172 tok/s).
- ❌ Errados (locais): qwen2.5 (96 km), qwen2.5-coder (225 km), llama3.1 (210 km).
- **Implicação para o projeto:** tarefas de raciocínio/escrita longa → cloud; edição LaTeX simples → local.

## 3. Correções solicitadas (priorizadas — material avaliado 6,0/10)

> Estado em 13/09/2026: **(1) resolvida**; **(6) parcial**; **(2)–(5), (7) e
> (8) pendentes** — cada uma reverificada por busca direta no `.tex`, não por
> leitura de registro anterior. O método de verificação está anotado em cada
> item, para que a próxima sessão possa repeti-lo em segundos.

1. **~~[teorias.tex + Volume_I_Fundamentos.tex] Duplicação~~ → RESOLVIDO (12/09/2026).** `teorias.tex`, `theorias.tex` (duplicata com "h") e `teorias.pdf` foram removidos do repositório (commits `a32859f`/`e21349d`); `Volume_I_Fundamentos.tex/pdf` é o volume canônico de fundamentos (87 páginas em 12/09/2026; **94 páginas em 02/12/2026**, 25 referências). Não há mais duplicação a consolidar.
2. **~~[compressores.tex] Ponte pedagógica: no Cap. 1, inserir tabela "Capítulo do método → capítulos de fundamentos exigidos" e prever leituras prévias~~ → IMPLEMENTADO (22/11/2026, BKA-10).** A Subseção 1.4 "Pré-Requisitos e Mapa de Leitura" (`compressores.tex:181`) traz a Tabela 1.1 com os pré-requisitos por parte nos Volumes 0 e I, além da nota sobre a lacuna de fundamentos probabilísticos; os Capítulos 19–24 receberam o parágrafo "Leitura prévia". A pendência de 13/09/2026 (`grep` com 0 ocorrências) está encerrada; o Volume 0, criado depois daquele registro, entrou na tabela.
3. **[compressores.tex] Antecipar o método:** adicionar "Parte 0 — Trilha Rápida do Gêmeo Digital" (10–15 pág.) antes do Cap. 19, com o ciclo completo (sensores → modelo físico → PIML → calibração → detecção → atuação). *(**Pendente, reverificado em 13/09/2026**: `grep -i "trilha rápida\|PARTE 0"` retorna **0 ocorrências**.)*
4. **~~[compressores.tex] Apêndice A — Glossário de notação unificado: tabelas símbolo/definição/unidade cruzando termodinâmica × mecânica × ML~~ → IMPLEMENTADO (22/11/2026, BKA-10).** O "Glossário de Notação" (`compressores.tex:5737`) reúne 13 colisões reais de símbolo entre domínios (α, β, δ, ε, θ, μ, ρ, σ, τ, φ, k, f e a família λ/Λ/ℓ) e a resolução adotada em cada caso, com `\section*`, `\phantomsection` e `\addcontentsline` no padrão do Índice de Símbolos. Foi mantido como seção, não como apêndice; o **Glossário de Anglicismos** continua sendo item distinto.
5. **~~[compressores.tex] Objetivos de aprendizagem no início de cada capítulo (2–4 bullets) + exercícios resolvidos por capítulo da Parte II~~ → IMPLEMENTADO (27/09/2026), com dois ajustes de escopo decididos com o autor.** Os Objetivos de Aprendizagem e os Exercícios Resolvidos ficaram restritos aos nove capítulos da Parte II (Caps. 19–27), não aos 27 capítulos de `compressores.tex` inteiro; e os exercícios são resolvidos *inline* em cada capítulo — mesmo padrão do Volume 0 —, não num apêndice de gabarito separado como o texto original deste item sugeria. 18 exercícios ao todo (2 por capítulo), verificação em `CONTEXTO.md`, "Objetivos de Aprendizagem e Exercícios Resolvidos na Parte II". Isso também atende a recomendação 2 do parecer Manus. Os itens 3 e 7 seguem pendentes; 2 e 4 foram implementados pelo BKA-10 em 22/11/2026.
6. **[compressores.tex] Completar o ciclo do DT:** adicionar seções sobre sincronização de dados/latência, estimação de estados (observador/Kalman), quantificação de incerteza, validação do gêmeo contra dados reais e hierarquia de fidelidade (surrogate × alta fidelidade). *(**PARCIAL, reverificado em 26/09/2026** — este item deixou de ser pendente por inteiro:*
   - *✅ **Estimação de estados**: coberta pelos Caps. 21 e 28 (EKF, EKF com estado aumentado).*
   - *✅ **Quantificação de incerteza**: ganhou subseção própria — "Quantificação de Incerteza (UQ)", `compressores.tex:3431` — mais a propagação GUM da Eq. 25.3.*
   - *⚠️ **UKF/MHE como evolução do EKF** (achado novo em 26/09/2026, número de linha aproximado após a correção do bloqueio): o Cap. 20 (~linha 3385) já explica em prosa por que o UKF e o MHE (do-mpc, Cap. 27.4) seriam a evolução natural do EKF — mas **nenhum dos dois tem equação própria** nem implementação de referência; segue sendo uma lacuna de equacionamento, só que não mais "0 menções" como registrado em 13/09.*
   - *⚠️ **Sincronização de dados/latência**: aparece só como bullet no pipeline de ingestão (`:2988`) e em menções esparsas; sem seção própria.*
   - *❌ **Validação do gêmeo contra dados reais**: 0 ocorrências (reconfirmado 26/09/2026).*
   - *✅ **Hierarquia de fidelidade** (surrogate × alta fidelidade): **IMPLEMENTADA em 15/11/2026**. Era 0 ocorrências da expressão até 26/09/2026 (`surrogate` aparecia em outro contexto, só como justificativa do PIML). Ganhou subseção própria — "Hierarquia de Fidelidade: Modelo Reduzido, Substituto e Alta Fidelidade", Subseção 23.9 de `compressores.tex`, antes dos Exercícios Resolvidos do Cap. 23 — com critério de seleção entre os três níveis (modelo físico reduzido da Parte I, substituto PIML, alta fidelidade/dado real), latência e custo computacional de cada um, critérios de aceitação (erro de validação por região do envelope, resíduo físico reportado, incerteza propagada pelo Cap. 25), detecção de extrapolação fora do envelope de treino, exigência de alta fidelidade ou dado real para decisão de projeto e de segurança (Tabela 28.2 categoria (iv) e janela saudável da Seção 28.1) e o comportamento de retorno/bloqueio quando algum critério falha. Sem equação nova e sem referência bibliográfica nova. Verificação: `grep -i "hierarquia de fidelidade" compressores.tex` → ocorrências na Subseção 23.9; compilação 3× com 0 erros, 0 referências/citações indefinidas, 0 labels duplicados e 36 overfulls (baseline).*
   *Ou seja: resta uma lacuna real (validação contra dados reais) e duas parciais (latência, UKF/MHE sem equação).)*
7. **[apresentacao_compressores.tex] Acessibilidade:** adicionar texto/narração aos slides que hoje dependem só de figuras. *(**Pendente, reverificado em 02/12/2026**: a apresentação derivada continua com 24 páginas (23 `\begin{frame}`) e 10 `\includegraphics`, nenhum com descrição textual associada; não há `\note{}`. O deck de treinamento modular de 113 slides tem a mesma lacuna, com 96 imagens e 0 notas de narração.)*
8. **[organização] Mover `Gemini_ajuste.pdf`** para `arquivos_apoio/` (não é material de ensino). *(**RESOLVIDO em 13/09/2026** — movido para `arquivos_apoio/` com `git mv`, preservando o histórico.)*

## 4. Regras de edição
- Idioma PT-BR; manter estilo LaTeX existente; **não quebrar a compilação** — rodar `latexmk -pdf <arquivo>.tex` (ou `pdflatex` em 3 passagens) após cada bloco de edições e conferir 0 erros.
- **Rótulos e sumário:** nunca editar o `.toc` manualmente — ele é regenerado automaticamente pelo LaTeX; ao renomear seções ou mover blocos, basta recompilar (duas passagens no mínimo) e conferir os avisos de referência no `.log`. Preservar rótulos `\label{}` existentes; novos rótulos seguem o padrão `prefixo-capitulo-numero` (ex.: `eq:v1-c4-10`, `fig:v0-c8-1`).
- **Sem marcas de IA** em texto, comentários ou metadados dos `.tex`/`.pdf` — verificação permanente do projeto.
- **Commits:** apenas o descrito, em português, estilo conventional (`feat:`, `fix:`, `docs:`, `chore:`); verificação final sempre por clone fresco lendo os blobs (`git cat-file -p origin/main:<arq> | md5sum`), pois leituras locais de objeto se mostraram não confiáveis nesta máquina (ver `CONTEXTO.md`, "Aprendizados operacionais").
