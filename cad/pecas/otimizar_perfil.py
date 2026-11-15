#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Otimização determinística do demonstrador polar de rotores de parafuso.

A busca usa apenas NumPy/SciPy. A fêmea sempre é derivada por envelope
conjugado. O CSV de avaliações serve como dataset inicial para modelos
substitutos; o melhor candidato pode ser exportado para STEP/STL/FCStd com
``--solidos``. Área livre é uma medida estática da seção, não uma simulação
termofluida completa. Sealing line, blow-hole, Vi e deflexão ficam para a
etapa de validação posterior.
"""
from __future__ import annotations

import argparse
import csv
import json
import math
import os
import sys
from dataclasses import asdict, dataclass

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

from gerar_par_rotores import Params, envelope_femea, figura_corte, verifica_2d
from gerar_par_rotores_demonstrador import (constroi_solidos,
                                            perfil_macho_demonstrador)


@dataclass(frozen=True)
class Design:
    C: float = 100.0
    N1: int = 4
    r1e: float = 63.5
    r1i: float = 36.5
    land_deg: float = 3.5
    raiz_deg_esq: float = 12.0
    raiz_deg_dir: float = 8.0
    r_filete: float = 4.0
    folga: float = 1.5
    twist_macho: float = 300.0
    L: float = 160.0

    @property
    def N2(self) -> int:
        return self.N1 + 2


@dataclass
class Avaliacao:
    design: Design
    area_macho: float
    area_femea: float
    area_livre: float
    j_macho: float
    j_femea: float
    largura_min_femea: float
    penetracao: float
    folga_min: float
    valido: bool
    motivo: str


def area_e_j(pts):
    import numpy as np
    x, y = pts[:, 0], pts[:, 1]
    x2, y2 = np.roll(x, -1), np.roll(y, -1)
    cruz = x * y2 - x2 * y
    area = 0.5 * abs(float(np.sum(cruz)))
    j = abs(float(np.sum(cruz * (y**2 + y * y2 + y2**2))) / 12) + \
        abs(float(np.sum(cruz * (x**2 + x * x2 + x2**2))) / 12)
    return area, j


def area_uniao_circulos(r1, r2, distancia):
    if distancia >= r1 + r2:
        return math.pi * (r1**2 + r2**2)
    if distancia <= abs(r1 - r2):
        return math.pi * max(r1, r2)**2
    a1 = math.acos((distancia**2 + r1**2 - r2**2) / (2 * distancia * r1))
    a2 = math.acos((distancia**2 + r2**2 - r1**2) / (2 * distancia * r2))
    lentilha = r1**2 * (a1 - math.sin(2 * a1) / 2) + \
        r2**2 * (a2 - math.sin(2 * a2) / 2)
    return math.pi * (r1**2 + r2**2) - lentilha


def largura_minima_lobulo(pts, n_lobos):
    import numpy as np
    x, y = pts[:, 0], pts[:, 1]
    r = np.hypot(x, y)
    th = np.arctan2(y, x)
    idx = np.argsort(th)
    th_s, r_s = th[idx], r[idx]
    passo = 2 * math.pi / n_lobos
    centro = math.pi / 2
    jan = (th_s > centro - passo / 2) & (th_s < centro + passo / 2)
    th_l, r_l = th_s[jan], r_s[jan]
    larguras = []
    for rn in np.linspace(r_s.min() + 2, r_s.max() - 0.5, 6):
        dentro = th_l[r_l >= rn]
        if len(dentro) > 1:
            larguras.append((max(dentro) - min(dentro)) * rn)
    return float(min(larguras)) if larguras else 0.0


def avaliar(design: Design, n_phi=1080, n_psi=2048, baseline=None) -> Avaliacao:
    macho = perfil_macho_demonstrador(
        design.N1, design.r1e, design.r1i, design.land_deg,
        design.raiz_deg_esq, design.raiz_deg_dir, design.r_filete)
    pars = Params(C=design.C, N1=design.N1, R1a=design.r1e, R1r=design.r1i,
                  folga=design.folga, twist_macho=design.twist_macho,
                  L=design.L)
    femea = envelope_femea(pars, macho, n_phi=n_phi, n_psi=n_psi)
    pen, folga_min = verifica_2d(macho, femea + [design.C, 0.0])
    am, jm = area_e_j(macho)
    af, jf = area_e_j(femea)
    area_livre = area_uniao_circulos(design.r1e, pars.ponta_femea_max,
                                     design.C) - am - af
    largura = largura_minima_lobulo(femea, design.N2)
    motivos = []
    if pen > 0.01:
        motivos.append("penetracao")
    if folga_min < 0.20:
        motivos.append("folga_minima")
    if area_livre <= 0:
        motivos.append("area_livre")
    if jf / jm < 1.5:
        motivos.append("rigidez")
    if largura < 12.0:
        motivos.append("lobulo_femea")
    if baseline is not None:
        if jf / jm < baseline.j_femea / baseline.j_macho * 0.95:
            motivos.append("rigidez_abaixo_baseline")
        if largura < baseline.largura_min_femea * 0.90:
            motivos.append("largura_abaixo_baseline")
    return Avaliacao(design, am, af, area_livre, jm, jf, largura, pen,
                     folga_min, not motivos, ",".join(motivos))


def amostrar(n, semente=19):
    from scipy.stats import qmc
    limites = qmc.LatinHypercube(d=4, seed=semente)
    u = limites.random(n)
    lo = [2.0, 9.0, 5.0, 2.0]
    hi = [6.0, 18.0, 14.0, 7.0]
    for col, (a, b) in enumerate(zip(lo, hi)):
        u[:, col] = a + (b - a) * u[:, col]
    return u


def otimizar(n=48, semente=19, n_phi=1080, n_psi=2048):
    base = avaliar(Design(), n_phi=n_phi, n_psi=n_psi)
    candidatos = [base]
    for land, esq, dir_, filete in amostrar(n, semente):
        candidatos.append(avaliar(Design(land_deg=float(land),
                                        raiz_deg_esq=float(esq),
                                        raiz_deg_dir=float(dir_),
                                        r_filete=float(filete)),
                                  n_phi=n_phi, n_psi=n_psi, baseline=base))
    validos = [a for a in candidatos if a.valido]
    if not validos:
        raise RuntimeError("nenhum candidato satisfaz as restrições")
    melhor = max(validos, key=lambda a: a.area_livre)
    return base, melhor, candidatos


def escrever_csv(caminho, avaliacoes):
    campos = ["C", "N1", "r1e", "r1i", "land_deg", "raiz_deg_esq",
              "raiz_deg_dir", "r_filete", "folga", "twist_macho", "L",
              "area_macho", "area_femea", "area_livre", "j_macho",
              "j_femea", "largura_min_femea", "penetracao", "folga_min",
              "valido", "motivo"]
    with open(caminho, "w", newline="", encoding="utf-8") as f:
        w = csv.DictWriter(f, fieldnames=campos, lineterminator="\n")
        w.writeheader()
        for a in avaliacoes:
            w.writerow({**asdict(a.design), **{k: getattr(a, k) for k in campos[11:]}})


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--amostras", type=int, default=48)
    ap.add_argument("--semente", type=int, default=19)
    ap.add_argument("--prefixo", default="par_otimizado")
    ap.add_argument("--saida", default=HERE)
    ap.add_argument("--solidos", action="store_true")
    args = ap.parse_args()
    os.makedirs(args.saida, exist_ok=True)
    base, melhor, avaliacoes = otimizar(args.amostras, args.semente)
    a = melhor
    print(f"baseline: área livre={base.area_livre:.1f} mm², "
          f"J F/M={base.j_femea/base.j_macho:.2f}, "
          f"largura mín.={base.largura_min_femea:.1f} mm")
    print(f"melhor:   área livre={a.area_livre:.1f} mm² "
          f"({100*(a.area_livre/base.area_livre-1):+.2f}%), "
          f"J F/M={a.j_femea/a.j_macho:.2f}, "
          f"largura mín.={a.largura_min_femea:.1f} mm")
    print("design:", asdict(a.design))
    print(f"2D: penetração={a.penetracao:.4f} mm, folga mín.={a.folga_min:.2f} mm; "
          f"{sum(x.valido for x in avaliacoes)}/{len(avaliacoes)} válidos")
    escrever_csv(os.path.join(args.saida, f"{args.prefixo}_avaliacoes.csv"),
                 avaliacoes)
    with open(os.path.join(args.saida, f"{args.prefixo}_metricas.json"),
              "w", encoding="utf-8") as f:
        json.dump({"baseline": asdict(base), "melhor": asdict(melhor)}, f,
                  ensure_ascii=False, indent=2, default=lambda d: asdict(d))
    d = a.design
    macho = perfil_macho_demonstrador(d.N1, d.r1e, d.r1i, d.land_deg,
                                      d.raiz_deg_esq, d.raiz_deg_dir, d.r_filete)
    pars = Params(C=d.C, N1=d.N1, R1a=d.r1e, R1r=d.r1i, folga=d.folga,
                  twist_macho=d.twist_macho, L=d.L, prefixo=args.prefixo,
                  saida=os.path.abspath(args.saida))
    femea = envelope_femea(pars, macho)
    pen, folga_min = verifica_2d(macho, femea + [d.C, 0.0])
    if pen > 0.01:
        sys.exit("INTERFERÊNCIA 2D na verificação final")
    print(f"verificação final: penetração={pen:.4f} mm, folga mín.={folga_min:.2f} mm")
    figura_corte(pars, macho, femea + [d.C, 0.0])
    if args.solidos:
        constroi_solidos(pars, macho, femea)
    print("OK")


if __name__ == "__main__":
    main()
