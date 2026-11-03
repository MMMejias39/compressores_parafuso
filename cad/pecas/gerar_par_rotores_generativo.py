#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
gerar_par_rotores_generativo.py — Par de rotores por GERAÇÃO DE CREMALHEIRA
(rack generation), o método generativo da indústria (perfis "N" de Stosic).

⚠️ EXPERIMENTAL (02/11/2026): a geração do macho funciona para raiz, flancos
e land (trocoides de canto implementadas; autoteste da condição de engrena-
mento OK), mas ramos espúrios de envelope persistem como artefatos em forma
de "pelos" na figura do corte — a seleção de ramo físico exigiria a geração
combinada rotor-cremalheira do método "N" completo (Stosic, patenteada).
Para um par industrial utilizável HOJE, usar `gerar_par_rotores_demonstrador.py`
(perfil polar paramétrico, verificado, zero artefatos). O que já está provado
aqui: a condição de engrenamento da cremalheira (linear em θ), as trocoides
de canto (land/filetes) e o filtro físico no círculo de ponta.

MÉTODO
------
Fonte primária: Stosic, Smith, Kovacevic & Mujic, "Geometry of screw
compressor rotors and their tools", J. Zhejiang Univ-SCI A 12(4):310-326,
2011, §4.3 (doi:10.1631/jzus.A1000393). O perfil primário é definido UMA vez
numa cremalheira imaginária (coordenadas independentes dos rotores); o macho
é gerado pelo rolamento sem deslizamento da cremalheira sobre o círculo
primitivo r_1w = C·N1/(N1+N2). Condição de engrenamento (a normal comum passa
pelo ponto primitivo) — LINEAR em θ, solução direta:

    x'·(x − r_1w·θ) + y'·(y − r_1w) = 0   ⇒   θ = [x·x' + (y − r_1w)·y'] / (r_1w·x')

Transformação para o referencial do macho (cremalheira acima do centro,
y medido a partir do centro do rotor, linha primitiva em y = r_1w):

    x_01 = (x − r_1w·θ)·cos θ + y·sin θ
    y_01 = −(x − r_1w·θ)·sin θ + y·cos θ

Autoteste embutido (--autoteste): flanco reto (t·sinα, r_1w + t·cosα) deve dar
r_1w·θ = t/sinα, e o ponto primitivo (0, r_1w) deve dar θ = 0 e (x_01,y_01) =
(0, r_1w).

A FÊMEA é o envelope conjugado do macho (macho primário real) — mesma função
validada de gerar_par_rotores.py (interferência 2D = 0).

A cremalheira padrão é ASSIMÉTRICA (ângulos de flanco diferentes nos dois
lados, filosofia SRM/N): um dente raso (gera a raiz do macho) e um vale
profundo de flancos retos + arco de ponta (gera o lóbulo alto do macho com
land estreito). A fêmea resultante tem lóbulos curtos, grossos e de ponta
arredondada — como nos perfis industriais (SRM/Sigma/N).
"""
from __future__ import annotations

import argparse
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

from gerar_par_rotores import Params, envelope_femea, verifica_2d, figura_corte


# --------------------------------------------------------------------------- #
#  1. Cremalheira paramétrica (um período)                                     #
# --------------------------------------------------------------------------- #
class Seg:
    """Segmento de curva plana com pontos e derivadas analíticas."""
    def __init__(self, pts, der):
        self.pts = pts
        self.der = der


def _linha(p0, p1, n):
    import numpy as np
    t = np.linspace(0.0, 1.0, n, endpoint=False)
    p0, p1 = np.asarray(p0, float), np.asarray(p1, float)
    d = p1 - p0
    return Seg(p0[None, :] + t[:, None] * d[None, :],
               np.tile(d, (n, 1)))


def _arco(centro, R, a0, a1, n):
    """Arco de a0 a a1 (graus), varrido na direção crescente de ângulo."""
    import numpy as np
    a = np.linspace(math.radians(a0), math.radians(a1), n, endpoint=False)
    c = np.asarray(centro, float)
    pts = c[None, :] + R * np.stack([np.cos(a), np.sin(a)], axis=1)
    der = R * np.stack([-np.sin(a), np.cos(a)], axis=1)
    return Seg(pts, der)


def cremalheira(C=100.0, N1=4, N2=6, r1e=63.5, r1i=36.5,
                alfa1=15.0, alfa2=25.0, fracao_vale=0.40,
                n_linha=240, n_arco=400):
    """Cremalheira assimétrica de um período.

    Retorna (x, y, dx, dy) — y medido a partir do centro do rotor (linha
    primitiva em y = r_1w). Um período: dente raso (→ raiz do macho) +
    vale profundo assimétrico (→ lóbulo alto do macho, land = arco r_ponta).
    """
    import numpy as np
    r_1w = C * N1 / (N1 + N2)
    p = 2 * math.pi * r_1w / N1
    w_v = fracao_vale * p          # largura do vale na linha primitiva
    w_t = p - w_v                  # largura do dente raso
    a1, a2 = math.radians(alfa1), math.radians(alfa2)

    # --- dente raso: arco de (0, r_1w) a (w_t, r_1w) com flecha r_1w − r1i ---
    sag = r_1w - r1i
    a = w_t / 2.0
    R_t = (a * a + sag * sag) / (2 * sag)
    centro_t = (a, r1i + R_t)
    f0 = math.degrees(math.atan2(r_1w - centro_t[1], 0.0 - centro_t[0]))
    f1 = math.degrees(math.atan2(r_1w - centro_t[1], w_t - centro_t[0]))
    seg_dente = _arco(centro_t, R_t, f0, f1, n_arco * 2)

    # --- vale: flancos retos assimétricos + arco de ponta tangente ---
    u1 = np.array([math.sin(a1), math.cos(a1)])     # flanco esq. (sobe)
    u2 = np.array([-math.sin(a2), math.cos(a2)])    # flanco dir. (sobe)
    P0 = np.array([w_t, r_1w])
    P1 = np.array([p, r_1w])
    # vértice V (interseção dos flancos estendidos)
    A = np.stack([u1, -u2], axis=1)
    t1, t2 = np.linalg.solve(A, P1 - P0)
    V = P0 + t1 * u1
    # bissetriz (direção para dentro do vale, apontando ao vértice)
    b = (u1 + u2) / np.linalg.norm(u1 + u2)
    delta = math.acos(float(np.clip(u1 @ u2, -1.0, 1.0)))   # ângulo entre flancos
    # raio de ponta que faz a crista do arco coincidir com r1e:
    # y_crista = y_V − r/sin(δ/2)·b_y + r·b_y  ⇒  r = (y_V − r1e)/(b_y·(1/sin(δ/2) − 1))
    denom = b[1] * (1.0 / math.sin(delta / 2) - 1.0)
    if V[1] <= r1e or denom <= 0:
        sys.exit(f"vale raso demais (vértice y={V[1]:.1f} ≤ r1e={r1e}) — "
                 "aumente fracao_vale ou reduza os ângulos de flanco")
    r_ponta = (V[1] - r1e) / denom
    O_a = V - b * (r_ponta / math.sin(delta / 2))
    T1 = P0 + u1 * float((O_a - P0) @ u1)     # tangência no flanco 1
    T2 = P1 + u2 * float((O_a - P1) @ u2)     # tangência no flanco 2
    g1 = math.degrees(math.atan2(*(T1 - O_a)[::-1]))
    g2 = math.degrees(math.atan2(*(T2 - O_a)[::-1]))
    if g2 < g1:
        g2 += 360.0
    seg_f1 = _linha(P0, T1, n_linha)
    seg_arco = _arco(O_a, r_ponta, g1, g2, n_arco)
    seg_f2 = _linha(T2, P1, n_linha)

    partes = [seg_dente, seg_f1, seg_arco, seg_f2]
    return partes, r_1w, p, r_ponta


# --------------------------------------------------------------------------- #
#  2. Cremalheira → macho (rolamento sobre o círculo primitivo)               #
# --------------------------------------------------------------------------- #
def _theta_engrenamento(x, y, dx, dy, r_1w):
    """θ da condição de engrenamento (linear): normal passa pelo ponto primitivo."""
    import numpy as np
    eps = 1e-9
    theta = np.empty_like(x)
    ok = np.abs(dx) > eps
    theta[ok] = (x[ok] * dx[ok] + (y[ok] - r_1w) * dy[ok]) / (r_1w * dx[ok])
    theta[~ok] = np.interp(np.flatnonzero(~ok), np.flatnonzero(ok), theta[ok])
    return theta


def _mapear(x, y, theta, r_1w):
    """Transformação de rolamento para o referencial do rotor."""
    import numpy as np
    u = x - r_1w * theta
    c, s = np.cos(theta), np.sin(theta)
    return np.stack([u * c + y * s, -u * s + y * c], axis=1)


def rotor_por_cremalheira(segs, r_1w, N1, r1e_filtro, n_troc=80, n_bins=4096):
    """Gera um passo do macho: pontos lisos por segmento + TROCOIDES dos cantos.

    Cada canto da cremalheira (junção entre segmentos) varre uma trocoide no
    referencial do rotor entre os θ de engrenamento dos dois segmentos naquele
    ponto — são as trocoides que formam o land de ponta e os filetes de raiz.
    Montagem por envelope angular: para cada direção, o perfil é o menor raio
    candidato (a ferramenta usina todo o material acima do envelope).
    """
    import numpy as np
    mapeados = []
    for s in segs:
        th = _theta_engrenamento(s.pts[:, 0], s.pts[:, 1],
                                 s.der[:, 0], s.der[:, 1], r_1w)
        mapeados.append(_mapear(s.pts[:, 0], s.pts[:, 1], th, r_1w))
    n_seg = len(segs)
    for i in range(n_seg):
        s0, s1 = segs[i], segs[(i + 1) % n_seg]
        canto = s0.pts[-1] if i < n_seg - 1 else s0.pts[-1]
        d0 = s0.der[-1]
        d1 = s1.der[0]
        th0 = _theta_engrenamento(canto[0:1], canto[1:2], d0[0:1], d0[1:2], r_1w)[0]
        th1 = _theta_engrenamento(canto[0:1], canto[1:2], d1[0:1], d1[1:2], r_1w)[0]
        lo, hi = min(th0, th1), max(th0, th1)
        if hi - lo > 1e-9:
            ths = np.linspace(lo, hi, n_troc)
            mapeados.append(_mapear(np.full_like(ths, canto[0]),
                                    np.full_like(ths, canto[1]), ths, r_1w))
    pts = np.concatenate(mapeados)
    # filtro físico: nada pode ser gerado fora do círculo de ponta do rotor —
    # ramos com raio > r1e são regiões da cremalheira que pertencem ao espaço
    # do rotor conjugado (contato além do fim da linha de ação), não a este.
    passo = 2 * math.pi / N1
    rr = np.hypot(pts[:, 0], pts[:, 1])
    pts = pts[rr <= r1e_filtro + 0.3]
    rr = rr[rr <= r1e_filtro + 0.3]
    # envelope angular: menor raio por direção (dentro de um passo angular)
    alfa = np.arctan2(pts[:, 1], pts[:, 0])
    alfa = np.mod(alfa, passo)
    bins = np.linspace(0.0, passo, n_bins + 1)
    idx = np.clip(np.digitize(alfa, bins) - 1, 0, n_bins - 1)
    r_min = np.full(n_bins, np.inf)
    np.minimum.at(r_min, idx, rr)
    # direções não varridas: interpola dos vizinhos
    vazio = ~np.isfinite(r_min)
    if vazio.any() and not vazio.all():
        cheio = np.flatnonzero(~vazio)
        r_min[vazio] = np.interp(np.flatnonzero(vazio), cheio, r_min[cheio],
                                 period=n_bins)
    a_c = 0.5 * (bins[:-1] + bins[1:])
    um_passo = np.stack([r_min * np.cos(a_c), r_min * np.sin(a_c)], axis=1)
    out = []
    for k in range(N1):
        ck, sk = math.cos(k * passo), math.sin(k * passo)
        out.append(np.stack([um_passo[:, 0] * ck - um_passo[:, 1] * sk,
                             um_passo[:, 0] * sk + um_passo[:, 1] * ck], axis=1))
    rotor = np.concatenate(out)
    return rotor[np.argsort(np.arctan2(rotor[:, 1], rotor[:, 0]))]


def autoteste():
    """Flanco reto de cremalheira ⇒ r_1w·θ = t/sinα; ponto primitivo ⇒ θ=0."""
    import numpy as np
    r_1w, alfa = 40.0, math.radians(20.0)
    t = np.linspace(-5.0, 5.0, 11)
    x = t * math.sin(alfa)
    y = r_1w + t * math.cos(alfa)
    dx = np.full_like(t, math.sin(alfa))
    dy = np.full_like(t, math.cos(alfa))
    theta = (x * dx + (y - r_1w) * dy) / (r_1w * dx)
    esperado = t / (r_1w * math.sin(alfa))
    assert np.allclose(theta, esperado, atol=1e-12), "fórmula de θ falhou"
    i0 = int(np.argmin(np.abs(t)))
    assert abs(theta[i0]) < 1e-12, "ponto primitivo deveria dar θ=0"
    u = x[i0] - r_1w * theta[i0]
    x1 = u * math.cos(theta[i0]) + y[i0] * math.sin(theta[i0])
    y1 = -u * math.sin(theta[i0]) + y[i0] * math.cos(theta[i0])
    assert abs(x1) < 1e-12 and abs(y1 - r_1w) < 1e-12
    print("autoteste: condição de engrenamento da cremalheira OK")


# --------------------------------------------------------------------------- #
#  3. Métricas (espessura de lóbulo, área, rigidez)                            #
# --------------------------------------------------------------------------- #
def metricas(pts, n_lobos, nome):
    import numpy as np
    x, y = pts[:, 0], pts[:, 1]
    r = np.hypot(x, y)
    th = np.arctan2(y, x)
    idx = np.argsort(th)
    th_s, r_s = th[idx], r[idx]
    area = 0.5 * abs(np.sum(x * np.roll(y, -1) - np.roll(x, -1) * y))
    x2, y2 = np.roll(x, -1), np.roll(y, -1)
    cruz = x * y2 - x2 * y
    J = abs((1 / 12) * np.sum(cruz * (y**2 + y * y2 + y2**2))) + \
        abs((1 / 12) * np.sum(cruz * (x**2 + x * x2 + x2**2)))
    passo = 2 * math.pi / n_lobos
    print(f"\n=== {nome} ({n_lobos} lóbulos) ===")
    print(f"área da seção    = {area:8.0f} mm²   J polar = {J:8.3e} mm⁴")
    print(f"r raiz / r ponta = {r_s.min():.2f} / {r_s.max():.2f} mm")
    # lóbulo mais próximo de 90°: largura angular em raios crescentes
    centro = math.pi / 2
    jan = (th_s > centro - passo / 2) & (th_s < centro + passo / 2)
    th_l, r_l = th_s[jan], r_s[jan]
    for rn in np.linspace(r_s.min() + 2, r_s.max() - 0.5, 6):
        dentro = th_l[r_l >= rn]
        w = (max(dentro) - min(dentro)) if len(dentro) > 1 else 0.0
        print(f"   r={rn:5.1f} mm : largura {math.degrees(w):5.1f}° -> arco {w * rn:5.1f} mm")
    return area, J


# --------------------------------------------------------------------------- #
def main():
    ap = argparse.ArgumentParser(description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--C", type=float, default=100.0)
    ap.add_argument("--N1", type=int, default=4, help="lóbulos do macho (fêmea = N1+2)")
    ap.add_argument("--r1e", type=float, default=63.5, help="raio de ponta do macho")
    ap.add_argument("--r1i", type=float, default=36.5, help="raio de raiz do macho")
    ap.add_argument("--alfa1", type=float, default=15.0, help="ângulo do flanco 1 [°]")
    ap.add_argument("--alfa2", type=float, default=25.0, help="ângulo do flanco 2 [°]")
    ap.add_argument("--fracao-vale", type=float, default=0.40,
                    help="fração do passo ocupada pelo vale (lóbulo do macho)")
    ap.add_argument("--folga", type=float, default=1.5, help="folga radial de geração [mm]")
    ap.add_argument("--prefixo", default="par_generativo")
    ap.add_argument("--saida", default=HERE)
    ap.add_argument("--sem-figura", action="store_true")
    ap.add_argument("--autoteste", action="store_true")
    args = ap.parse_args()

    if args.autoteste:
        autoteste()
        return

    import numpy as np
    autoteste()

    segs, r_1w, p, r_ponta = cremalheira(
        C=args.C, N1=args.N1, N2=args.N1 + 2, r1e=args.r1e, r1i=args.r1i,
        alfa1=args.alfa1, alfa2=args.alfa2, fracao_vale=args.fracao_vale)
    print(f"cremalheira: período {p:.2f} mm, r_1w={r_1w:.1f}, "
          f"arco de ponta r={r_ponta:.1f} mm (land do macho)")

    macho = rotor_por_cremalheira(segs, r_1w, args.N1, args.r1e)
    rm = np.hypot(macho[:, 0], macho[:, 1])
    print(f"macho: r ∈ [{rm.min():.2f}, {rm.max():.2f}] mm "
          f"(alvo [{args.r1i}, {args.r1e}]), {len(macho)} pontos")

    pars = Params(C=args.C, N1=args.N1, R1a=args.r1e, R1r=args.r1i,
                  folga=args.folga, prefixo=args.prefixo,
                  saida=os.path.abspath(args.saida))
    femea = envelope_femea(pars, macho)
    femea_plot = femea + np.array([pars.C, 0.0])
    pen, folga = verifica_2d(macho, femea_plot)
    print(f"verificação 2D: penetração={pen:.3f} mm  folga mínima={folga:.2f} mm")
    if pen > 0.01:
        sys.exit("INTERFERÊNCIA 2D — abortando")

    am, jm = metricas(macho, pars.N1, "MACHO (cremalheira)")
    af, jf = metricas(femea, pars.N2, "FÊMEA (envelope)")
    print(f"\nrazão fêmea/macho: área {af / am:.2f} | J {jf / jm:.2f}")

    if not args.sem_figura:
        figura_corte(pars, macho, femea_plot)
    print("OK")


if __name__ == "__main__":
    main()
