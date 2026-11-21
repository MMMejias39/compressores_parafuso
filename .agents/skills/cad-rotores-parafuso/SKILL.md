---
name: cad-rotores-parafuso
description: Modelagem CAD paramétrica do par de rotores de compressor de parafuso (macho primário + fêmea por envelope conjugado) via freecad-mcp/Blender neste repositório — geometria correta, proporções de referência (SRM 4:6), ligação com razão de compressão/Vi, e as armadilhas conhecidas de OCC/FreeCAD/Blender medidas neste projeto. Carregar ANTES de modelar rotores, parafusos ou peças mecânicas em FreeCAD/Blender, ou de revisar/alterar qualquer arquivo em cad/pecas/.
---

# CAD — par de rotores de compressor de parafuso

> **Revisão documental (21/11/2026):** documento sincronizado com BKA-07; registros históricos preservados.
> Para o estado atual do projeto, consultar `README.md`, `CONTEXTO_kimi.md` e `CHANGELOG.md` (BKA-07).

Guia especialista para modelar o par de rotores (e peças mecânicas em geral)
deste repositório. Os códigos versionados vivem em `cad/pecas/`; a ponte
FreeCAD é `tools/freecad-mcp/` (registrada no `.mcp.json`). O histórico da
sessão que gerou isto está em `CONTEXTO.md`, entrada de 01/11/2026.

## 1. Ferramentas (ordem de uso)

1. `cad/pecas/gerar_par_rotores.py` — **o construtor didático** (macho land
   40° + flancos radiais ⇒ fêmea com lâminas de ~2 mm e cuspes; rigidez F/M
   ≈ 0,27 — medido 02/11/2026). Nunca reconstruir rotor "à mão" se o
   parâmetro existir como flag: `--C`, `--N1` (fêmea = N1+2), `--R1a`,
   `--R1r`, `--land-deg`, `--twist-macho` (= controla Vi), `--L`, `--folga`,
   `--eixo-d`, `--eixo-l`, `--prefixo`, `--saida`. Auto-lança o FreeCAD;
   aborta se houver interferência 2D ou 3D.
2. `cad/pecas/gerar_par_rotores_demonstrador.py` — **perfil de cara
   industrial** (02/11/2026): macho polar paramétrico (land estreito ±2,5°,
   flancos retos assimétricos 12°/16°, filete por média Hann), fêmea por
   envelope com lóbulos grossos (~23-30 mm, F/M ≈ 2,2). Zero artefatos,
   interferência 2D = 0. É o perfil a usar para ilustrar máquina real.
3. `cad/pecas/gerar_par_rotores_generativo.py` — geração por cremalheira
   (método "N" de Stosic). **EXPERIMENTAL**: condição de engrenamento e
   trocoides de canto provadas, mas restam artefatos de seleção de ramo;
   ver o aviso no docstring do arquivo. Não incluir no espaço de busca de IA
   antes de resolver esses ramos.
4. `cad/pecas/otimizar_perfil.py` — otimização determinística do demonstrador
   polar por hipercubo latino. Usa restrições duras e registra todas as
   avaliações em CSV para futuro surrogate; o 3D é validado só nos candidatos
   escolhidos (`--solidos`), não em cada amostra.
5. `cad/pecas/render_par_rotores.py` — render EEVEE headless do STL do par.
6. MCP `freecad` / `freecad-mechanical` — execução ad-hoc dentro do FreeCAD.
7. MCP `blender-mcp` — cena viva; render didático do que o usuário vê.

**Confinação do snap (erro fatal se esquecido):** o FreeCAD do snap não lê
$HOME arbitrário. Todo arquivo lido/escrito pelo FreeCAD passa por
`~/snap/freecad/common/freecad-mcp/io/` (o construtor já cuida disso).

## 2. Geometria correta do par (validada contra o livro e a literatura)

- **Relação de lóbulos** 4:6 (ar comprimido); 5:6/5:7 em refrigeração.
- **Proporções de referência** (máquina real SRM, IOP Conf. Ser. 1267
  012007): ponta macho ≈ 0,637·C; raiz macho ≈ 0,367·C; ponta fêmea ≈
  C−raiz macho−folga; wrap **300° macho / 200° fêmea**; folga radial real
  ~0,1 mm (didático 1,0–1,5 mm para folga visível).
