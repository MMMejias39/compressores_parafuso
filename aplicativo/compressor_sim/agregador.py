"""Agregação multi-fonte de telemetria com proveniência por tag.

Uma tag pode chegar por mais de um caminho (simulador, HART, OPC UA, MQTT,
SAP, API de terceiros, historian, arquivo ou manual). O agregador escolhe o
melhor valor disponível e guarda todas as leituras concorrentes para auditoria.
"""

from __future__ import annotations

from dataclasses import dataclass, field
from datetime import datetime
from typing import Any, Dict, List, Mapping, Optional, Protocol, Sequence

from .telemetria.contrato import TagValue, TelemetryFrame
from .telemetria.fontes import SimulatedSource
from .protocolos import Transporte, TransporteIndisponivel, criar_adaptador


@dataclass(frozen=True)
class LeituraTag:
    """Uma leitura de uma tag por uma fonte específica."""

    tag: str
    valor: Any
    unidade: str
    qualidade: str
    timestamp: datetime
    fonte_id: str
    protocolo: str
    meio: str
    prioridade: int = 0
    descricao: str = ""
    subsistema: str = ""
    ponto: str = ""
    book_tag: str = ""
    tag_type: str = ""

    def como_dict(self) -> Dict[str, Any]:
        return {
            "tag": self.tag,
            "fonte": self.fonte_id,
            "protocolo": self.protocolo,
            "meio": self.meio,
            "valor": self.valor,
            "qualidade": self.qualidade,
            "timestamp": self.timestamp,
            "prioridade": self.prioridade,
        }


class FonteDados(Protocol):
    id: str
    descricao: str
    protocolo: str
    meio: str
    disponivel: bool

    def ler(self, tags: Optional[Sequence[str]] = None) -> Mapping[str, LeituraTag]:
        """Retorna leituras indexadas pela tag."""


class FonteSimulada:
    """Adapta a fonte simulada existente ao contrato de fonte de dados."""

    id = "simulado"
    descricao = "Modelo físico do simulador"
    protocolo = "SIM"
    meio = "modelo"
    disponivel = True

    def __init__(self, source: SimulatedSource, prioridade: int = 100) -> None:
        self._source = source
        self._prioridade = prioridade

    def ler(self, tags: Optional[Sequence[str]] = None) -> Mapping[str, LeituraTag]:
        frame = self._source.snapshot()
        selecionadas = set(tags) if tags else None
        out: Dict[str, LeituraTag] = {}
        for tag, tv in frame.tags.items():
            if selecionadas is not None and tag not in selecionadas:
                continue
            out[tag] = LeituraTag(
                tag=tag, valor=tv.value, unidade=tv.unit, qualidade=tv.quality,
                timestamp=tv.timestamp, fonte_id=self.id, protocolo=self.protocolo,
                meio=self.meio, prioridade=self._prioridade,
                descricao=tv.description, subsistema=tv.subsystem,
                ponto=tv.point, book_tag=tv.book_tag, tag_type=tv.tag_type,
            )
        return out


class FonteTransporte:
    """Fonte baseada em um transporte previsto (campo, SAP, API, historian)."""

    def __init__(self, transporte: Transporte, fonte_id: Optional[str] = None, prioridade: int = 10) -> None:
        self.transporte = transporte
        self.id = fonte_id or transporte.id
        self.descricao = transporte.descricao
        self.protocolo = transporte.protocolo
        self.meio = transporte.meio
        self.disponivel = transporte.disponivel
        self._prioridade = prioridade
        self._adapter = criar_adaptador(transporte.id)

    def ler(self, tags: Optional[Sequence[str]] = None) -> Mapping[str, LeituraTag]:
        if not self.disponivel:
            return {}
        brutos = self._adapter.ler(tags or [])
        out: Dict[str, LeituraTag] = {}
        for tag, valor in brutos.items():
            out[tag] = LeituraTag(
                tag=tag, valor=valor, unidade="", qualidade="Good",
                timestamp=datetime.now(), fonte_id=self.id, protocolo=self.protocolo,
                meio=self.meio, prioridade=self._prioridade,
            )
        return out


@dataclass
class ResultadoAgregacao:
    frame: TelemetryFrame
    conflitos: List[Dict[str, Any]] = field(default_factory=list)
    lacunas: List[str] = field(default_factory=list)
    falhas: List[Dict[str, str]] = field(default_factory=list)


class Agregador:
    """Combina várias fontes e resolve conflito por prioridade/qualidade/recência."""

    def __init__(self, fontes: Sequence[FonteDados]) -> None:
        self.fontes = list(fontes)

    def snapshot(self, tags: Optional[Sequence[str]] = None) -> ResultadoAgregacao:
        por_tag: Dict[str, List[LeituraTag]] = {}
        falhas: List[Dict[str, str]] = []
        for fonte in self.fontes:
            if not fonte.disponivel:
                continue
            try:
                leituras = fonte.ler(tags)
            except (TransporteIndisponivel, OSError) as erro:
                # Enlace ausente ou falho é condição de operação, não defeito de
                # código: a fonte é descartada do frame e a causa fica registrada.
                # Qualquer outra exceção propaga — não se engole erro de programação.
                falhas.append({"fonte": fonte.id, "erro": f"{type(erro).__name__}: {erro}"})
                continue
            for tag, leitura in leituras.items():
                por_tag.setdefault(tag, []).append(leitura)

        escolhidas: Dict[str, TagValue] = {}
        origens: Dict[str, List[Dict[str, Any]]] = {}
        conflitos: List[Dict[str, Any]] = []
        for tag, leituras in por_tag.items():
            leituras.sort(
                key=lambda l: (l.qualidade == "Good", l.prioridade, l.timestamp),
                reverse=True,
            )
            melhor = leituras[0]
            escolhidas[tag] = TagValue(
                tag=tag, value=melhor.valor, unit=melhor.unidade,
                quality=melhor.qualidade, timestamp=melhor.timestamp,
                description=melhor.descricao, subsystem=melhor.subsistema,
                point=melhor.ponto, book_tag=melhor.book_tag, tag_type=melhor.tag_type,
            )
            origens[tag] = [l.como_dict() for l in leituras]
            valores = {(l.valor, l.qualidade) for l in leituras}
            if len(valores) > 1:
                conflitos.append({"tag": tag, "leituras": origens[tag]})

        agora = datetime.now()
        return ResultadoAgregacao(
            frame=TelemetryFrame(
                timestamp=agora,
                source="simulated" if any(f.id == "simulado" for f in self.fontes) else "field",
                asset_id="CMP01",
                tags=escolhidas,
                scenario_id="multi_fonte",
                meta={
                    "fontes": [
                        {"id": f.id, "descricao": f.descricao, "protocolo": f.protocolo,
                         "meio": f.meio, "disponivel": f.disponivel}
                        for f in self.fontes
                    ],
                    "origens": origens,
                },
            ),
            conflitos=conflitos,
            lacunas=sorted(set(tags or []) - set(escolhidas)),
            falhas=falhas,
        )
