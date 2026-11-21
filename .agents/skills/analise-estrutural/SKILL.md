---
name: analise-estrutural
description: Análise estrutural de peças e componentes mecânicos deste repositório (rotores, eixos, engrenagens, vasos de pressão) — quando usar conta de mão x FEA, propriedades de seção, concentração de tensão, deflexão x folga, fadiga (S-N/Basquin/Miner, Cap. 19 do livro), ferramentas abertas disponíveis na máquina (FreeCAD FEM, CalculiX) e checklist de verificação. Carregar ANTES de avaliar resistência, rigidez ou vida de qualquer peça, de julgar se um desenho é "fraco mecanicamente", ou de rodar/interpretar uma simulação de elementos finitos.
---

# Análise estrutural — peças mecânicas deste repositório

> **Revisão documental (21/11/2026):** documento sincronizado com BKA-07; registros históricos preservados.
> Para o estado atual do projeto, consultar `README.md`, `CONTEXTO_kimi.md` e `CHANGELOG.md` (BKA-07).

Guia para responder "aguenta?", "flete quanto?", "dura quanto?" com evidência.
Complementar à skill `mecanica-equipamentos-rotativos` (que traz os carregamentos
e critérios específicos de máquinas rotativas) e à `cad-rotores-parafuso`
(geometria dos rotores). O livro traz a base teórica: Vol. I Cap. 2 (mecânica
do contínuo) e Cap. 8 (mecânica/engrenagens); Vol. II Cap. 9 (σ_b do dente,
Eq. 9.8) e Cap. 19 (fadiga, Eqs. 19.6–19.10, implementadas em
`aplicativo/compressor_sim/fadiga.py`).

## 1. Escolha do método — conta de mão primeiro

1. **Ordem de grandeza analítica SEMPRE antes de FEA.** Uma viga engastada
   (`δ = qL⁴/8EI`, `σ = Mc/I`) resolve em minutos e dá o número de referência
   que o FEA tem que respeitar. FEA sem estimativa prévia é como aceitar
   achado de revisor externo sem checar a fonte (skill
   `calibracao-revisor-externo`).
2. Conta de mão e FEA divergem mais de ~20–30 % ⇒ parar e investigar qual dos
   dois modelou errado (vínculo, malha, carga, unidade) — nunca "aceitar o
   FEA porque é mais detalhado".
3. FEA só quando a geometria invalida a viga (seção variável, concentração
   local, contato) ou quando a resposta exata importa.

## 2. Checklist mínimo de qualquer análise

Antes de calcular, fechar na forma "Gap/Verificação" (skill `gestao-backlog`):

- **Carregamento**: valor, direção, ponto de aplicação, natureza (estático,
  alternado, choque). Para rotores de parafuso: força de gás radial/axial do
  Δp sobre a área projetada do lóbulo, torque de compressão, peso próprio
  (desprezível em rotores horizontais pequenos), térmico (ΔT → dilatação e
  tensão — em oil-free o rotor opera quente).
- **Vínculos**: onde a peça está apoiada de verdade (mancais como apoios,
  engrenamento como engaste parcial). Vínculo errado é a causa nº 1 de FEA
  que mente.
- **Material**: E, ν, σ_e (escoamento), S-N. Aço de rotor típico: E ≈ 200–210
  GPa; aço cementado de engrenagem (par de sincronismo) ver `constantes.py`
  (`SIGMA_B_ADM_MPA`, C e b_f de Basquin — ASSUMIDOS, sinalizar como tal).
- **Critério de falha declarado antes do número**: escoamento (von Mises ×
  σ_adm), flecha (vs. folga disponível), fadiga (Miner), ou estabilidade
  (flambagem só se esbelto — rotor de parafuso não é).

## 3. Propriedades de seção (o que já foi útil aqui)

- Área, I mínimo de flexão e J polar de uma seção arbitrária saem do polígono
  do perfil (fórmulas de momento de polígono) ou do FreeCAD
  (`Part.Face.Area`, `Face.MatrixOfInertia`/módulo `Part` → propriedades de
  massa). Foi o método usado em 02/11/2026 para comparar macho × fêmea do par
  didático: área 0,56×, I e J ≈ 0,27× da fêmea em relação ao macho — evidência
  numérica de "fêmea mais fraca" sem FEA.