- **Perfil primário do macho**: land de ponta (arco do círculo de ponta,
  meio-ângulo ~20°) + **flancos retos radiais** + arco de raiz — NUNCA
  lóbulos "bolha" circulares (foi o erro de 01/11: perfis circulares
  penetraram 10,6 mm nos flancos / 29.606 mm³ em 3D).
- **A fêmea é o envelope conjugado do macho**: varredura da família de
  curvas do macho por um período de engrenamento no referencial da fêmea,
  com contra-rotação na razão N1/N2 e condição `N1·θm + N2·θf = const`
  (hélice OPOSTA, torção fêmea = −twist·N1/N2). É o método padrão da
  indústria (Stosic, City University) e o "um rotor é o negativo do outro"
  do Cap. 3 desta obra.
- **Sem contato**: em oil-free o par não toca — timing gears externas
  mantêm a folga (Cap. 3). Interferência > 0 é bug, não "ajuste fino".

## 3. Verificação obrigatória (nesta ordem)

1. **2D**: penetração polígono×polígono = 0 (`verifica_2d` no construtor);
   folga mínima real ~0,3 mm no canto land/flanco (efeito normal de
   envelope — não bug).
2. **3D**: `Shape.common()` volume = 0 no FreeCAD.
3. **Seção**: área da seção do loft em z=L/2 == área do perfil (se não,
   `ruled=False` colapsou a seção — ver armadilha 1).
4. **Render**: inspecionar PNG renderizado (nunca só metadados) — skill
   `qa-compilacao-latex` vale também aqui: *o log limpo não prova render
   correto*.
5. **Animação** (se houver): largura do par em 4+ frames — valor fixo
   anômalo indica pivot errado (armadilha 6).

## 4. Armadilhas medidas neste projeto (não re-aprender do zero)

1. **Loft OCC**: `Part.makeLoft(wires, solid, ruled=False, ...)` colapsa
   ~35% da seção entre seções torcidas. Sempre `ruled=True`.
2. `Shape.fuse(a, b)` posicional interpreta o 2º sólido como tolerância →
   `fuse([a, b])` (forma de lista).
3. **Loft de wire BSpline falha** (`BRep_API: command not done`) e loft de
   wire poligonal custa ~edges×seções (240 arestas × 150 seções ≈ 10 min).
   Ladder de seções (80, 50, 30) já está no construtor; perfis com arcos
   + linhas (macho, 16 arestas) loftam 600 seções em ~1 min.
4. **O addon freecad-mcp processa UMA conexão por vez**: um exec que sobrevive
   ao cliente morto trava a fila; o próximo exec nunca roda e as exportações
   do primeiro podem sobrescrever arquivos com geometria velha (aconteceu em
   01/11). Antes de um exec longo: confirme que nenhum exec anterior está
   pendurado; depois de matar o cliente, REINICIE a instância do addon.
5. `read_factory_settings()` no Blender **mata o servidor do blender-mcp**
   (e um segundo processo Blender não pega a porta — o primeiro fica com
   ela). Para limpar cena, remova objetos individualmente.
6. **Parenting no Blender com geometria offsetada**: `obj.parent = eixo`
   soma o offset do empty ao offset embutido na malha → duplica. Forma
   certa para girar em torno de eixo em `(cx,0,0)`: empty em `(cx,0,0)` +
   `obj.location = (-cx, 0, 0)`.
7. Blender 5.x: nó de shader se acha por `n.type == "BSDF_PRINCIPLED"`,
   NÃO por nome ("Principled BSDF" quebra); Action sem `.fcurves`
   (animação camada-camada — usar `keyframe_new_interpolation_type =
   'LINEAR'` antes de inserir keyframes).
8. STL passado como argumento na linha de comando **não importa** no
   Blender GUI — importar via `bpy.ops.wm.stl_import`.
9. **Geração de perfil por pontos: construir em coordenadas POLARES** (raio
   único por direção) sempre que possível — arcos de concordância em
   cartesiano se sobrepõem angularmente ao arco de raiz e geram zigue-zague
   de pontos (medido 02/11/2026, 444 saltos >0,5 mm). Filete polar = média
   móvel Hann sobre r(θ), sem autointerseção.
