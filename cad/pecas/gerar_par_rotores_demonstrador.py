#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
gerar_par_rotores_demonstrador.py — Par de rotores com perfil primário do
macho no estilo "demonstrador"/SRM (ponta estreita + flancos assimétricos +
raiz com filetes), fêmea por envelope conjugado.

MOTIVAÇÃO
---------
O gerador didático anterior (land de 40° + flancos radiais) produzia a fêmea
com lâminas de ~2 mm e cuspes (medido em 02/11/2026: razão de rigidez F/M ≈
0,27). Perfis industriais (SRM assimétrico, Sigma, "N") usam land estreito e
flancos curvos/inclinados justamente para dar corpo ao lóbulo fêmea — ver
skill `mecanica-equipamentos-rotativos` §2 e Stosic et al. 2011, §4.4.1
(perfil "demonstrador": círculos no macho + fêmea por engrenamento).

O macho aqui é paramétrico por lóbulo (ângulos em graus, medidos do centro
do lóbulo, pitch = 360°/N1):
- land de ponta: arco do círculo r1e, meio-ângulo `land_deg` (estreito!);
- flancos: retas inclinadas do fim do land até a raiz (ângulos de raiz
  diferentes nos dois lados ⇒ assimetria, lado de pressão × lado de retorno);
- filetes de raiz: arcos de raio `r_filete` tangentes ao flanco e à raiz;
- raiz: arco do círculo r1i.

