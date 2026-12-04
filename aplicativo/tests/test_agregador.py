"""Testes do agregador multi-fonte e do registro de protocolos."""

from datetime import datetime

import pytest

from compressor_sim import agregador, protocolos


def _leitura(tag, valor, prioridade, fonte):
    return agregador.LeituraTag(
        tag=tag, valor=valor, unidade="bar", qualidade="Good",
        timestamp=datetime(2026, 12, 3, 10, 0, 0), fonte_id=fonte,
        protocolo="HART", meio="4–20 mA", prioridade=prioridade,
    )


class _Fonte:
    disponivel = True

    def __init__(self, ident, leituras):
        self.id = ident
        self.descricao = ident
        self.protocolo = "HART"
        self.meio = "4–20 mA"
        self._leituras = leituras

    def ler(self, tags=None):
        return self._leituras


def test_conflito_resolvido_por_prioridade_e_origens_preservadas():
    a = _Fonte("a", {"CMP01:LP_PSUC": _leitura("CMP01:LP_PSUC", 1.0, 1, "a")})
    b = _Fonte("b", {"CMP01:LP_PSUC": _leitura("CMP01:LP_PSUC", 2.0, 10, "b")})
    res = agregador.Agregador([a, b]).snapshot()
    assert res.frame.tags["CMP01:LP_PSUC"].value == 2.0
    assert len(res.frame.meta["origens"]["CMP01:LP_PSUC"]) == 2
    assert len(res.conflitos) == 1


def test_tag_sem_fonte_vira_lacuna():
    res = agregador.Agregador([]).snapshot(tags=["CMP01:LP_PSUC"])
    assert res.lacunas == ["CMP01:LP_PSUC"]
    assert "CMP01:LP_PSUC" not in res.frame.tags


def test_transportes_cobrem_campo_e_corporativo():
    ids = {t.id for t in protocolos.listar_transportes()}
    assert {"hart", "opcua", "mqtt", "zigbee", "wifi", "modbus", "sap", "api", "historian", "csv", "manual"} <= ids


def test_adaptador_previsto_avisa_indisponibilidade():
    with pytest.raises(protocolos.TransporteIndisponivel):
        protocolos.criar_adaptador("opcua").ler(["CMP01:LP_PSUC"])


def test_nenhum_transporte_se_declara_disponivel_sem_adaptador_real():
    """Disponibilidade só pode ser afirmada quando houver adaptador de fato."""
    for transporte in protocolos.listar_transportes():
        assert transporte.disponivel is False, transporte.id
        assert transporte.motivo, transporte.id


def test_fonte_com_enlace_ausente_e_registrada_em_falhas():
    """Enlace indisponível é condição de operação: a fonte sai do frame e fica registrada."""
    class _FonteQuebrada:
        id = "opcua"
        descricao = "OPC UA"
        protocolo = "OPC UA"
        meio = "Ethernet"
        disponivel = True

        def ler(self, tags=None):
            raise protocolos.TransporteIndisponivel("sem servidor OPC UA")

    boa = _Fonte("sim", {"CMP01:LP_PSUC": _leitura("CMP01:LP_PSUC", 1.0, 100, "sim")})
    res = agregador.Agregador([boa, _FonteQuebrada()]).snapshot()
    assert res.frame.tags["CMP01:LP_PSUC"].value == 1.0
    assert len(res.falhas) == 1
    assert res.falhas[0]["fonte"] == "opcua"
    assert "TransporteIndisponivel" in res.falhas[0]["erro"]


def test_erro_de_programacao_na_fonte_nao_e_engolido():
    """Defeito de código propaga: o agregador não pode mascarar bug como lacuna."""
    class _FonteComBug:
        id = "bug"
        descricao = "fonte defeituosa"
        protocolo = "SIM"
        meio = "modelo"
        disponivel = True

        def ler(self, tags=None):
            raise TypeError("assinatura errada")

    with pytest.raises(TypeError):
        agregador.Agregador([_FonteComBug()]).snapshot()
