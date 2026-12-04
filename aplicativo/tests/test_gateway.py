"""Integração do gateway somente leitura com a fonte HTTP."""

import json
from datetime import datetime
from urllib.request import urlopen

import pytest

from compressor_sim import pi_telemetry
from compressor_sim.http_source import HttpSource, HttpSourceError
from gateway.servidor import iniciar_servidor


def _snapshot():
    return {
        tag.tag: {
            "tag": tag.tag,
            "descricao": tag.descricao,
            "ponto": tag.ponto,
            "subsistema": tag.subsistema,
            "unidade": tag.unidade,
            "valor": tag.valor_nom,
            "qualidade": "Good",
            "status_alarme": "NORMAL",
            "timestamp": datetime(2026, 12, 3, 10, 0, 0),
            "tag_livro": tag.tag_livro,
            "tipo": tag.tipo,
        }
        for tag in pi_telemetry.obter_catalogo_tags_pi("CMP01")
    }


@pytest.fixture()
def gateway():
    server, thread = iniciar_servidor(port=0, token="segredo", provider=_snapshot)
    try:
        yield f"http://127.0.0.1:{server.server_address[1]}"
    finally:
        server.shutdown()
        server.server_close()
        thread.join(timeout=2)


def test_health_sem_token(gateway):
    with urlopen(f"{gateway}/health", timeout=2) as response:
        assert response.status == 200
        assert json.load(response)["ok"] is True


def test_snapshot_com_token(gateway):
    frame = HttpSource(gateway, token="segredo").snapshot()
    assert frame.source == "field"
    assert frame.asset_id == "CMP01"
    assert "CMP01:LP_PSUC" in frame.tags
    assert frame.tags["CMP01:LP_PSUC"].quality == "Good"


def test_snapshot_sem_token_falha(gateway):
    with pytest.raises(HttpSourceError):
        HttpSource(gateway, token="errado").snapshot()


def test_gateway_inacessivel():
    with pytest.raises(HttpSourceError):
        HttpSource("http://127.0.0.1:9", timeout=0.5).snapshot()
