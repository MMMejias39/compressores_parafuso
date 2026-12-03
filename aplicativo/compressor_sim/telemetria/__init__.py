"""Contrato de telemetria e fontes de dados do gêmeo digital.

A mesma interface atende três origens previstas no projeto:

- ``simulated``: a física do simulador (fonte atual);
- ``replay``: uma sessão gravada, reproduzida para treinamento;
- ``field``: equipamento real, via gateway somente leitura.

As fases 2 e 4 acrescentam ``ReplaySource`` e ``HttpSource`` sem mudar o
contrato consumido pelo aplicativo.
"""

from .contrato import TagValue, TelemetryFrame, TelemetrySource, frame_from_snapshot
from .fontes import SimulatedSource

__all__ = [
    "TagValue",
    "TelemetryFrame",
    "TelemetrySource",
    "frame_from_snapshot",
    "SimulatedSource",
]
