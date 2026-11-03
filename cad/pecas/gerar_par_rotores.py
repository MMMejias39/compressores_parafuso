#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
gerar_par_rotores.py — Construção paramétrica do par de rotores de parafuso.

MÉTODO
------
Perfil primário no MACHO: land de ponta (arco do círculo de ponta) + flancos
radiais retos + arco de raiz, estilo assimétrico SRM didático. A FÊMEA é
GERADA como envelope conjugado do macho: a família de curvas do macho varre
um período de engrenamento completo no referencial da fêmea (contra-rotação
na razão N1/N2 — o mesmo princípio de "perfil primário + condição de ação
conjugada" de Stosic, *Geometry of Screw Compressor Rotors and Their Tools*,
City University, e consistente com o Cap. 3 de compressores.tex desta obra).

Garantia numérica: penetração 2D = 0 e volume de interferência 3D = 0
verificados ao final; a folga mínima real ocorre no canto land/flanco do
macho (comportamento físico de envelopes; ~0,3 mm com folga radial 1,5 mm).

PARÂMETROS LIGADOS À TAXA DE COMPRESSÃO
----------------------------------------
- twist_macho (wrap angle): fixa a RAZÃO VOLUMÉTRICA INTERNA Vi — o volume
  da câmara no fechamento vs. na abertura da porta de descarga. Wrap maior =>
  Vi maior => maior razão de pressão interna π_i ≈ Vi^k. Vi é decidida pelo
  PERFIL + wrap + posição da aresta de descarga (cf. compressores.tex, Cap. 5:
  "razão volumétrica interna", Lysholm/Fleming).
- C (distância de centros) e L (comprimento): escalam vazão. Trem LP: C e L
  maiores; estágio HP: C menor (rigidez, folgas menores, menos vazamento),
  tipicamente C_HP ≈ 0,6–0,8 · C_LP. Relação de pressão por estágio ~3–4 com
  Vi casada à pressão de descarga do estágio.
- N1:N2 = 4:6 (padrão ar); 5:6/5:7 comuns em refrigeração (Z maior => rotores
  mais rígidos, menos blow-hole, menor vazão unitária).
- L/D típico 1,0–1,8. Velocidade de ponta limitada por Ma_tip (Cap. 9).

USO
---
    python3 gerar_par_rotores.py                      # padrão (LP didático)
    python3 gerar_par_rotores.py --twist-macho 240 --L 200 --saida ./lp/
    python3 gerar_par_rotores.py --C 70 --L 110 --folga 0.8 --saida ./hp/