A fêmea é gerada por `envelope_femea()` (macho primário real, mesmo método da
indústria e do gerador anterior — interferência 2D verificada = 0).
"""
from __future__ import annotations

import argparse
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

from gerar_par_rotores import (Params, envelope_femea, verifica_2d,
                               figura_corte, ensure_freecad, mcp_request,
                               _douglas_peucker, copia_saida)
from gerar_par_rotores_generativo import metricas


# --------------------------------------------------------------------------- #
#  4. Sólidos 3D no FreeCAD (loft helicoidal ruled=True dos dois rotores)      #
# --------------------------------------------------------------------------- #
TEMPLATE_SOLIDOS = r'''
import math
if FreeCAD.ActiveDocument:
    FreeCAD.closeDocument(FreeCAD.ActiveDocument.Name)
Z = Vector(0,0,1)
P = __PARAMS__

def loft_poligonal(xs, ys, twist):
    amp = [Vector(x, y, 0) for x, y in zip(xs, ys)]; amp.append(amp[0])
    wire = Part.Wire(Part.makePolygon(amp))
    for sec in P["secoes"]:
        wires = []
        for k in range(sec+1):
            w = wire.copy()
            w.rotate(Vector(0,0,0), Z, twist*k/sec)
            w.translate(Vector(0,0, P["L"]*k/sec))
            wires.append(w)
        try:
            corpo = Part.makeLoft(wires, True, True, False)
            print("loft ok sec=%d" % sec)
            return corpo
        except Exception:
            print("loft sec=%d falhou" % sec)
    raise Exception("loft falhou em todas as escadas")

macho = loft_poligonal(__MX__, __MY__, P["twist_macho"])
e0 = Part.makeCylinder(P["eixo_d"]/2, P["eixo_l"], Vector(0,0,-P["eixo_l"]), Z)
e1 = Part.makeCylinder(P["eixo_d"]/2, P["eixo_l"], Vector(0,0,P["L"]), Z)
macho = macho.fuse([e0, e1]).removeSplitter()
print("MACHO ok vol=%.0f" % macho.Volume)

femea = loft_poligonal(__FX__, __FY__, P["twist_femea"])
f0 = Part.makeCylinder(P["eixo_d"]/2, P["eixo_l"], Vector(0,0,-P["eixo_l"]), Z)
f1 = Part.makeCylinder(P["eixo_d"]/2, P["eixo_l"], Vector(0,0,P["L"]), Z)
femea = femea.fuse([f0, f1]).removeSplitter()
femea.translate(Vector(P["C"], 0, 0))
print("FEMEA ok vol=%.0f" % femea.Volume)
print("INTERFERENCIA_3D=%.3f" % macho.common(femea).Volume)

# seção em z=L/2 deve ter a área do perfil (armadilha do ruled=False)
for nome, corpo, area_perfil in (("macho", macho, __AM__),
                                 ("femea", femea, __AF__)):
    fios = corpo.slice(Z, 0, 0, P["L"]/2)
    a = sum(Part.Face(w).Area for w in fios)
    print("SECAO %s area=%.0f perfil=%.0f" % (nome, a, area_perfil))

base = __BASE__
pre = __PREFIXO__
def export(obj, nome):
    doc = FreeCAD.newDocument(nome)
    o = Part.show(obj, nome)
    doc.recompute()
    Import.export([o], base + pre + "_" + nome + ".step")
    m = MeshPart.meshFromShape(Shape=obj, LinearDeflection=0.05, AngularDeflection=0.2)
    m.write(base + pre + "_" + nome + ".stl")
    doc.saveAs(base + pre + "_" + nome + ".FCStd")
    FreeCAD.closeDocument(doc.Name)
export(macho, "macho")
export(femea, "femea")
doc = FreeCAD.newDocument("par")
a = Part.show(macho, "RotorMacho"); b = Part.show(femea, "RotorFemea")
doc.recompute()
Import.export([a, b], base + pre + "_par.step")
mp = Mesh.Mesh()
mp.addMesh(MeshPart.meshFromShape(Shape=macho, LinearDeflection=0.05, AngularDeflection=0.2))
mp.addMesh(MeshPart.meshFromShape(Shape=femea, LinearDeflection=0.05, AngularDeflection=0.2))
mp.write(base + pre + "_par.stl")
doc.saveAs(base + pre + "_par.FCStd")
print("EXPORTS_OK")
'''


def _area_poligono(pts):
    import numpy as np
    x, y = pts[:, 0], pts[:, 1]
    return float(0.5 * abs(np.sum(x * np.roll(y, -1) - np.roll(x, -1) * y)))


def constroi_solidos(pars: Params, macho, femea) -> None:
    """Loft helicoidal dos dois perfis no FreeCAD + verificações + exports."""
    import json
    import sys
    ensure_freecad()
    simp_m = _douglas_peucker(macho, 0.03)
    if len(simp_m) > 400:
        simp_m = _douglas_peucker(macho, 0.05)
    simp_f = _douglas_peucker(femea, 0.03)
    if len(simp_f) > 400:
        simp_f = _douglas_peucker(femea, 0.05)
    print(f"simplificação Douglas-Peucker: macho {len(macho)}→{len(simp_m)} pts, "
          f"fêmea {len(femea)}→{len(simp_f)} pts")
    code = (TEMPLATE_SOLIDOS
            .replace("__PARAMS__", json.dumps({
                "C": pars.C, "L": pars.L,
                "twist_macho": pars.twist_macho, "twist_femea": pars.twist_femea,
                "eixo_d": pars.eixo_d, "eixo_l": pars.eixo_l,
                "secoes": list(pars.secoes_femea)}))
            .replace("__MX__", repr(simp_m[:, 0].tolist()))
            .replace("__MY__", repr(simp_m[:, 1].tolist()))
            .replace("__FX__", repr(simp_f[:, 0].tolist()))
            .replace("__FY__", repr(simp_f[:, 1].tolist()))
            .replace("__AM__", repr(_area_poligono(macho)))
            .replace("__AF__", repr(_area_poligono(femea)))
            .replace("__BASE__", repr(os.path.join(
                os.path.expanduser("~/snap/freecad/common/freecad-mcp"), "io") + "/"))
            .replace("__PREFIXO__", repr(pars.prefixo)))
    r = mcp_request({"type": "exec", "code": code}, timeout=1800)
    sys.stdout.write(r.get("stdout", ""))
    sys.stderr.write(r.get("stderr", ""))
    if not r.get("success", False):
        sys.exit("falha na construção no FreeCAD")
    for linha in r["stdout"].splitlines():
        if "INTERFERENCIA_3D=" in linha and float(linha.split("=")[1]) > 0.01:
            sys.exit("INTERFERÊNCIA 3D — abortando")
    copia_saida(pars)


# --------------------------------------------------------------------------- #
def _pol(r, deg):
    return (r * math.cos(math.radians(deg)), r * math.sin(math.radians(deg)))


def _filete(p_reta1, p_reta2, r_raiz, rf, n=120):
    """Arco de filete de raio rf tangente à reta (p_reta1→p_reta2) e ao
    círculo de raiz r_raiz. Retorna pontos do arco (sem repetir extremos)."""
    import numpy as np
    x1, y1 = p_reta1
    x2, y2 = p_reta2
    d = np.array([x2 - x1, y2 - y1], float)
    d /= np.linalg.norm(d)
    nrm = np.array([-d[1], d[0]])           # normal à reta, apontando ao centro
    # centro do filete: interseção de (reta deslocada rf) com círculo r_raiz+rf
    p0 = np.array(p_reta2) + nrm * rf       # reta deslocada passa por p_reta2+nrm*rf
    # |p0 + t·d| = r_raiz + rf  →  resolve quadrática
    A = 1.0
    B = 2 * float(p0 @ d)
    C = float(p0 @ p0) - (r_raiz + rf) ** 2
    disc = B * B - 4 * A * C
    if disc < 0:
        return np.empty((0, 2))
    t = (-B + math.sqrt(disc)) / (2 * A)    # centro mais ao longo da reta
    Oc = p0 + t * d
    a1 = math.atan2(p_reta2[1] + nrm[1] * 0 - Oc[1], p_reta2[0] - Oc[0])
    # pontos de tangência: na reta deslocada é Oc; na reta original é Oc−nrm*rf;
    # na raiz é Oc*(r_raiz/(r_raiz+rf))
    t_linha = Oc - nrm * rf
    t_raiz = Oc * (r_raiz / (r_raiz + rf))
    ang0 = math.atan2(t_linha[1] - Oc[1], t_linha[0] - Oc[0])
    ang1 = math.atan2(t_raiz[1] - Oc[1], t_raiz[0] - Oc[0])
    if ang1 < ang0:
        ang0, ang1 = ang1, ang0
    if ang1 - ang0 > math.pi:
        ang0, ang1 = ang1, ang0 + 2 * math.pi
    a = np.linspace(ang0, ang1, n)
    return Oc[None, :] + rf * np.stack([np.cos(a), np.sin(a)], axis=1)


def perfil_macho_demonstrador(N1=4, r1e=63.5, r1i=36.5, land_deg=3.5,
                              raiz_deg_esq=12.0, raiz_deg_dir=8.0, r_filete=4.0,
                              n_arco=240, n_reta=240):
    """Macho em coordenadas POLARES: raio único por direção (sem artefatos).

    Um pitch: land de ponta (r1e, ±land_deg), flancos retos em cartesiano até
    a raiz (ângulos de raiz assimétricos), raiz (r1i), cantos suavizados por
    rampa cúbica (~r_filete convertido em largura angular). Replicado N1×.
    """
    import numpy as np
    pitch = 360.0 / N1
    n = 360 * 40                      # 40 pontos/grau no rotor inteiro
    alfa = np.linspace(0.0, 360.0, n, endpoint=False)
    d = np.mod(alfa, pitch)           # ângulo dentro do pitch [0, pitch)
    Td = np.array(_pol(r1e, land_deg))
    Rd = np.array(_pol(r1i, raiz_deg_dir))
    Te = np.array(_pol(r1e, -land_deg))
    Re = np.array(_pol(r1i, -raiz_deg_esq))

    def raio_flanco(T, R, ang):
        # raio da interseção do raio em `ang` com a reta T→R
        a = np.radians(ang)
        num = T[0] * R[1] - T[1] * R[0]
        den = (R[1] - T[1]) * np.cos(a) - (R[0] - T[0]) * np.sin(a)
        return num / den

    r = np.full(n, r1i)
    # land de ponta (|d| ≤ land_deg, medido do centro do lóbulo em d=0/pitch)
    dc = np.minimum(d, pitch - d)     # distância angular ao centro do lóbulo
    land = dc <= land_deg
    r[land] = r1e
    # flanco direito: land_deg < d ≤ raiz_deg_dir
    fd = (d > land_deg) & (d <= raiz_deg_dir)
    r[fd] = raio_flanco(Td, Rd, d[fd])
    # flanco esquerdo: pitch − raiz_deg_esq ≤ d < pitch − land_deg
    fe = (d >= pitch - raiz_deg_esq) & (d < pitch - land_deg)
    r[fe] = raio_flanco(Te, Re, d[fe] - pitch)
    # filete polar: média móvel (Hann) com largura angular ~ r_filete/r1e —
    # arredonda os cantos land↔flanco e flanco↔raiz sem autointerseção
    larg = math.degrees(r_filete / r1e)
    janela = max(3, int(n * larg / 360.0) * 2 + 1)
    nucleo = np.hanning(janela)
    nucleo /= nucleo.sum()
    r_s = np.convolve(np.concatenate([r[-janela:], r, r[:janela]]), nucleo,
                      mode="same")[janela:-janela]
    return np.stack([r_s * np.cos(np.radians(alfa)),
                     r_s * np.sin(np.radians(alfa))], axis=1)


# --------------------------------------------------------------------------- #
def main():
    ap = argparse.ArgumentParser(description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--C", type=float, default=100.0)
    ap.add_argument("--N1", type=int, default=4, help="lóbulos do macho (fêmea = N1+2)")
    ap.add_argument("--r1e", type=float, default=63.5, help="raio de ponta do macho")
    ap.add_argument("--r1i", type=float, default=36.5, help="raio de raiz do macho")
    ap.add_argument("--land-deg", type=float, default=3.5,
                    help="meio-ângulo do land de ponta [°] (estreito = industrial)")
    ap.add_argument("--raiz-deg-esq", type=float, default=12.0,
                    help="meio-ângulo do lóbulo na raiz, lado esquerdo [°]")
    ap.add_argument("--raiz-deg-dir", type=float, default=8.0,
                    help="meio-ângulo do lóbulo na raiz, lado direito [°]")
    ap.add_argument("--r-filete", type=float, default=4.0, help="raio do filete de raiz [mm]")
    ap.add_argument("--folga", type=float, default=1.5, help="folga radial de geração [mm]")
    ap.add_argument("--prefixo", default="par_demonstrador")
    ap.add_argument("--saida", default=HERE)
    ap.add_argument("--sem-figura", action="store_true")
    ap.add_argument("--solidos", action="store_true",
                    help="constrói os sólidos 3D no FreeCAD (loft + STEP/STL/FCStd)")
    ap.add_argument("--twist-macho", type=float, default=300.0, help="wrap do macho [°]")
    ap.add_argument("--L", type=float, default=160.0, help="comprimento útil [mm]")
    args = ap.parse_args()

    import numpy as np
    macho = perfil_macho_demonstrador(args.N1, args.r1e, args.r1i,
                                      args.land_deg, args.raiz_deg_esq,
                                      args.raiz_deg_dir, args.r_filete)
    rm = np.hypot(macho[:, 0], macho[:, 1])
    print(f"macho: r ∈ [{rm.min():.2f}, {rm.max():.2f}] mm "
          f"(alvo [{args.r1i}, {args.r1e}]), land ±{args.land_deg}°")

    pars = Params(C=args.C, N1=args.N1, R1a=args.r1e, R1r=args.r1i,
                  folga=args.folga, twist_macho=args.twist_macho, L=args.L,
                  prefixo=args.prefixo, saida=os.path.abspath(args.saida))
    femea = envelope_femea(pars, macho)
    femea_plot = femea + np.array([pars.C, 0.0])
    pen, folga = verifica_2d(macho, femea_plot)
    print(f"verificação 2D: penetração={pen:.3f} mm  folga mínima={folga:.2f} mm")
    if pen > 0.01:
        sys.exit("INTERFERÊNCIA 2D — abortando")

    am, jm = metricas(macho, pars.N1, "MACHO (demonstrador)")
    af, jf = metricas(femea, pars.N2, "FÊMEA (envelope)")
    print(f"\nrazão fêmea/macho: área {af / am:.2f} | J {jf / jm:.2f}")

    if not args.sem_figura:
        figura_corte(pars, macho, femea_plot)
    if args.solidos:
        constroi_solidos(pars, macho, femea)
    print("OK")


if __name__ == "__main__":
    main()
