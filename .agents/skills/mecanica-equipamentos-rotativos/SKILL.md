---
name: mecanica-equipamentos-rotativos
description: Mecânica de máquinas rotativas, com foco no compressor de parafuso duplo oil-free desta obra — anatomia do airend, perfis de rotor (SRM assimétrico, Sigma, N), regras práticas de projeto medidas na literatura (folga ~d/800, a/d, L/D, deflexão × folga), engrenagens de sincronismo, mancais, rotordinâmica e normas (API 619/617, ISO 10440-1, ISO 20816). Carregar ANTES de avaliar, projetar ou revisar qualquer componente de máquina rotativa, e ANTES de julgar se um desenho de rotor/elemento está correto ou equivocado.
---

# Mecânica de equipamentos rotativos

> **Revisão documental (21/11/2026):** documento sincronizado com BKA-07; registros históricos preservados.
> Para o estado atual do projeto, consultar `README.md`, `CONTEXTO_kimi.md` e `CHANGELOG.md` (BKA-07).

Guia especialista de máquinas rotativas deste repositório — em particular o
trem de parafuso duplo oil-free do Volume II. Complementar à skill
`cad-rotores-parafuso` (como GERAR a geometria) e `analise-estrutural`
(como CALCULAR resistência/rigidez); esta traz **o que é correto em projeto de
máquina** — para julgar desenhos e decisões contra a prática industrial, não
só contra a geometria. O livro cobre: Vol. II Caps. 3 (componentes), 5
(estágio, Vi), 8 (transmissão), 9 (rotores e folgas), 11 (mancais), 18
(instrumentação).

## 1. Anatomia do airend (parafuso duplo oil-free)

- Par de rotores helicoidais (macho motor + fêmea) **sem contato**: a
  sincronia é garantida pelas **engrenagens de sincronismo (timing gears)**
  externas. Em máquina oil-flooded o macho aciona a fêmea por contato dos
  lóbulos e não há timing gear (o óleo lubrifica e sela).
- Mancais radiais + axiais nos dois eixos (a carga axial do Δp é grande e tem
  direção conhecida: sucção → descarga), selos de eixo, carcaça com portas de
  sucção/descarga cuja aresta fixa a Vi efetiva junto com o wrap.
- Fluxo de projeto industrial consagrado (Stosic/City University; fluxo
  "Geometry → Performance → Force → Deflection" dos artigos de Purdue/ICEC):
  perfil → desempenho termodinâmico → forças nos rotores → **verificação de
  deflexão**. Nenhum perfil está "pronto" antes de passar pela verificação de
  deflexão contra a folga.

## 2. Perfis de rotor — o que existe e o que a indústria usa

- **Simétrico circular (Lysholm antigo)**: lóbulos "bolha" — abandono histórico
  (blow-hole grande). Neste repositório já causou o erro de 01/11/2026
  (interferência 10,6 mm); skill `cad-rotores-parafuso` §2 proíbe.
- **SRM assimétrico** (Svenska Rotor Maskiner, def. Rinder 1979): padrão de
  mercado para ar — arcos excêntricos + cicloides distintos nos lados de
  pressão/retorno; land de ponta de **poucos graus**; **lóbulo fêmea com ponta
  arredondada e espessa** e raiz com concordância — é assim de propósito,
  porque a fêmea é o elo fraco (ver §3).
- **Sigma (Kaeser)** e **"N" (GHH RAND / City University)**: mesma filosofia
  (geração por envelope com primário otimizado; "N" nasceu de otimização
  sistemática em Stosic et al.).
- Combinações: 4:6 (ar, padrão desta obra), 3:4 e 5:6/5:7 (refrigeração —
  mais lóbulos ⇒ rotores mais rígidos e raiz maior, mas menos vazão unitária
  e blow-hole menor; Wennemar/TAMU: poucos lóbulos ⇒ raiz pequena ⇒ eixo
  menor ⇒ mais deflexão e tensão).
- **Julgando um desenho**: um perfil "de verdade" tem (1) lands de ponta
  estreitos, (2) fêmea com ponta arredondada/espessa, (3) concordâncias na
  raiz, (4) cuspe/blow-hole minimizado no lado de alta pressão. Fêmea com
  lâminas finas terminando em cuspe afiado (o caso do nosso modelo didático
  com land de 40°: ~2 mm de espessura, ponta sem land) é geometricamente
  conjugada válida, mas **não representa perfil industrial** — registrar essa
  distinção sempre que o desenho for usado para ilustrar máquina real.

## 3. Regras práticas medidas na literatura (usar como envelope de sanidade)

