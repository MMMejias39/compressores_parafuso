from __future__ import annotations

import pytest

from compressor_sim import frota_supervisorio, modelos_comerciais as mc


def test_catalogo_tem_fontes_e_cobertura_internacional():
    catalogo = mc.carregar_catalogo()
    assert len(catalogo) == 22
    assert all(modelo.fonte_url.startswith("https://") for modelo in catalogo)
    assert all(modelo.fad_max_m3_min > 0 for modelo in catalogo)


def test_header_misto_compativel():
    modelos = mc.modelos_por_ids([
        "atlas_zt75_vsd_10_4",
        "ingersoll_nirvana_sh75",
        "gardner_ultima_u75",
        "kaeser_csg75_at_8_6",
    ])
    resultado = mc.validar_header(modelos, setpoint_bar=8.6, demanda_m3_min=20.0)
    assert resultado.compativel
    assert resultado.fad_total_m3_min == pytest.approx(40.19)
    assert any("Modelos diferentes" in aviso for aviso in resultado.avisos)


def test_header_rejeita_setpoint_sem_interseccao_e_demanda_excessiva():
    modelos = mc.modelos_por_ids(["gardner_ultima_u75", "kaeser_csg75_at_8_6"])
    resultado = mc.validar_header(modelos, setpoint_bar=8.0, demanda_m3_min=50.0)
    assert not resultado.compativel
    assert any("Setpoint" in erro for erro in resultado.erros)
    assert any("excede" in erro for erro in resultado.erros)


def test_header_exige_controle_retencao_isolamento_e_protecao():
    modelos = mc.modelos_por_ids(["atlas_zt75_vsd_10_4", "ingersoll_nirvana_sh75"])
    resultado = mc.validar_header(
        modelos,
        setpoint_bar=9.0,
        demanda_m3_min=10.0,
        controlador_comum=False,
        retencao_individual=False,
        isolamento_individual=False,
        protecao_individual=False,
    )
    assert not resultado.compativel
    assert len(resultado.erros) == 4


def test_header_verifica_qualidade_do_ar():
    modelos = mc.modelos_por_ids(["atlas_zt75_vsd_10_4"])
    resultado = mc.validar_header(
        modelos,
        setpoint_bar=9.0,
        demanda_m3_min=5.0,
        qualidade_requerida="ISO 8573-1 Classe 1",
    )
    assert not resultado.compativel
    assert any("qualidade" in erro for erro in resultado.erros)


def test_modelos_desconhecidos_sao_rejeitados():
    with pytest.raises(ValueError, match="não catalogados"):
        mc.modelos_por_ids(["modelo_inexistente"])


def test_aplicacao_a_frota_preserva_instancias_e_registra_modelo():
    frota = frota_supervisorio.criar_frota_padrao_offshore(2)
    modelos = mc.modelos_por_ids(["atlas_zt75_vsd_10_4", "ingersoll_nirvana_sh75"])
    mc.configurar_frota_comercial(frota, modelos)
    assert frota[0].params["fad_m3_min"] == 12.0
    assert frota[1].params["fad_m3_min"] == 10.7
    assert frota[0].params["modelo_comercial_id"] == "atlas_zt75_vsd_10_4"
    assert "Ingersoll Rand" in frota[1].nome
