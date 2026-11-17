# Histórico de versões e correções

Este arquivo registra o que foi entregue, a verificação correspondente e o commit de cada bloco. Os backlogs contêm apenas trabalho aberto; `CONTEXTO.md` e `CONTEXTO_app.md` preservam o histórico cronológico detalhado.

A versão global do repositório está em `VERSION` e segue SemVer (`vX.Y.Z`). Durante o desenvolvimento, as entregas entram em **Não lançado**. No fechamento de um marco verificado, versão, changelog, manifestos Cargo e tag são alinhados no mesmo commit, mediante autorização do autor.

## Não lançado

Nenhuma alteração posterior à linha de base registrada nesta seção.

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