- Folga de projeto entre rotores/carcaça: **~d/800** (Folkers et al., SRM
  4:6) — para d ~ 125 mm dá ~0,15 mm; oil-free real ~0,1 mm (skill CAD §2).
- Distância de centros: **a/d_macho ≈ 0,785** (mesma fonte). Nosso modelo:
  C=100, d_ponta macho=127 ⇒ a/d = 0,787 — dentro.
- L/D: 1,0–1,8 típico (até ~2,3 em casos especiais); deflexão da fêmea cresce
  fortemente com L/D (tese CFD/UFSCar: "variation of female rotor deflection
  with L/D ratio").
- **A fêmea é sempre o rotor mais flexível** (mais lóbulos, mais finos) e a
  deflexão de ambos cresce com o Δp (acoplamento termo-estrutural, Li 2020) —
  em oil-free isso define o limite de rigidez antes do limite de tensão
  (skill `analise-estrutural` §5).
- Potência entra predominantemente pelo macho; a fêmea transfere só a parcela
  de reação (em oil-free, cada eixo recebe sua parcela via engrenagem).

## 4. Transmissão e rotordinâmica

- Timing gears: dimensionadas por fadiga de flexão de dente (σ_b, Eq. 9.8 do
  livro; curva S-N de Basquin ASSUMIDA no app — sinalizar) e de contato
  (pitting, AGMA). Precisão alta — qualquer erro angular vira variação de
  folga entre os rotores.
- Velocidade crítica lateral: operar com margem de separação da 1ª crítica
  (regra usual ±20–25 %); torcional do trem motor–engrenagem–rotores (Eq.
  8.10 do livro). Em parafuso de velocidade fixa abaixo da 1ª crítica (rotor
  rígido), a verificação é simples; com VSD, varrer a faixa inteira.
- Vibração: ISO 20816-3 **exclui** compressores rotativos de deslocamento
  positivo — o livro já decidiu: critérios via API 619/OEM/linha de base
  (Caps. 1 e 18). Não citar 7,1 mm/s genérico (achado Manus, encerrado).

## 5. Normas e fontes verificadas

- **API 619 / ISO 10440-1** — compressores rotativos de deslocamento positivo
  (a norma do airend desta obra). **API 617** — centrífugos (não aplicável
  aqui). **API 670** — sondas de proximidade. **ISO 1217 + Amd 1:2016** —
  ensaio/FAD. **AGMA 2001** — engrenagens. **ASME VIII** — vasos (fora do
  airend; skill `analise-estrutural`).
- Literatura base (verificada nesta sessão, 02/11/2026):
  - Stosic, Smith, Kovacevic, *Geometry of Screw Compressor Rotors and Their
    Tools* (City University) — método de envelope conjugado.
  - Artigos Purdue e-Pubs/ICEC — fluxo Geometry→Performance→Force→Deflection.
  - Wennemar, *Dry Screw Compressor Performance and Application Range*
    (TAMU) — trade-off lóbulos × raiz × deflexão.
  - Folkers et al. (uni-due) — SRM 4:6, a/d=0,785, L/d=1,7, folga d/800.
  - Rinder (1979) — definição do perfil assimétrico SRM.
- Bibliografia ampliada (pesquisa de 14/11/2026):
  - Stosic & Hanjalic (1996), *General Method for Screw Compressor Profile
    Generation* — geração combinada rotor-cremalheira e undercut do lado de
    alta pressão; referência primária para corrigir o gerador experimental.
  - Patil et al. (2022), *Contribution of modern rotor profiles to energy
    efficiency of screw compressors* — entre bons perfis modernos, trocar só
    as curvas alterou ~0,3–0,5 % no caso comparado; otimizar o conjunto, não
    procurar ganho grande por cosmética geométrica.
  - Patil (2023), tese *Research in Profiling and Development of a New Screw
    Rotor Profile* — homotopia, experimentos e desgaste relativo da ferramenta.
  - Wu & Fong (2008), *Normal-Rack Generation Method* — mesma hob para
    diferentes hélices e espessura de dente ligada à deflexão.
  - Holmes (2004), inspeção de pares — medir distribuição de folga, backlash e
    erro de transmissão, não só perfil/passo/divisão.
  - Bizzarri et al. (2022), fresamento flank CNC de 5 eixos com ferramenta
    cônica comercial — alternativa moderna de fabricação.
- Certeza < 100 % em número novo (folga, a/d, L/D, rpm, material) ⇒ confirmar
  na fonte primária antes de usar, e registrar aqui (regra do AGENTS.md).


## 6. Layout de pacotes e utilidades

- Todo equipamento que ocupa espaço no arranjo precisa de envelope e posição:
  pacotes compressores, vasos pulmão e torres de secagem. Separadores já
  integrados ao pacote não devem ser contados novamente como vasos externos.
- Água de resfriamento pode ter coletores comuns de alimentação e retorno, com
  ramais e isolamento por pacote. Isso não define diâmetro, classe ou routing;
  esses dados exigem projeto e P&ID.
- Não criar coletor de óleo lubrificante compartilhado entre pacotes ou OEMs. Em
  parafuso oil-free, a câmara de compressão é isenta de óleo, mas mancais e
  engrenagens de sincronismo usam o circuito local previsto pelo fabricante.
  Reservatório, bomba, filtro, resfriador e retorno seguem o P&ID específico.
- Não ligar todos os vasos indistintamente ao mesmo coletor. No trem deste
  projeto: compressores → coletor de ar úmido → torres PSA em paralelo →
  coletor de ar seco → vaso pulmão. Outras filosofias exigem fluxograma próprio.
- Rotas em tela/DXF para estudo de alocação são esquemáticas, não isométricos de
  fabricação. Dimensões preliminares de vasos e afastamentos devem ser marcadas
  como premissas editáveis até o projeto do vaso e o manual da variante.
- Consulta de monitoramento não pode reconfigurar a frota. Quantidade ativa,
  cartões, seletor de ativos e resumo devem usar a mesma resposta do backend.
- Filosofia “X de Y”: somar FAD apenas das unidades em serviço; a reserva
  permanece monitorada, mas não acumula horas/dano enquanto parada. Em frota
  mista, não usar FAD média nem a capacidade instalada para aceitar a demanda.
- Uma secadora PSA tem duas torres alternadas e conta como uma secadora. Secagem
  comum deve atender à demanda e ser comparada à FAD ativa; secadora por trem
  deve cobrir a FAD do compressor correspondente, inclusive a reserva.
- Vasos pulmão podem ser comuns ou por trem. Volume geométrico não define
  autonomia sem faixa de pressão e perfil de demanda. Ligações e coletores no
  layout/DXF devem refletir a distribuição configurada.


## 7. Seleção de compressores e tratamento de ar (15/11/2026)

- Requisitos vêm antes da carteira: demanda/pico, pressão, qualidade ISO, PDP,
  perdas, margem e autonomia. Em PSA, a vazão dos compressores inclui a purga;
  não fixar percentual comercial sem a variante e o controle do OEM.
- Refrigerante: família FD documentada com PDP +3 °C sob condições de referência;
  não selecionar para requisito negativo sem outra tecnologia. Adsorção CD+ usa
  duas torres; MD/MDG/ND usam tambor rotativo e calor da compressão, sem criar
  duas torres no layout. MDG documenta PDP −40 °C e ausência de purga; MD usa
  −25 °C. Tambor por calor da compressão requer compressor isento de óleo
  compatível e verificação da combinação térmica.
- Filtro UD+ tem capacidade nominal a 7 bar(e); corrigir pela tabela do fabricante
  (0,38 a 1,50 de 1 a 16 bar) e interpolar entre pontos. Envelope do corpo não
  inclui o espaço de substituição do elemento, que deve entrar no detalhamento.
- Volume de reserva isotérmico: `V = Q_rede × t/60 × p_abs/Δp`. Em unidades de
  Q [m³/min], t [s] e pressões [bar], usar `V = Q×t/60×1,01325/Δp`; indicar a
  hipótese e não acrescentar margem oculta. Sem tempo e faixa de pressão, informar
  apenas volume geométrico.
- FAD em m³/min ×60 é só conversão aritmética para m³/h; não rotular como Nm³/h
  normalizado sem conferir as condições de referência da fonte/ISO 1217.
- Fontes primárias verificadas: brochuras Atlas Copco ZR/ZT, G, CD+/BD+/XD+,
  MD/ND/MDG, FD e Compressed Air Filters; tabelas Kaeser CSG/DSG/FSG na página
  oficial de compressores isentos refrigerados a ar. O catálogo cobre 0,24–50,70
  m³/min. Dados devem permanecer ligados a `catalogo/*.json`, com data de consulta
  e distinção entre fabricante, distribuidor e portal de manual.
- Pacotes de secadora e filtro entram no layout como retângulos; vasos e torres
  como cilindros. Renderizar não pode reconstruir ou sobrescrever posições
  ajustadas manualmente. Mudança de rotação exige nova verificação de colisões.
