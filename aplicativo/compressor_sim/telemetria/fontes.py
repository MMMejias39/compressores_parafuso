"""Fontes de telemetria disponíveis para o aplicativo."""

from __future__ import annotations

from typing import Any, Callable, Dict, Mapping, Optional

import numpy as np

from ..pi_telemetry import extrair_snapshot_pi
from .contrato import TelemetryFrame, frame_from_snapshot

SnapshotProvider = Callable[[int], Mapping[str, Mapping[str, Any]]]


class SimulatedSource:
    """Fonte que executa a física do simulador e entrega o snapshot resultante.

    O ``snapshot_provider`` existe para testes e para cenários didáticos que já
    trazem o dicionário pronto; em produção ele fica ``None`` e a fonte chama
    ``pi_telemetry.extrair_snapshot_pi`` com a semente informada.
    """

    kind = "simulated"

    def __init__(
        self,
        resultado_sim: Optional[Dict[str, Any]] = None,
        params: Optional[Dict[str, Any]] = None,
        *,
        asset_id: str = "CMP01",
        scenario_id: str = "operacao_normal",
        seed: int = 42,
        adicionar_ruido: bool = True,
        snapshot_provider: Optional[SnapshotProvider] = None,
    ) -> None:
        if snapshot_provider is None and (resultado_sim is None or params is None):
            raise ValueError("informe resultado_sim e params, ou snapshot_provider")
        self.resultado_sim = resultado_sim
        self.params = params
        self.asset_id = asset_id
        self.scenario_id = scenario_id
        self.seed = seed
        self.adicionar_ruido = adicionar_ruido
        self._provider = snapshot_provider

    def snapshot(self) -> TelemetryFrame:
        if self._provider is not None:
            snapshot = self._provider(self.seed)
        else:
            snapshot = extrair_snapshot_pi(
                self.resultado_sim,
                self.params,
                prefixo=self.asset_id,
                adicionar_ruido=self.adicionar_ruido,
                rng=np.random.default_rng(self.seed),
            )
        return frame_from_snapshot(
            snapshot,
            source=self.kind,
            asset_id=self.asset_id,
            scenario_id=self.scenario_id,
            meta={"seed": self.seed, "noise": self.adicionar_ruido},
        )

    def close(self) -> None:
        return None
