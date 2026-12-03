"""Testes do contrato de telemetria e da fonte simulada."""

from datetime import datetime
import math

import pytest

from compressor_sim.telemetria import SimulatedSource, TelemetryFrame, frame_from_snapshot


def _snapshot(valor=1.23, qualidade="Good"):
    return {
        "CMP01:LP_PSUC": {
            "tag": "CMP01:LP_PSUC",
            "descricao": "Pressão de sucção LP",
            "ponto": "PT-101",
            "subsistema": "Estágio LP",
            "unidade": "bar",
            "valor": valor,
            "qualidade": qualidade,
            "status_alarme": "NORMAL",
            "timestamp": datetime(2026, 12, 3, 10, 0, 0),
            "tag_livro": "P_suc,LP",
            "tipo": "Analog",
        }
    }


def test_frame_from_snapshot_preserva_metadados():
    frame = frame_from_snapshot(_snapshot(), source="simulated", asset_id="CMP01", scenario_id="teste")
    assert isinstance(frame, TelemetryFrame)
    assert frame.source == "simulated"
    assert frame.scenario_id == "teste"
    tv = frame.tags["CMP01:LP_PSUC"]
    assert tv.value == pytest.approx(1.23)
    assert tv.unit == "bar"
    assert tv.quality == "Good"
    assert tv.book_tag == "P_suc,LP"


def test_as_snapshot_reconstroi_formato_legado():
    frame = frame_from_snapshot(_snapshot(), source="simulated", asset_id="CMP01")
    snap = frame.as_snapshot()
    item = snap["CMP01:LP_PSUC"]
    assert item["valor"] == pytest.approx(1.23)
    assert item["unidade"] == "bar"
    assert item["status_alarme"] == "NORMAL"
    assert item["timestamp"] == datetime(2026, 12, 3, 10, 0, 0)


def test_valor_nao_finito_vira_qualidade_bad():
    frame = frame_from_snapshot(_snapshot(valor=math.nan), source="simulated", asset_id="CMP01")
    assert frame.tags["CMP01:LP_PSUC"].quality == "Bad"


def test_simulated_source_usa_provider_e_seed():
    visto = {}

    def provider(seed):
        visto["seed"] = seed
        return _snapshot(valor=2.0)

    src = SimulatedSource(snapshot_provider=provider, seed=7, scenario_id="cenario_x")
    frame = src.snapshot()
    assert visto["seed"] == 7
    assert frame.source == "simulated"
    assert frame.asset_id == "CMP01"
    assert frame.scenario_id == "cenario_x"
    assert frame.tags["CMP01:LP_PSUC"].value == pytest.approx(2.0)


def test_simulated_source_exige_dados_ou_provider():
    with pytest.raises(ValueError):
        SimulatedSource()
