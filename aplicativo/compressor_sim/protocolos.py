"""Protocolos, meios físicos e qualidade de transporte da telemetria.

O contrato de telemetria não presume um protocolo único: cada tag pode chegar
por HART, OPC UA, MQTT, Zigbee, Wi-Fi, Modbus, arquivo ou entrada manual. Este
módulo descreve o transporte, sua confiabilidade, latência e incerteza extra.

Os adaptadores de campo ainda não abrem conexão real; eles existem para que a
configuração, a estimativa de incerteza e o custo sejam medidos desde já.
"""

from __future__ import annotations

from dataclasses import dataclass, replace
from typing import Dict, List, Mapping, Protocol, Sequence


class TransporteIndisponivel(RuntimeError):
    """Levantada quando um adaptador de campo ainda não tem gateway configurado."""


@dataclass(frozen=True)
class Transporte:
    """Descrição de um caminho de aquisição: protocolo, meio e qualidade."""

    id: str
    protocolo: str
    meio: str
    descricao: str
    taxa_amostragem_s: float
    latencia_ms: float
    confiabilidade: float          # 0..1 — disponibilidade esperada do enlace
    incerteza_extra: float         # relativa, somada à incerteza do instrumento
    custo_ponto_brl: float = 0.0   # custo de adequação por ponto
    disponivel: bool = False
    motivo: str = ""

    def como_dict(self) -> Dict[str, object]:
        return {
            "Transporte": self.id,
            "Protocolo": self.protocolo,
            "Meio": self.meio,
            "Amostragem (s)": self.taxa_amostragem_s,
            "Latência (ms)": self.latencia_ms,
            "Confiabilidade (%)": round(100.0 * self.confiabilidade, 2),
            "Incerteza extra (%)": round(100.0 * self.incerteza_extra, 2),
            "Custo/ponto (R$)": self.custo_ponto_brl,
            "Disponível": self.disponivel,
            "Observação": self.motivo,
        }


TRANSPORTES_PADRAO: Dict[str, Transporte] = {
    "hart": Transporte(
        "hart", "HART", "4–20 mA", "Instrumento de campo com HART sobre a malha de corrente",
        1.0, 200.0, 0.999, 0.001, 0.0, False, "requer modem/multiplexador HART",
    ),
    "opcua": Transporte(
        "opcua", "OPC UA", "Ethernet", "Servidor OPC UA do PLC/gateway industrial",
        0.5, 50.0, 0.999, 0.0005, 0.0, False, "requer servidor OPC UA",
    ),
    "mqtt": Transporte(
        "mqtt", "MQTT", "Ethernet / Wi-Fi", "Broker MQTT com tópicos por tag (Sparkplug B)",
        1.0, 100.0, 0.995, 0.001, 0.0, False, "requer broker MQTT",
    ),
    "zigbee": Transporte(
        "zigbee", "Zigbee", "802.15.4", "Rede de sensores sem fio de baixo consumo",
        5.0, 500.0, 0.970, 0.005, 0.0, False, "requer coordenador Zigbee",
    ),
    "wifi": Transporte(
        "wifi", "Wi-Fi", "802.11", "Sensor ou gateway Wi-Fi industrial",
        1.0, 100.0, 0.980, 0.003, 0.0, False, "requer rede Wi-Fi industrial",
    ),
    "modbus": Transporte(
        "modbus", "Modbus", "RS-485 / Ethernet", "Escravo Modbus RTU/TCP do painel elétrico",
        1.0, 100.0, 0.995, 0.0005, 0.0, False, "requer gateway Modbus",
    ),
    "csv": Transporte(
        "csv", "CSV / arquivo", "Arquivo", "Importação offline de histórico ou planilha",
        60.0, 0.0, 1.000, 0.0, 0.0, False, "requer arquivo de telemetria carregado",
    ),
    "manual": Transporte(
        "manual", "Manual", "Operador", "Leitura manual registrada em planilha ou formulário",
        3600.0, 5000.0, 0.900, 0.020, 0.0, False, "depende do operador",
    ),
    "historian": Transporte(
        "historian", "Historian", "HTTPS", "Série histórica do PI System ou historian equivalente",
        60.0, 1000.0, 0.999, 0.001, 0.0, False, "requer historian/API",
    ),
    "sap": Transporte(
        "sap", "SAP (OData/RFC)", "HTTPS", "Ativos, ordens e medições corporativas do SAP",
        300.0, 2000.0, 0.990, 0.005, 0.0, False, "requer serviço SAP/OData",
    ),
    "api": Transporte(
        "api", "API de terceiros", "HTTPS", "REST/GraphQL de terceiro (clima, energia, manutenção)",
        60.0, 500.0, 0.980, 0.005, 0.0, False, "requer endpoint e credencial",
    ),
    "sql": Transporte(
        "sql", "SQL", "TCP", "Tabela de medições em banco relacional",
        300.0, 1000.0, 0.995, 0.002, 0.0, False, "requer conexão de leitura",
    ),
}

