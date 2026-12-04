"""Fonte de telemetria via gateway HTTP somente leitura."""

from __future__ import annotations

import json
from datetime import datetime
from typing import Any, Dict, Mapping, Optional
from urllib.error import HTTPError, URLError
from urllib.request import Request, urlopen

from .telemetria.contrato import TelemetryFrame, frame_from_snapshot


class HttpSourceError(RuntimeError):
    """Falha de transporte, autenticação ou contrato do gateway."""


class HttpSource:
    """Lê o snapshot do gateway e o converte para o contrato de telemetria."""

    kind = "field"

    def __init__(
        self,
        base_url: str,
        *,
        token: Optional[str] = None,
        asset_id: str = "CMP01",
        timeout: float = 5.0,
    ) -> None:
        self.base_url = base_url.rstrip("/")
        self.token = token
        self.asset_id = asset_id
        self.timeout = timeout

    def snapshot(self) -> TelemetryFrame:
        headers = {"Accept": "application/json"}
        if self.token:
            headers["Authorization"] = f"Bearer {self.token}"
        request = Request(f"{self.base_url}/snapshot", headers=headers)
        try:
            with urlopen(request, timeout=self.timeout) as response:
                payload = json.load(response)
        except HTTPError as exc:
            raise HttpSourceError(f"gateway respondeu HTTP {exc.code}") from exc
        except URLError as exc:
            raise HttpSourceError(f"gateway inacessível: {exc.reason}") from exc
        except (OSError, ValueError) as exc:
            raise HttpSourceError(f"resposta inválida do gateway: {exc}") from exc

        tags: Mapping[str, Mapping[str, Any]] = payload.get("tags") or {}
        convertidas: Dict[str, Dict[str, Any]] = {}
        for tag, item in tags.items():
            row = dict(item)
            ts = row.get("timestamp")
            if isinstance(ts, str):
                try:
                    row["timestamp"] = datetime.fromisoformat(ts)
                except ValueError:
                    row.pop("timestamp", None)
            convertidas[tag] = row
        return frame_from_snapshot(
            convertidas,
            source="field",
            asset_id=str(payload.get("asset_id") or self.asset_id),
            scenario_id=str(payload.get("scenario_id") or "gateway"),
        )

    def close(self) -> None:
        return None