- Rigidez de lóbulo isolado: modelar como balanço engastado na raiz; a
  deflexão escala com ~t⁻³ (espessura) — uma lâmina de 2 mm flete ~3.000× mais
  que um lóbulo de 30 mm sob a mesma carga distribuída. Ordem de grandeza que
  dispensa malha para a conclusão qualitativa.

## 4. Concentração de tensão

- Cuspes e cantos vivos: Kt formalmente "infinito" — a resposta honesta não é
  um número de tensão, é **introduzir raio de concordância ou eliminar o
  cuspe no projeto**. Não reportar σ de cuspe como se fosse dimensionante.
- Raios de concordância na raiz de lóbulos/dentes são o primeiro lugar onde a
  fadiga nasce; perfis industriais de rotor os incluem de propósito (ver skill
  `mecanica-equipamentos-rotativos`, §2).
- Soldas, furos, chavetas: usar tabelas de Kt (Peterson, *Stress Concentration
  Factors*) como referência de conta de mão.

## 5. Deflexão × folga — o critério que manda em rotores

- Em máquina sem contato (oil-free), o dimensionante de rigidez **não é a
  tensão, é a flecha**: a deflexão radial máxima deve ficar bem abaixo da
  folga de projeto (regra prática: fração da folga — folga real oil-free
  ~0,1 mm; ver valores medidos na literatura na skill
  `mecanica-equipamentos-rotativos`, §3). Tensão baixa com flecha alta ainda
  é projeto reprovado.
- Dilatação térmica conta como "deflexão": estimar Δr = α·r·ΔT e somar à
  flecha mecânica antes de comparar com a folga.

## 6. Fadiga

- Cadeia já estabelecida no projeto: curva S-N de Basquin (Eq. 19.8) → dano
  incremental por ciclo (Eq. 19.7) → acúmulo de Palmgren-Miner (Eq. 19.9) →
  RUL (Eq. 19.10). Implementação de referência:
  `aplicativo/compressor_sim/fadiga.py` e `compressor2/crates/sim_core/src/fadiga.rs`.
- Tensão alternada abaixo do limite de resistência ⇒ vida "infinita"
  (comportamento legítimo, não bug — caso real registrado em CONTEXTO_app.md:
  σ_b ≈ 26 MPa ≪ 300 MPa dá RUL de milhões de dias; o projeto usa teto de
  exibição de 30 anos).
- Ciclos de quê: engrenagem/dente = rotações do eixo; lóbulo de parafuso =
  ciclos de pressão por revolução (um pico de Δp por lóbulo por revolução).

## 7. FEA com as ferramentas desta máquina

- **FreeCAD 1.1.1 (snap) com FEM Workbench** — fluxo: material → malha
  (Gmsh/Netgen internos) → vínculos/cargas → solver **CalculiX (ccx)**.
  Verificar se o binário `ccx` está acessível ao snap antes de prometer
  resultado; se não estiver, PrePoMax (CalculiX com GUI) ou Code_Aster via
  container são as alternativas — decidir com o autor.
- **Confinação do snap**: mesma regra do CAD — I/O de arquivo por
  `~/snap/freecad/common/freecad-mcp/io/` (skill `cad-rotores-parafuso`, §1).
- **Convergência de malha**: refinar até a grandeza de interesse variar menos
  de ~5–10 % entre duas malhas; sem isso, o número é decorativo. Refino local
  em raios de concordância, não global cego (custo explode).
- **Malha de sólido loftado**: superfícies de loft helicoidal geram malhas
  ruins; simplificar/defeaturar filetes irrelevantes antes de malhar, e
  preferir segunda ordem (tet10) para tensão em curvatura.
- Exportar STEP da peça isolada (o construtor `cad/pecas/gerar_par_rotores.py`
  já exporta `*_macho.step`/`*_femea.step`).

## 8. Relatório mínimo de uma análise

Toda conclusão estrutural registrada (em resposta ao autor ou em `.md`) traz:
carregamento e vínculo assumidos (com origem), método (analítico × FEA,
tamanho de malha), resultado vs. critério declarado, e a verificação cruzada
(conta de mão × FEA ou duas malhas). Número sem critério declarado não é
conclusão — é o mesmo anti-padrão do "parâmetro ASSUMIDO não sinalizado" do
app.
