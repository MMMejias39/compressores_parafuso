import math

from otimizar_perfil import (Design, area_e_j, area_uniao_circulos, avaliar,
                             largura_minima_lobulo)


def test_area_uniao_circulos_disjoint_and_nested():
    assert math.isclose(area_uniao_circulos(2, 3, 10), math.pi * 13)
    assert math.isclose(area_uniao_circulos(2, 3, 1), math.pi * 9)


def test_area_uniao_circulos_symmetric_overlap():
    area = area_uniao_circulos(1, 1, 1)
    esperado = 2 * math.pi - 2 * (math.pi / 3 - math.sqrt(3) / 4)
    assert math.isclose(area, esperado)


def test_area_e_j_circle_polygon_approximation():
    import numpy as np
    a = np.linspace(0, 2 * math.pi, 2000, endpoint=False)
    pts = np.stack([np.cos(a), np.sin(a)], axis=1)
    area, j = area_e_j(pts)
    assert math.isclose(area, math.pi, rel_tol=1e-5)
    assert math.isclose(j, math.pi / 2, rel_tol=1e-5)


def test_baseline_valid_and_female_lobe_width_positive():
    resultado = avaliar(Design(), n_phi=360, n_psi=1024)
    assert resultado.valido, resultado.motivo
    assert resultado.penetracao <= 0.01
    assert resultado.area_livre > 0
    assert resultado.largura_min_femea > 12