Requisitos: numpy + scipy (venv do aplicativo); FreeCAD 1.1+ (snap) com o
addon freecad-mcp (.tools/freecad-mcp) — o script sobe o FreeCAD sozinho.
Saídas por prefixo: <prefixo>_macho.{step,stl,FCStd}, <prefixo>_femea.*,
<prefixo>_par_*.* e <prefixo>_corte.{png,pdf}.
"""
from __future__ import annotations

import argparse
import json
import math
import os
import shutil
import socket
import subprocess
import sys
import time
from dataclasses import dataclass, field

HERE = os.path.dirname(os.path.abspath(__file__))
TOOLS_FREECAD_MCP = next(
    (c for c in (
        os.path.normpath(os.path.join(HERE, "..", "..", "tools", "freecad-mcp")),
        os.path.normpath(os.path.join(HERE, "..", "..", ".tools", "freecad-mcp")),
    ) if os.path.isdir(c)),
    os.path.normpath(os.path.join(HERE, "..", "..", "tools", "freecad-mcp")),
)
SNAP_COMMON = os.path.expanduser("~/snap/freecad/common/freecad-mcp")
SNAP_IO = os.path.join(SNAP_COMMON, "io")
HOST, PORT = "127.0.0.1", 9877


# --------------------------------------------------------------------------- #
#  Configuração paramétrica                                                    #
# --------------------------------------------------------------------------- #
@dataclass
class Params:
    C: float = 100.0        # distância de centros [mm]
    N1: int = 4             # lóbulos do macho (fêmea = N1 + 2)
    R1a: float = 63.5       # raio de ponta do macho  (~0,637·C, máquina real)
    R1r: float = 36.5       # raio de raiz do macho   (~0,367·C)
    land_deg: float = 20.0  # meio-ângulo do land de ponta [graus]
    twist_macho: float = 300.0   # wrap do macho [graus] — controla Vi
    L: float = 160.0        # comprimento útil do rotor [mm]
    folga: float = 1.5      # folga radial de geração [mm]
    eixo_d: float = 18.0    # diâmetro dos tocos de eixo [mm]
    eixo_l: float = 45.0    # comprimento dos tocos [mm]
    secoes_macho: int = 600
    # escada de fallback (OCC): loft de wire poligonal custa ~edges×seções e
    # cuspes da fêmea tornam seções densas patológicas (medido 01/11: 512 pts
    # × 80 seções congela o FreeCAD >20 min). Com Douglas-Peucker (~300 pts
    # concentrados nos cantos), 80 seções passam em ~5 min.
    secoes_femea: tuple = (80, 50, 30)
    prefixo: str = "par_rotores"
    saida: str = HERE

    @property
    def N2(self) -> int:
        return self.N1 + 2

    @property
    def twist_femea(self) -> float:
        """Hélice oposta, na razão dos lóbulos (relação de engrenamento)."""
        return -self.twist_macho * self.N1 / self.N2

    @property
    def ponta_femea_max(self) -> float:
        return self.C - self.R1r - self.folga


# --------------------------------------------------------------------------- #
#  1. Perfis: macho analítico + fêmea por envelope conjugado                  #
# --------------------------------------------------------------------------- #
def perfil_macho(p: Params, n_amostra: int = 36000):
    """Contorno do macho amostrado como função radial (land+flancos+raiz)."""
    import numpy as np
    g = math.radians(p.land_deg)
    setor = 2 * math.pi / p.N1
    delta = np.linspace(-setor / 2, setor / 2, n_amostra // p.N1, endpoint=False)
    r_d = np.where(np.abs(delta) <= g, p.R1a, p.R1r)
    alfa = (delta[None, :] + (np.arange(p.N1) * setor)[:, None]).ravel()
    rr = np.tile(r_d, p.N1)
    return np.stack([rr * np.cos(alfa), rr * np.sin(alfa)], axis=1)


def envelope_femea(p: Params, macho_pts, n_psi: int = 4096, n_phi: int = 3240):
    """Fêmea = (envelope do macho no período de engrenamento) − folga radial.

    Condição cinemática: N1·θ_macho + N2·θ_femea = const (eixos paralelos,
    hélices opostas, contra-rotação). Período de varredura T = 2π·N2/N1.
    """
    import numpy as np
    T = 2 * math.pi * p.N2 / p.N1
    phis = np.linspace(0, T, n_phi, endpoint=False)
    psi_bins = np.linspace(-math.pi, math.pi, n_psi + 1)
    r_a = np.full(n_psi, np.inf)
    for phi in phis:
        cp, sp = math.cos(phi), math.sin(phi)
        R = np.array([[cp, -sp], [sp, cp]])
        w = (R @ macho_pts.T).T - np.array([p.C, 0.0])
        th = phi * p.N1 / p.N2
        ct, st = math.cos(th), math.sin(th)
        q = (np.array([[ct, -st], [st, ct]]) @ w.T).T
        psi = np.arctan2(q[:, 1], q[:, 0])
        rr = np.hypot(q[:, 0], q[:, 1])
        idx = np.clip(np.digitize(psi, psi_bins) - 1, 0, n_psi - 1)
        np.minimum.at(r_a, idx, rr)
    assert np.isfinite(r_a).all(), "direções sem varredura no envelope"
    psi_c = 0.5 * (psi_bins[:-1] + psi_bins[1:]) + math.pi
    # margem de discretização: cobre o erro de corda do polígono (~240-512 pts)
    # e o bulge do loft regrada entre seções — a folga radial REAL do projeto
    # fica folga−0,15 mm (nominal 1,35 mm com o padrão 1,5). Sem ela, resta uma
    # sliver de interferência de ~1-2 mm³ (medido 01/11/2026).
    MARGEM_DISC = 0.15
    r_mat = np.maximum(np.minimum(p.ponta_femea_max, r_a - p.folga - MARGEM_DISC), 0.0)
    # perfil CENTRADO NA ORIGEM (eixo da fêmea) — quem posiciona em +C é o
    # template do FreeCAD (translate) e quem plota/verifica faz o shift
    # explicitamente. Convenção validada: vale de engrenamento ~180°
    # (face ao macho); o desvio sub-grau de discretização é cosmético.
    x = r_mat * np.cos(psi_c)
    y = r_mat * np.sin(psi_c)
    return np.stack([x, y], axis=1)


def verifica_2d(macho, femea):
    """Penetração máxima e folga mínima entre os polígonos (shapely-free)."""
    from matplotlib.path import Path
    from scipy.spatial import cKDTree
    dentro = Path(femea).contains_points(macho)
    pen = float(cKDTree(femea).query(macho[dentro])[0].max()) if dentro.any() else 0.0
    folga = float(cKDTree(femea).query(macho)[0].min())
    return pen, folga


# --------------------------------------------------------------------------- #
#  2. Cliente MCP do FreeCAD (auto-lança via snap, staging de arquivos)        #
# --------------------------------------------------------------------------- #
def _recv_all(conn, n):
    buf = b""
    while len(buf) < n:
        chunk = conn.recv(n - len(buf))
        if not chunk:
            raise ConnectionError("socket fechado")
        buf += chunk
    return buf


def mcp_request(payload: dict, timeout: float = 1800) -> dict:
    with socket.create_connection((HOST, PORT), timeout=5) as sock:
        sock.settimeout(timeout)
        data = json.dumps(payload).encode("utf-8")
        sock.sendall(len(data).to_bytes(4, "big") + data)
        n = int.from_bytes(_recv_all(sock, 4), "big")
        return json.loads(_recv_all(sock, n).decode("utf-8"))


def ensure_freecad() -> None:
    try:
        mcp_request({"type": "ping"}, timeout=3)
        return
    except OSError:
        pass
    addon_src = os.path.join(TOOLS_FREECAD_MCP, "freecad_addon.py")
    if not os.path.exists(addon_src):
        sys.exit(f"addon não encontrado: {addon_src}")
    os.makedirs(SNAP_IO, exist_ok=True)
    addon_dst = os.path.join(SNAP_COMMON, "freecad_addon.py")
    shutil.copyfile(addon_src, addon_dst)
    launch = f"exec(compile(open({addon_dst!r}).read(), {addon_dst!r}, 'exec'))"
    proc = subprocess.Popen(["/snap/bin/freecad.cmd", "-c", launch],
                            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                            start_new_session=True)
    for _ in range(120):
        try:
            mcp_request({"type": "ping"}, timeout=3)
            return
        except OSError:
            if proc.poll() is not None:
                sys.exit("FreeCAD morreu ao subir o addon")
            time.sleep(0.5)
    sys.exit("FreeCAD não respondeu em 60 s")


# --------------------------------------------------------------------------- #
#  3. Construção dos sólidos no FreeCAD                                        #
# --------------------------------------------------------------------------- #
TEMPLATE_FREECAD = r'''
import math
if FreeCAD.ActiveDocument:
    FreeCAD.closeDocument(FreeCAD.ActiveDocument.Name)
Z = Vector(0,0,1)
P = __PARAMS__

# ---- macho: land + flancos radiais + arcos de raiz ----
g = math.radians(P["land_deg"]); setor = 2*math.pi/P["N1"]
edges = []
for k in range(P["N1"]):
    L = k*setor
    pa = Vector(P["R1a"]*math.cos(L-g), P["R1a"]*math.sin(L-g), 0)
    pb = Vector(P["R1a"]*math.cos(L+g), P["R1a"]*math.sin(L+g), 0)
    pc = Vector(P["R1r"]*math.cos(L+g), P["R1r"]*math.sin(L+g), 0)
    pd = Vector(P["R1r"]*math.cos(L-g), P["R1r"]*math.sin(L-g), 0)
    edges += [Part.makeLine(pd, pa),
              Part.makeCircle(P["R1a"], Vector(0,0,0), Z, math.degrees(L-g), math.degrees(L+g)),
              Part.makeLine(pb, pc),
              Part.makeCircle(P["R1r"], Vector(0,0,0), Z, math.degrees(L+g), math.degrees(L+setor-g))]
wire_m = Part.Wire(edges)
wires = []
for k in range(P["secoes_macho"]+1):
    w = wire_m.copy()
    w.rotate(Vector(0,0,0), Vector(0,0,1), P["twist_macho"]*k/P["secoes_macho"])
    w.translate(Vector(0,0, P["L"]*k/P["secoes_macho"]))
    wires.append(w)
corpo_m = Part.makeLoft(wires, True, True, False)
e0 = Part.makeCylinder(P["eixo_d"]/2, P["eixo_l"], Vector(0,0,-P["eixo_l"]), Vector(0,0,1))
e1 = Part.makeCylinder(P["eixo_d"]/2, P["eixo_l"], Vector(0,0,P["L"]), Vector(0,0,1))
macho = corpo_m.fuse([e0, e1]).removeSplitter()
print("MACHO ok vol=%.0f" % macho.Volume)

# ---- femea: envelope (wire poligonal) ----
fx = __FX__; fy = __FY__
amp = [Vector(x, y, 0) for x, y in zip(fx, fy)]; amp.append(amp[0])
wire_f = Part.Wire(Part.makePolygon(amp))
corpo_f = None
for sec in P["secoes_femea"]:
    wires = []
    for k in range(sec+1):
        w = wire_f.copy()
        w.rotate(Vector(0,0,0), Vector(0,0,1), P["twist_femea"]*k/sec)
        w.translate(Vector(0,0, P["L"]*k/sec))
        wires.append(w)
    try:
        corpo_f = Part.makeLoft(wires, True, True, False)
        print("FEMEA loft ok sec=%d" % sec)
        break
    except Exception:
        print("FEMEA sec=%d falhou" % sec)
assert corpo_f is not None
f0 = Part.makeCylinder(P["eixo_d"]/2, P["eixo_l"], Vector(0,0,-P["eixo_l"]), Vector(0,0,1))
f1 = Part.makeCylinder(P["eixo_d"]/2, P["eixo_l"], Vector(0,0,P["L"]), Vector(0,0,1))
femea = corpo_f.fuse([f0, f1]).removeSplitter()
femea.translate(Vector(P["C"], 0, 0))
print("FEMEA ok vol=%.0f" % femea.Volume)
print("INTERFERENCIA_3D=%.3f" % macho.common(femea).Volume)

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
export(femea, "femea")
export(macho, "macho")
doc = FreeCAD.newDocument("par")
a = Part.show(macho, "RotorMacho"); b = Part.show(femea, "RotorFemea")
doc.recompute()
Import.export([a, b], base + pre + "_par.step")
# STL do par SEM fundir os sólidos (fuse de dois lofts pesados derruba o OCC)
mp = Mesh.Mesh()
mp.addMesh(MeshPart.meshFromShape(Shape=macho, LinearDeflection=0.05, AngularDeflection=0.2))
mp.addMesh(MeshPart.meshFromShape(Shape=femea, LinearDeflection=0.05, AngularDeflection=0.2))
mp.write(base + pre + "_par.stl")
doc.saveAs(base + pre + "_par.FCStd")
print("EXPORTS_OK")
'''


def _douglas_peucker(pts, tol):
    """Simplificação Douglas-Peucker de polígono FECHADO (preserva cuspes e
    flancos de alta curvatura — decimação uniforme corta o flanco gerado pelo
    canto do macho e causa interferência; medido 01/11/2026)."""
    import numpy as np
    n = len(pts)
    keep = np.zeros(n, dtype=bool)
    keep[0] = keep[n // 2] = True  # dois "pólos" para quebrar o ciclo
    def rec(i0, i1):
        a, b = pts[i0], pts[i1]
        ab = b - a
        denom = np.hypot(*ab)
        if denom < 1e-12:
            return
        d = np.abs((pts[i0:i1 + 1, 0] - a[0]) * ab[1] - (pts[i0:i1 + 1, 1] - a[1]) * ab[0]) / denom
        i = int(np.argmax(d))
        if d[i] > tol:
            keep[i0 + i] = True
            rec(i0, i0 + i); rec(i0 + i, i1)
    rec(0, n // 2); rec(n // 2, n - 1)
    keep[-1] = False  # último == primeiro
    return pts[keep]


def constroi_no_freecad(p: Params, femea_pts) -> str:
    ensure_freecad()
    simp = _douglas_peucker(femea_pts, 0.03)
    if len(simp) > 400:      # teto de segurança para o loft do OCC
        simp = _douglas_peucker(femea_pts, 0.05)
    fx = simp[:, 0].tolist()
    fy = simp[:, 1].tolist()
    code = (TEMPLATE_FREECAD
            .replace("__PARAMS__", json.dumps({
                "N1": p.N1, "R1a": p.R1a, "R1r": p.R1r, "land_deg": p.land_deg,
                "twist_macho": p.twist_macho, "twist_femea": p.twist_femea,
                "L": p.L, "C": p.C, "eixo_d": p.eixo_d, "eixo_l": p.eixo_l,
                "secoes_macho": p.secoes_macho, "secoes_femea": list(p.secoes_femea)}))
            .replace("__FX__", repr(fx))
            .replace("__FY__", repr(fy))
            .replace("__BASE__", repr(SNAP_IO + "/"))
            .replace("__PREFIXO__", repr(p.prefixo)))
    r = mcp_request({"type": "exec", "code": code}, timeout=1800)
    sys.stdout.write(r.get("stdout", ""))
    sys.stderr.write(r.get("stderr", ""))
    if not r.get("success", False):
        sys.exit("falha na construção no FreeCAD")
    return r["stdout"]


def copia_saida(p: Params):
    os.makedirs(p.saida, exist_ok=True)
    for ext in ("step", "stl", "FCStd"):
        for nome in (f"{p.prefixo}_macho", f"{p.prefixo}_femea", f"{p.prefixo}_par"):
            src = os.path.join(SNAP_IO, f"{nome}.{ext}")
            if os.path.exists(src):
                shutil.copyfile(src, os.path.join(p.saida, f"{nome}.{ext}"))
    print("copiado para:", p.saida)


# --------------------------------------------------------------------------- #
#  4. Figura do corte transversal                                              #
# --------------------------------------------------------------------------- #
def figura_corte(p: Params, macho, femea):
    import matplotlib
    matplotlib.use("Agg")
    import matplotlib.pyplot as plt
    from matplotlib.patches import Polygon, Circle
    NAVY, BLUE, CINZA = "#1f3b57", "#2b6cb0", "#8a8f98"
    fig, ax = plt.subplots(figsize=(9.5, 6.4))
    for (cx, r) in ((0, p.R1a), (0, p.R1r), (p.C, p.ponta_femea_max),
                    (p.C, p.C - p.R1a - p.folga)):
        ax.add_patch(Circle((cx, 0), r, fill=False, ls=(0, (4, 3)),
                            ec=CINZA, lw=0.9, alpha=0.8, zorder=2))
    sl = slice(None, None, 20)
    ax.add_patch(Polygon(macho[sl], closed=True, facecolor=NAVY, edgecolor="white",
                         lw=0.7, alpha=0.93, zorder=3, label=f"Macho ({p.N1} lóbulos)"))
    ax.add_patch(Polygon(femea[sl], closed=True, facecolor=BLUE, edgecolor="white",
                         lw=0.7, alpha=0.93, zorder=3, label=f"Fêmea ({p.N2}, envelope)"))
    ax.annotate("", xy=(0, -92), xytext=(p.C, -92),
                arrowprops=dict(arrowstyle="<->", color="black", lw=1.1))
    ax.plot([0, 0], [-92, -10], color="black", lw=0.7, ls=":")
    ax.plot([p.C, p.C], [-92, -10], color="black", lw=0.7, ls=":")
    ax.text(p.C / 2, -103, f"$C$ = {p.C:g} mm | twist {p.twist_macho:g}°/{-p.twist_femea:g}° "
                           f"| folga {p.folga:g} mm", ha="center", fontsize=10)
    for cx in (0, p.C):
        ax.plot(cx, 0, marker="+", color="black", ms=9, mew=1.4, zorder=5)
    ax.text(-5, 5, "O$_m$", fontsize=10); ax.text(p.C - 5, 5, "O$_f$", fontsize=10)
    ax.set_xlim(-1.1 * p.R1a, p.C + 1.1 * p.ponta_femea_max)
    ax.set_ylim(-1.35 * p.R1a, 1.2 * p.R1a)
    ax.set_aspect("equal"); ax.axis("off")
    ax.set_title(f"Par {p.N1}:{p.N2} — seção transversal $z=0$ "
                 f"(fêmea por envelope conjugado)", fontsize=12, pad=12)
    ax.legend(loc="upper right", fontsize=9.5, framealpha=0.95)
    base = os.path.join(p.saida, f"{p.prefixo}_corte")
    fig.tight_layout()
    fig.savefig(base + ".png", dpi=200, facecolor="white")
    fig.savefig(base + ".pdf", facecolor="white")
    print("corte:", base + ".png", base + ".pdf")


# --------------------------------------------------------------------------- #
def main():
    ap = argparse.ArgumentParser(description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--C", type=float, default=100.0, help="distância de centros [mm]")
    ap.add_argument("--N1", type=int, default=4, help="lóbulos do macho (fêmea = N1+2)")
    ap.add_argument("--R1a", type=float, default=None, help="raio de ponta do macho (padrão 0,637·C)")
    ap.add_argument("--R1r", type=float, default=None, help="raio de raiz do macho (padrão 0,367·C)")
    ap.add_argument("--land-deg", type=float, default=20.0, help="meio-ângulo do land [graus]")
    ap.add_argument("--twist-macho", type=float, default=300.0, help="wrap do macho [graus] (controla Vi)")
    ap.add_argument("--L", type=float, default=160.0, help="comprimento útil [mm]")
    ap.add_argument("--folga", type=float, default=1.5, help="folga radial [mm]")
    ap.add_argument("--eixo-d", type=float, default=18.0, help="diâmetro dos tocos [mm]")
    ap.add_argument("--eixo-l", type=float, default=45.0, help="comprimento dos tocos [mm]")
    ap.add_argument("--prefixo", default="par_rotores")
    ap.add_argument("--saida", default=HERE, help="diretório de saída")
    ap.add_argument("--sem-figura", action="store_true")
    args = ap.parse_args()

    p = Params(
        C=args.C, N1=args.N1,
        R1a=args.R1a if args.R1a else round(0.637 * args.C, 2),
        R1r=args.R1r if args.R1r else round(0.367 * args.C, 2),
        land_deg=args.land_deg, twist_macho=args.twist_macho, L=args.L,
        folga=args.folga, eixo_d=args.eixo_d, eixo_l=args.eixo_l,
        prefixo=args.prefixo, saida=os.path.abspath(args.saida))
    print(f"parâmetros: C={p.C} N1:N2={p.N1}:{p.N2} R1a={p.R1a} R1r={p.R1r} "
          f"twist={p.twist_macho}/{p.twist_femea:.1f} L={p.L} folga={p.folga}")

    import numpy as np
    macho = perfil_macho(p)
    femea = envelope_femea(p, macho)
    femea_plot = femea + np.array([p.C, 0.0])
    pen, folga = verifica_2d(macho, femea_plot)
    print(f"verificação 2D: penetração={pen:.3f} mm  folga mínima={folga:.2f} mm")
    if pen > 0.01:
        sys.exit("INTERFERÊNCIA 2D — abortando")

    out = constroi_no_freecad(p, femea)
    for linha in out.splitlines():
        if "INTERFERENCIA_3D=" in linha:
            v = float(linha.split("=")[1])
            print(linha)
            if v > 0.01:
                sys.exit("INTERFERÊNCIA 3D — abortando")
    copia_saida(p)
    if not args.sem_figura:
        try:
            figura_corte(p, macho, femea_plot)
        except ImportError:
            print("(matplotlib indisponível — figura do corte pulada)")
    print("OK")


if __name__ == "__main__":
    main()
