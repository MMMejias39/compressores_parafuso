"""Testes de cobertura, incerteza e custo da instrumentação."""

import pytest

from compressor_sim import observabilidade, pi_telemetry


def _snapshot_completo():
    snap = {}
    for tag in pi_telemetry.obter_catalogo_tags_pi("CMP01"):
        snap[tag.tag] = {
            "tag": tag.tag,
            "descricao": tag.descricao,
            "subsistema": tag.subsistema,
            "unidade": tag.unidade,
            "valor": tag.valor_nom,
            "qualidade": "Good",
            "status_alarme": "NORMAL",
            "timestamp": None,
            "tipo": tag.tipo,
        }
    return snap


def test_cobertura_completa_sem_lacuna():
    r = observabilidade.avaliar(_snapshot_completo(), potencia_kw=40.0)
    assert r.cobertura_pct >= 99.0
    assert r.incerteza_pct > 0
    assert r.incerteza_pct < 5.0
    assert r.faltantes == []
    assert r.payback_anos is None


def test_lacuna_aumenta_incerteza_e_custo():
    snap = _snapshot_completo()
    completas = observabilidade.avaliar(snap, potencia_kw=40.0)
    ausentes = ["CMP01:LP_PSUC", "CMP01:HP_PDISC", "CMP01:MEC_VIB_RMS"]
    r = observabilidade.avaliar(snap, tags_ausentes=ausentes, potencia_kw=40.0)
    assert r.cobertura_pct < 100.0
    assert r.incerteza_pct > completas.incerteza_pct
    assert len(r.faltantes) == len(ausentes)
    assert r.capex_lacuna == pytest.approx(3 * observabilidade.PremissasCusto().capex_por_sensor_brl)
    assert r.custo_total_anual > 0
    assert r.recomendacoes


def test_qualidade_ruim_conta_como_ausente():
    snap = _snapshot_completo()
    snap["CMP01:LP_PSUC"]["qualidade"] = "Bad"
    r = observabilidade.avaliar(snap, potencia_kw=40.0)
    assert r.cobertura_pct < 100.0
    assert any(f["tag"] == "CMP01:LP_PSUC" for f in r.faltantes)


def test_potencia_zero_nao_gera_custo_energetico():
    r = observabilidade.avaliar(_snapshot_completo(), potencia_kw=0.0)
    assert r.custo_anual_energia == 0
    assert r.custo_anual_imprecisao == 0


def test_risco_so_existe_com_custo_de_parada_informado():
    """O termo de risco nasce nulo e só aparece quando a planta informa o valor."""
    snap = _snapshot_completo()
    sem_valor = observabilidade.avaliar(snap, tags_ausentes=["CMP01:LP_PSUC"], potencia_kw=40.0)
    assert sem_valor.custo_anual_risco == 0.0
    assert any("parada não informado" in a for a in sem_valor.avisos)

    com_valor = observabilidade.avaliar(
        snap,
        tags_ausentes=["CMP01:LP_PSUC"],
        potencia_kw=40.0,
        premissas=observabilidade.PremissasCusto(custo_parada_brl_h=12_000.0),
    )
    assert com_valor.custo_anual_risco > 0.0
    assert com_valor.custo_total_anual > sem_valor.custo_total_anual
    assert not any("parada não informado" in a for a in com_valor.avisos)


def test_risco_proporcional_a_duracao_do_evento():
    """Dobrar a duração do evento dobra o custo de risco (termo linear)."""
    snap = _snapshot_completo()
    base = observabilidade.avaliar(
        snap, potencia_kw=40.0,
        premissas=observabilidade.PremissasCusto(custo_parada_brl_h=10_000.0, horas_parada_evento=24.0),
    )
    dobro = observabilidade.avaliar(
        snap, potencia_kw=40.0,
        premissas=observabilidade.PremissasCusto(custo_parada_brl_h=10_000.0, horas_parada_evento=48.0),
    )
    assert dobro.custo_anual_risco == pytest.approx(2.0 * base.custo_anual_risco, rel=1e-9)


def test_payback_desconta_opex_da_economia_anual():
    """Payback simples é CAPEX / (economia anual − OPEX anual), não (CAPEX+OPEX)/economia."""
    snap = _snapshot_completo()
    ausentes = ["CMP01:LP_PSUC", "CMP01:HP_PDISC"]
    premissas = observabilidade.PremissasCusto(custo_parada_brl_h=50_000.0, opex_frac_ano=0.08)
    r = observabilidade.avaliar(snap, tags_ausentes=ausentes, potencia_kw=40.0, premissas=premissas)
    assert r.payback_anos is not None
    economia_liquida = r.capex_lacuna / r.payback_anos
    # A economia líquida precisa ser menor que a bruta: o OPEX recorrente a reduz.
    assert economia_liquida > 0
    assert economia_liquida < r.custo_total_anual


def test_payback_indefinido_quando_opex_consome_a_economia():
    """OPEX alto torna o investimento sem retorno, e isso é relatado, não escondido."""
    snap = _snapshot_completo()
    r = observabilidade.avaliar(
        snap,
        tags_ausentes=["CMP01:LP_PSUC"],
        potencia_kw=40.0,
        premissas=observabilidade.PremissasCusto(opex_frac_ano=10.0),
    )
    assert r.payback_anos is None
    assert any("não se paga" in a for a in r.avisos)


def test_incerteza_responde_ao_estimulo_do_prior():
    """Sensibilidade: elevar o prior de sensor ausente eleva a incerteza resultante."""
    snap = _snapshot_completo()
    ausentes = ["CMP01:LP_PSUC", "CMP01:HP_PDISC"]
    base = observabilidade.avaliar(snap, tags_ausentes=ausentes, potencia_kw=40.0)
    original = observabilidade.INCERTEZA_SENSOR_AUSENTE
    try:
        observabilidade.INCERTEZA_SENSOR_AUSENTE = original * 1.10
        elevado = observabilidade.avaliar(snap, tags_ausentes=ausentes, potencia_kw=40.0)
    finally:
        observabilidade.INCERTEZA_SENSOR_AUSENTE = original
    assert elevado.incerteza_pct > base.incerteza_pct


def test_parametros_assumidos_declarados_na_interface():
    """Todo parâmetro ASSUMIDO tem valor e justificativa para exibição na UI."""
    linhas = observabilidade.tabela_premissas(
        observabilidade.PremissasCusto(custo_parada_brl_h=15_000.0)
    )
    assert len(linhas) == len(observabilidade.PARAMETROS_ASSUMIDOS) >= 7
    for linha in linhas:
        assert linha["Parâmetro"] and linha["Valor"] and linha["Por que é assumido"]
    risco = next(l for l in linhas if l["Parâmetro"] == "Risco de parada")
    assert "15.000" in risco["Valor"]


def test_formatacao_numerica_em_convencao_ptbr():
    assert observabilidade.formatar_reais(1_234_567.0) == "1.234.567"
    assert observabilidade.formatar_reais(4500.5, 2) == "4.500,50"
    assert observabilidade.formatar_numero(2.0) == "2,0"