10. **Geração por cremalheira (rack)**: a condição de engrenamento é linear
    em θ e validada (ver `gerar_par_rotores_generativo.py`, autoteste), mas
    os flancos mapeiam ramos espúrios além do círculo de ponta (pontos com
    raio 90–4000 mm) — precisa de filtro físico por r1e, e os cantos da
    cremalheira geram o land/filetes via **trocoides** (varredura do canto
    entre os θ dos dois segmentos). Sem seleção de ramo física completa
    (método combinado rotor-rack do "N", patenteado), restam artefatos —
    por isso o perfil de produção do projeto é o demonstrador polar.
11. **Timeout do cliente NÃO cancela o exec** (medido 03/11/2026): o addon
    segue executando e os objetos ficam no NAMESPACE persistente. Antes de
    refazer um exec caro do zero, sonde `globals()` — os sólidos podem estar
    prontos (no caso, macho+fêmea sobreviveram; `common` refeito levou 11 s
    e os exports ~1 min). Timeout de 1800 s é curto para 2 lofts ~200 pts ×
    80 seções + exports (>30 min): dividir em etapas com requisições
    separadas e timeouts longos. Armadilha correlata: `corpo.slice(Z, 0, 0,
    L/2)` gera wire degenerado em z=0 que quebra `Part.Face` — fatiar só em
    z=L/2. Render Blender do STL do par (~180k faces) passa de 14 min:
    rodar em background com folga.

## 5. Ligação com compressão (para ajustes de Vi e estágios)

- **Vi (razão volumétrica interna)** = volume da câmara no fechamento ÷ na
  descarga; controlada por wrap + posição da aresta da porta de descarga.
  π_i ≈ Vi^k — a Vi deve casar com a razão de pressão do estágio ou há
  sub/sobre-compressão (perda do Cap. 5).
- **LP × HP**: LP leva C e L maiores; HP: C ≈ 0,6–0,8·C_LP, folgas menores,
  tipicamente mesmo wrap. Razão de pressão por estágio 3–4.
- Fontes completas: `cad/pecas/README.md` (inventário + referências).

## 6. Otimização de perfil e dataset para IA

- Começar pelo demonstrador polar: poucos parâmetros, fêmea sempre derivada
  por envelope, nenhuma dependência nova. Não usar o gerador experimental por
  cremalheira no loop até seus ramos estarem resolvidos.
- Restrições duras no screening 2D: penetração ≤0,01 mm, folga mínima,
  área livre positiva, J fêmea/macho ≥1,5 e largura mínima do lóbulo. O 3D
  entra apenas para os candidatos selecionados, pois custa ordens de grandeza
  a mais que o 2D.
- Área livre = área da união dos dois furos da carcaça − áreas dos rotores;
  serve para comparar deslocamento estático da seção, não substitui CFD nem Vi.
- Objetivos: vazão ↑, eficiência ↑, sealing line ↓, blow-hole ↓, deflexão ↓,
  manufaturabilidade ↑. Não maximizar sealing line: menor comprimento tende
  a reduzir a área de fuga, com o trade-off de área de vazão documentado por
  Stosic/Patil.
- Separar treino/validação/teste por família de perfil, não por linha aleatória
  do CSV; 2D para muitas amostras, 3D/FEA para validação esparsa.

## 7. Diretrizes permanentes de trabalho neste projeto

- **Contextos especialistas**: histórico e aprendizado ficam em `.md`
  (CONTEXTO.md / CONTEXTO_kimi.md / skills `.agents/skills/*/SKILL.md`),
  não só em memória de sessão — qualquer IA futura deve poder continuar.
- **Certeza < 100% ⇒ procurar skill primeiro**; se não houver skill, buscar
  na Web / artigos técnicos especializados ANTES de construir — e depois
  registrar o aprendizado na skill especialista correspondente (ou criá-la).
- **Commits periódicos, mediante aprovação do autor na hora** (regra de 01/11/2026): propor o commit quando um bloco de trabalho verificado fechar; commitar após o 'sim' do autor. Mensagens em PT-BR, estilo conventional (feat:/fix:/docs:/chore:). **Push só com pedido explícito.**
