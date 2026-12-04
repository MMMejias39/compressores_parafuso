"""Simulador de sistema de ar comprimido com compressor de parafuso.

Baseado nas equações do livro "Gêmeo Digital de Sistemas de Compressão
Offshore" (compressores.tex).
"""

from . import (
    agregador,
    calib_lm,
    cenarios_falha,
    constantes,
    dinamica,
    ekf,
    exergia,
    frota_supervisorio,
    modelos_comerciais,
    mpc,
    nucleo,
    observabilidade,
    pi_telemetry,
    protocolos,
    piml,
    psa_ciclo,
    pso,
    sistema,
    subsistemas,
    telemetria,
    treinamento_falhas,
    trilha_didatica,
    vae,
)
from .sistema import parametros_default, simular

__version__ = "0.2.0"
__all__ = [
    "parametros_default",
    "simular",
    "agregador",
    "calib_lm",
    "cenarios_falha",
    "constantes",
    "dinamica",
    "ekf",
    "exergia",
    "frota_supervisorio",
    "modelos_comerciais",
    "mpc",
    "nucleo",
    "observabilidade",
    "pi_telemetry",
    "protocolos",
    "piml",
    "psa_ciclo",
    "pso",
    "sistema",
    "subsistemas",
    "telemetria",
    "treinamento_falhas",
    "trilha_didatica",
    "vae",
]
