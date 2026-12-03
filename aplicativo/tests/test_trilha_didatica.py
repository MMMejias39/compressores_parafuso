"""Testes da trilha didática e da associação com a apresentação."""

from compressor_sim import trilha_didatica as td


def test_ids_unicos():
    ids = [m.id for m in td.TRILHA_ANATOMIA_DIAGNOSTICO]
    assert len(ids) == len(set(ids))


def test_todos_modulos_tem_apresentacao():
    for modulo in td.TRILHA_ANATOMIA_DIAGNOSTICO:
        assert modulo.slides_dir, modulo.id
        assert modulo.slides_paginas, modulo.id
        assert modulo.slides_titulo, modulo.id
        ini, fim = modulo.slides_paginas
        slides = td.slides_do_modulo(modulo.id)
        assert slides, f"sem slides para {modulo.id}"
        assert len(slides) == fim - ini + 1, (modulo.id, len(slides), ini, fim)
        assert all(p.suffix == ".png" for p in slides)
