"""Contrato neutro de telemetria compartilhado pelas fontes."""

from __future__ import annotations

import math
from dataclasses import dataclass, field
from datetime import datetime
from typing import Any, Dict, List, Mapping, Optional, Protocol, runtime_checkable

SourceKind = str  # "simulated" | "replay" | "field"


@dataclass(frozen=True)
class TagValue:
    """Valor de uma tag em um instante, com qualidade e estado de alarme."""

    tag: str
    value: Any
    unit: str
    quality: str
    timestamp: datetime
    alarm: str = "NORMAL"
    description: str = ""
    subsystem: str = ""
    point: str = ""
    book_tag: str = ""
    tag_type: str = ""


@dataclass(frozen=True)
class TelemetryFrame:
    """Fotografia imutável de um ativo em um instante."""

    timestamp: datetime
    source: SourceKind
    asset_id: str
    tags: Mapping[str, TagValue] = field(default_factory=dict)
    scenario_id: Optional[str] = None
    meta: Mapping[str, Any] = field(default_factory=dict)

    def as_snapshot(self) -> Dict[str, Dict[str, Any]]:
        """Converte para o dicionário legado consumido pelas abas do app."""
        return {
            tag: {
                "tag": tv.tag,
                "descricao": tv.description,
                "ponto": tv.point,
                "subsistema": tv.subsystem,
                "unidade": tv.unit,
                "valor": tv.value,
                "qualidade": tv.quality,
                "status_alarme": tv.alarm,
                "timestamp": tv.timestamp,
                "tag_livro": tv.book_tag,
                "tipo": tv.tag_type,
            }
            for tag, tv in self.tags.items()
        }


@runtime_checkable
class TelemetrySource(Protocol):
    """Fonte de telemetria: o app só conhece este contrato."""

    kind: SourceKind
    asset_id: str

    def snapshot(self) -> TelemetryFrame:
        """Retorna a fotografia mais recente do ativo."""

    def close(self) -> None:
        """Libera conexões e recursos."""


def _is_bad(value: Any) -> bool:
    if value is None:
        return True
    if isinstance(value, (int, float)) and not isinstance(value, bool):
        return not math.isfinite(float(value))
    return False


def frame_from_snapshot(
    snapshot: Mapping[str, Mapping[str, Any]],
    *,
    source: SourceKind,
    asset_id: str,
    scenario_id: Optional[str] = None,
    meta: Optional[Mapping[str, Any]] = None,
) -> TelemetryFrame:
    """Converte o dicionário de snapshot do PI em um ``TelemetryFrame``."""
    items = list(snapshot.values())
    timestamp = items[0].get("timestamp") if items else None
    if not isinstance(timestamp, datetime):
        timestamp = datetime.now()

    tags: Dict[str, TagValue] = {}
    for tag, item in snapshot.items():
        value = item.get("valor")
        quality = str(item.get("qualidade") or "Good")
        if _is_bad(value):
            quality = "Bad"
        tags[tag] = TagValue(
            tag=str(item.get("tag") or tag),
            value=value,
            unit=str(item.get("unidade") or ""),
            quality=quality,
            timestamp=item.get("timestamp") if isinstance(item.get("timestamp"), datetime) else timestamp,
            alarm=str(item.get("status_alarme") or "NORMAL"),
            description=str(item.get("descricao") or ""),
            subsystem=str(item.get("subsistema") or ""),
            point=str(item.get("ponto") or ""),
            book_tag=str(item.get("tag_livro") or ""),
            tag_type=str(item.get("tipo") or ""),
        )

    return TelemetryFrame(
        timestamp=timestamp,
        source=source,
        asset_id=asset_id,
        tags=tags,
        scenario_id=scenario_id,
        meta=dict(meta or {}),
    )