# Mapa inicial por subsistema; pode ser sobrescrito por tag no aplicativo.
MAPA_SUBSISTEMA_TRANSPORTE: Dict[str, str] = {
    "Compressão Estágio LP": "hart",
    "Compressão Estágio HP": "hart",
    "Intercooler": "hart",
    "Aftercooler": "hart",
    "Secagem PSA": "opcua",
    "Vaso de Pressão (Air Receiver)": "opcua",
    "Painel Elétrico / MCC": "modbus",
    "Transmissão / Eixos": "opcua",
    "Filtragem de Linha": "mqtt",
    "Header / Distribuição": "mqtt",
    "Circuito de Lubrificação": "zigbee",
}


def transporte_para_tag(subsistema: str) -> Transporte:
    """Retorna o transporte padrão de um subsistema."""
    return TRANSPORTES_PADRAO.get(MAPA_SUBSISTEMA_TRANSPORTE.get(subsistema, "hart"), TRANSPORTES_PADRAO["hart"])


def listar_transportes() -> List[Transporte]:
    return list(TRANSPORTES_PADRAO.values())


def resumo_transportes() -> List[Dict[str, object]]:
    return [t.como_dict() for t in listar_transportes()]


def com_confiabilidade(transporte: Transporte, confiabilidade: float) -> Transporte:
    """Cópia do transporte com confiabilidade ajustada (0 simula queda)."""
    return replace(transporte, confiabilidade=max(0.0, min(1.0, confiabilidade)))


class AdaptadorTransporte(Protocol):
    """Interface mínima de leitura de um transporte."""

    transporte: Transporte

    def ler(self, tags: Sequence[str]) -> Mapping[str, object]:
        """Lê as tags e retorna valores brutos indexados por tag."""


class AdaptadorPrevisto:
    """Adaptador registrado, mas ainda sem gateway físico configurado."""

    def __init__(self, transporte: Transporte) -> None:
        self.transporte = transporte

    def ler(self, tags: Sequence[str]) -> Mapping[str, object]:
        raise TransporteIndisponivel(
            f"transporte '{self.transporte.id}' ({self.transporte.protocolo}) ainda não configurado: "
            f"{self.transporte.motivo}"
        )


def criar_adaptador(transporte_id: str) -> AdaptadorTransporte:
    """Cria o adaptador do transporte.

    Hoje **todos** os transportes retornam `AdaptadorPrevisto`: a configuração, a
    incerteza e o custo já são medidos, mas nenhum gateway real foi aberto. Por
    isso nenhum transporte deste registro se declara `disponivel=True` — a
    disponibilidade passa a valer quando o adaptador correspondente existir.
    """
    transporte = TRANSPORTES_PADRAO.get(transporte_id)
    if transporte is None:
        raise KeyError(f"transporte desconhecido: {transporte_id}")
    return AdaptadorPrevisto(transporte)
