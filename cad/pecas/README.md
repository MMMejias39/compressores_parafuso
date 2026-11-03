# Par de rotores de parafuso — modelos paramétricos (CAD)

Diretório do modelo CAD didático do par de rotores do elemento compressor
(*airend*), gerado por engenharia de perfil conjugado e mantido para ajuste
de taxas de compressão, derivações LP/HP e projetos futuros.

## Ferramentas (códigos-fonte versionados)

| arquivo | função |
|---|---|
| `gerar_par_rotores.py` | **Construtor paramétrico didático**: perfil macho (land de ponta 40° + flancos radiais) + fêmea por **envelope conjugado**; sobe o FreeCAD via freecad-mcp, constrói os sólidos (loft helicoidal `ruled`), verifica interferência 2D **e** 3D (= 0) e exporta STEP/STL/FCStd + figura do corte. Fêmea sai com lâminas finas (~2 mm) — limitação do primário didático |
| `gerar_par_rotores_demonstrador.py` | **Perfil de cara industrial** (02/11/2026): macho polar (land estreito, flancos retos assimétricos, filetes suaves) + fêmea por envelope com lóbulos grossos e ponta arredondada (rigidez F/M ≈ 2,2; interferência 2D = 0). Perfil recomendado para ilustrar máquina real |
| `gerar_par_rotores_generativo.py` | Geração por **cremalheira** (método "N" de Stosic) — EXPERIMENTAL: engrenamento e trocoides provados, restam artefatos de ramo; ver docstring |
| `render_par_rotores.py` | Render Blender headless (EEVEE) do par acoplado: iso + lado |

### Uso típico

```bash
# padrão didático LP (C=100, 4:6, wrap 300°, folga 1,5)
python3 gerar_par_rotores.py

# ajustando a razão volumétrica interna Vi (wrap menor => Vi menor)
python3 gerar_par_rotores.py --twist-macho 240 --prefixo par_vi24

# estágio HP menor (C reduzido, folga mais apertada, wrap menor)
python3 gerar_par_rotores.py --C 70 --L 110 --folga 0.8 --twist-macho 270 --prefixo par_hp

# render
blender -b --python render_par_rotores.py -- \
    --stl par_rotores_par.stl --saida par_rotores
```

Requisitos: `aplicativo/venv` (numpy/scipy/matplotlib) e o servidor
`freecad-mcp` (`tools/freecad-mcp/`, registrado no `.mcp.json`). O
construtor auto-lança o FreeCAD se necessário (snap strict: staging via
`~/snap/freecad/common/freecad-mcp/io/`).

## Parâmetros e sua ligação com a compressão

| parâmetro | efeito |
|---|---|
| `--twist-macho` (wrap) | **Razão volumétrica interna Vi** — fixa quanto o volume da câmara encolhe do fechamento à descarga; wrap maior ⇒ Vi maior ⇒ razão de pressão interna maior (π_i ≈ Vi^k). Vi efetiva também depende da posição da aresta da porta de descarga (fixada na carcaça) |
| `--C`, `--L` | vazão do estágio (C maior ⇒ rotor maior ⇒ mais vazão). Típico LP: C grande + L/D 1,0–1,8; HP: C ≈ 0,6–0,8·C_LP com folgas menores |
| `--R1a`, `--R1r` | diâmetros de ponta/raiz do macho; padrão 0,637·C / 0,367·C (máquina real 4:6) |
| `--folga` | folga radial de geração da fêmea; máquinas reais oil-free ~0,1 mm; didático 1,0–1,5 mm para folga visível |
| `--N1` | lóbulos do macho (fêmea = N1+2). 4:6 padrão ar; 5:6/5:7 refrigeração |
| `--land-deg` | meio-ângulo do land de ponta (20° típico didático; perfis modernos usam lands menores e curvas geradas) |

Relação LP↔HP do trem desta obra (compressores.tex): estágio LP eleva ~para
a pressão intercooler (razão 3–4), HP eleva da intercooler para a rede;
o **Vi de cada estágio deve casar com a pressão de descarga daquele estágio**
— Vi errada gera sub/sobre-compressão (perda característica do Cap. 5).

## Fundamentação (fontes consultadas na construção)

- Máquina real 4:6 (dimensões de referência): *Investigation of radial gap
  size change...*, IOP Conf. Ser. — C=80, ponta 101,9/101,1 mm, raiz
  58,7/57,9, wrap 300°/200°, Vi=2.2.
- Método de geração por envelope/condição de engrenamento: Stosic et al.,
  *Geometry of Screw Compressor Rotors and Their Tools* (City University).
- Histórico do perfil assimétrico (Lysholm/SRM, ciclóides): *Opportunities
  for Innovation with Screw Compressors*.
- Convenções da própria obra: compressores.tex Cap. 3 ("um rotor é o negativo
  do outro", hélice oposta, torção 300° e razão N1/N2 na fêmea) e Cap. 5
  (razão volumétrica interna Vi).

## Inventário de saídas (sessão de 01/11/2026)

- `par_rotores_macho.*` / `par_rotores_femea.*` — rotores avulsos
  (STEP/STL/FCStd; binários regeneráveis — fora do git por `.gitignore`)
- `par_rotores_par.*` — conjunto acoplado; `par_macho_femea_v2.blend` — cena
  Blender com a animação do par (macho 3 voltas / fêmea 2 opostas, loop 241
  frames)
- `corte_par_macho_femea_v2.{png,pdf}` — seção transversal cotada
- `par_rotores_render_{iso,lado}.png` — renders do par
- `rotor_helicoidal_macho_didatico.*` + `render_rotor_helicoidal_macho.png` —
  **tentativa anterior (outra IA, 31/10), com defeitos** (hélice aberta sem
  núcleo; perfis circulares interferiam 10,6 mm): mantida para comparação,
  substituída pelos arquivos acima

Nota de honestidade: perfil **didático** (flancos radiais + envelope).
Perfis industriais (SRM-A/D, Sigma, N) usam sequências de arcos excêntricos
e curvas cicloidais por lado de pressão, com lands de ponta otimizados — a
geração por envelope aqui implementada é o mesmo princípio, com o macho
primário simplificado.
