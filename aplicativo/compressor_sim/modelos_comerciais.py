"""Catálogo comercial e verificação preliminar de compressores em paralelo.

Os dados vêm das fontes oficiais registradas no catálogo JSON. A validação é
uma triagem de compatibilidade para simulação e treinamento; não substitui a
análise do fabricante, o projeto do header nem os procedimentos de segurança.
"""

from __future__ import annotations

import json
import math
from dataclasses import dataclass, field
from functools import lru_cache
from pathlib import Path
from typing import Any, Iterable


@dataclass(frozen=True)
class ModeloComercial:
    id: str
    fabricante: str
    modelo: str
    configuracao: str
    refrigeracao: str
    acionamento: str
    controle: str
    pressao_min_bar: float
    pressao_max_bar: float
    pressao_nominal_bar: float
    fad_min_m3_min: float
    fad_max_m3_min: float
    qualidade_ar: str
    fonte_url: str
    fonte_descricao: str
    data_consulta: str
    manutencao: str
    dimensoes_m: dict[str, float] = field(default_factory=dict)
    massa_kg: float | None = None
    potencia_nominal_kw: float | None = None
    ruido_db_a: float | None = None
    fonte_dimensoes_url: str | None = None
    fonte_dimensoes_descricao: str | None = None
    manual_url: str | None = None
    manual_descricao: str | None = None
    pais_origem: str | None = None

    @property
    def rotulo(self) -> str:
        return f"{self.fabricante} — {self.modelo}"


@dataclass(frozen=True)
class ResultadoCompatibilidade:
    compativel: bool
    erros: tuple[str, ...]
    avisos: tuple[str, ...]
    fad_total_m3_min: float
    pressao_min_comum_bar: float
    pressao_max_comum_bar: float


@lru_cache(maxsize=1)
def carregar_catalogo() -> tuple[ModeloComercial, ...]:
    caminho = Path(__file__).resolve().parents[2] / "catalogo" / "compressores_comerciais.json"
    with caminho.open(encoding="utf-8") as stream:
        dados = json.load(stream)
    return tuple(ModeloComercial(**item) for item in dados)


def modelos_por_ids(ids: Iterable[str]) -> list[ModeloComercial]:
    catalogo = {modelo.id: modelo for modelo in carregar_catalogo()}
    ids_unicos = list(dict.fromkeys(ids))
    desconhecidos = [id_ for id_ in ids_unicos if id_ not in catalogo]
    if desconhecidos:
        raise ValueError(f"Modelos não catalogados: {', '.join(desconhecidos)}")
    return [catalogo[id_] for id_ in ids_unicos]


def validar_header(
    modelos: list[ModeloComercial],
    setpoint_bar: float,
    demanda_m3_min: float,
    qualidade_requerida: str = "ISO 8573-1 Classe 0",
    controlador_comum: bool = True,
    retencao_individual: bool = True,
    isolamento_individual: bool = True,
    protecao_individual: bool = True,
) -> ResultadoCompatibilidade:
    erros: list[str] = []
    avisos: list[str] = []
    if not modelos:
        erros.append("Selecione pelo menos um modelo comercial.")
        return ResultadoCompatibilidade(False, tuple(erros), tuple(avisos), 0.0, math.nan, math.nan)

    pressao_min = max(modelo.pressao_min_bar for modelo in modelos)
    pressao_max = min(modelo.pressao_max_bar for modelo in modelos)
    fad_total = sum(modelo.fad_max_m3_min for modelo in modelos)

    if not math.isfinite(setpoint_bar) or not math.isfinite(demanda_m3_min) or demanda_m3_min <= 0:
        erros.append("Setpoint e demanda devem ser finitos; a demanda deve ser positiva.")
    if pressao_min > pressao_max:
        erros.append("As faixas de pressão documentadas não têm interseção.")
    elif not pressao_min <= setpoint_bar <= pressao_max:
        erros.append(
            f"Setpoint fora da interseção das faixas ({pressao_min:.2f}--{pressao_max:.2f} bar)."
        )
    if demanda_m3_min > fad_total:
        erros.append(
            f"Demanda ({demanda_m3_min:.2f} m³/min) excede a FAD máxima agregada ({fad_total:.2f} m³/min)."
        )

    qualidades = {modelo.qualidade_ar for modelo in modelos}
    if any(modelo.qualidade_ar != qualidade_requerida for modelo in modelos):
        erros.append(f"A qualidade de uma ou mais unidades não atende a {qualidade_requerida}.")

    if len(modelos) > 1 and not controlador_comum:
        erros.append("Unidades em paralelo exigem estratégia comum de controle e sequenciamento.")
    if not retencao_individual:
        erros.append("Cada unidade deve ter retenção individual para impedir refluxo do header.")
    if not isolamento_individual:
        erros.append("Cada unidade deve permitir isolamento individual para manutenção.")
    if not protecao_individual:
        erros.append("Cada unidade deve manter suas proteções e intertravamentos individuais.")

    if len({modelo.controle for modelo in modelos}) > 1:
        avisos.append("A frota mistura estratégias de controle; definir mestre, cascata e anti-ciclagem.")
    if len({modelo.fabricante for modelo in modelos}) > 1:
        avisos.append("Modelos diferentes exigem parâmetros, alarmes e manutenção específicos por unidade.")
    if any(modelo.fad_min_m3_min > 0 for modelo in modelos) and demanda_m3_min < sum(
        modelo.fad_min_m3_min for modelo in modelos
    ):
        avisos.append("A demanda está abaixo da soma das vazões mínimas documentadas; prever estágios em standby.")

    return ResultadoCompatibilidade(
        not erros,
        tuple(erros),
        tuple(avisos),
        fad_total,
        pressao_min,
        pressao_max,
    )


def configurar_frota_comercial(frota: list[Any], modelos: list[ModeloComercial]) -> None:
    """Aplica capacidade e identificação do catálogo às instâncias existentes.

    A geometria específica de cada airend não é inferida; os demais parâmetros
    físicos permanecem os do modelo de referência até serem documentados.
    """
    if len(frota) != len(modelos):
        raise ValueError("A frota e a seleção devem ter o mesmo número de unidades.")
    for maquina, modelo in zip(frota, modelos):
        maquina.nome = f"{maquina.id} — {modelo.rotulo}"
        maquina.params["fad_m3_min"] = modelo.fad_max_m3_min
        maquina.params["n_compressores"] = len(modelos)
        maquina.params["modelo_comercial_id"] = modelo.id
        maquina.params["pressao_nominal_bar"] = modelo.pressao_nominal_bar
