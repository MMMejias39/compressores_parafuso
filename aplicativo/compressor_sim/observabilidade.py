"""Observabilidade, incerteza e custo da instrumentação.

Responde a três perguntas para um ativo:

1. Quanto da instrumentação necessária está disponível e com qualidade?
2. Qual a incerteza resultante nos indicadores de operação e controle?
3. Quanto custa conviver com essa incerteza e quanto custaria fechar a lacuna?

**Nenhum número deste módulo vem de equação do Volume II.** Pesos de
subsistema, classes de incerteza de instrumento, prior de sensor ausente e
premissas econômicas são parâmetros `ASSUMIDO` — a convenção do projeto para
valor que o livro não fecha (ver `CONTEXTO_kimi.md`, seção 5). Todos estão
reunidos em `PARAMETROS_ASSUMIDOS`, que o aplicativo exibe ao usuário junto dos
resultados. Servem para planejamento e comparação relativa entre lacunas, não
para orçamento de engenharia nem para justificar investimento.
"""

from __future__ import annotations

import math
from dataclasses import dataclass, field
from typing import Any, Dict, Iterable, List, Mapping, Optional

from . import pi_telemetry, protocolos

# ASSUMIDO — peso relativo de cada subsistema para a operação e o controle.
# Critério: 3 = grandeza de controle ou de proteção; 2 = grandeza de
# desempenho; 1 = grandeza de contexto. Não há equação do livro para isso.
PESO_SUBSISTEMA: Dict[str, float] = {
    "Compressão Estágio LP": 3.0,
    "Compressão Estágio HP": 3.0,
    "Painel Elétrico / MCC": 3.0,
    "Transmissão / Eixos": 3.0,
    "Intercooler": 2.0,
    "Aftercooler": 2.0,
    "Secagem PSA": 2.0,
    "Vaso de Pressão (Air Receiver)": 2.0,
    "Circuito de Lubrificação": 2.0,
    "Filtragem de Linha": 1.0,
    "Header / Distribuição": 1.0,
}

# ASSUMIDO — incerteza relativa típica do instrumento por unidade de medida,
# na ordem de grandeza das classes de exatidão usuais de instrumentação
# industrial. Não substitui o certificado de calibração do ponto real.
INCERTEZA_POR_UNIDADE: Dict[str, float] = {
    "V": 0.005, "A": 0.010, "Hz": 0.001, "kW": 0.010, "rpm": 0.002,
    "bar": 0.005, "mbar": 0.010, "°C": 0.005, "K": 0.002,
    "m³/min": 0.015, "kg/s": 0.015, "kg/h": 0.015,
    "mm/s": 0.050, "µm": 0.020, "N·m": 0.015, "%": 0.010,
    "ppm": 0.020, "-": 0.010,
}
# ASSUMIDO — prior conservador aplicado quando não há medição no ponto: sem
# sensor, a grandeza vem de estimativa ou de correlação, e 35% é a ordem de
# grandeza adotada para penalizar a lacuna. É o parâmetro mais sensível do
# módulo: ele domina a incerteza resultante e, por consequência, o custo.
INCERTEZA_SENSOR_AUSENTE = 0.35


def formatar_reais(valor: float, casas: int = 0) -> str:
    """Formata valor monetário na convenção PT-BR (ponto de milhar, vírgula decimal)."""
    texto = f"{valor:,.{casas}f}"
    return texto.replace(",", "\x00").replace(".", ",").replace("\x00", ".")


def formatar_numero(valor: float, casas: int = 1) -> str:
    """Formata número na convenção PT-BR."""
    return formatar_reais(valor, casas)

# Registro dos parâmetros ASSUMIDO deste módulo, na forma que o aplicativo exibe
# ao usuário. A convenção do projeto exige que valor não fechado pelo livro seja
# sinalizado no código **e** na interface; esta lista é a fonte dessa exibição.
PARAMETROS_ASSUMIDOS: List[Dict[str, str]] = [
    {
        "Parâmetro": "Peso do subsistema",
        "Valor": "1 a 3 (ver PESO_SUBSISTEMA)",
        "Por que é assumido": "Nenhuma equação do Volume II hierarquiza subsistemas; o critério é de engenharia (controle/proteção = 3, desempenho = 2, contexto = 1).",
    },
    {
        "Parâmetro": "Incerteza do instrumento",
        "Valor": "0,1% a 5,0% por unidade (ver INCERTEZA_POR_UNIDADE)",
        "Por que é assumido": "Ordem de grandeza das classes de exatidão usuais; o valor real vem do certificado de calibração de cada ponto.",
    },
    {
        "Parâmetro": "Prior de sensor ausente",
        "Valor": f"{100 * INCERTEZA_SENSOR_AUSENTE:.0f}%",
        "Por que é assumido": "Penalidade atribuída a grandeza obtida por estimativa em vez de medição. É o parâmetro que mais influencia a incerteza e o custo calculados.",
    },
    {
        "Parâmetro": "Incerteza do transporte",
        "Valor": "0,05% a 2,0% (ver protocolos.TRANSPORTES_PADRAO)",
        "Por que é assumido": "Acréscimo típico de quantização, latência e perda de pacote por protocolo; não medido nos enlaces desta planta.",
    },
    {
        "Parâmetro": "Penalidade da imprecisão",
        "Valor": "fração da conta de energia (padrão 30%)",
        "Por que é assumido": "Representa quanto da energia fica sob decisão imprecisa. Não há medição que feche esse acoplamento; é o parâmetro de maior arbítrio do custo.",
    },
    {
        "Parâmetro": "CAPEX e OPEX por ponto",
        "Valor": "R$ 4.500 por sensor; 8% ao ano",
        "Por que é assumido": "Ordem de grandeza de transmissor industrial instalado e de calibração anual. Substituir por cotação antes de qualquer decisão de compra.",
    },
    {
        "Parâmetro": "Risco de parada",
        "Valor": "2% de eventos/ano, 24 h por evento",
        "Por que é assumido": "Frequência e duração plausíveis de evento não detectado. O custo horário de parada nasce em zero e deve ser informado pela planta.",
    },
]


def tabela_premissas(premissas: Optional["PremissasCusto"] = None) -> List[Dict[str, str]]:
    """Parâmetros ASSUMIDO com o valor em uso, para exibição na interface."""
    premissas = premissas or PremissasCusto()
    linhas = [dict(linha) for linha in PARAMETROS_ASSUMIDOS]
    for linha in linhas:
        if linha["Parâmetro"] == "Penalidade da imprecisão":
            linha["Valor"] = f"{100 * premissas.fator_penalidade_imprecisao:.0f}% da conta de energia"
        elif linha["Parâmetro"] == "CAPEX e OPEX por ponto":
            linha["Valor"] = (
                f"R$ {formatar_reais(premissas.capex_por_sensor_brl)} por sensor; "
                f"{100 * premissas.opex_frac_ano:.0f}% ao ano"
            )
        elif linha["Parâmetro"] == "Risco de parada":
            linha["Valor"] = (
                f"{formatar_numero(100 * premissas.prob_falha_ano)}% de eventos/ano, "
                f"{premissas.horas_parada_evento:.0f} h por evento, "
                f"R$ {formatar_reais(premissas.custo_parada_brl_h)}/h"
            )
    return linhas


@dataclass(frozen=True)
class PremissasCusto:
    """Premissas editáveis de energia, perda por imprecisão e instrumentação.

    Todos os valores padrão são **ASSUMIDO**: ordens de grandeza de planejamento,
    não dados da instalação. O custo de parada nasce em zero de propósito — só
    quem conhece a planta sabe quanto vale uma hora parada, e enquanto esse valor
    não for informado o termo de risco permanece nulo e é relatado como tal.
    """

    custo_energia_brl_kwh: float = 0.75   # ASSUMIDO — tarifa industrial média
    horas_ano: float = 8000.0             # ASSUMIDO — regime quase contínuo
    fator_penalidade_imprecisao: float = 0.30  # ASSUMIDO — fração da energia sob risco
    capex_por_sensor_brl: float = 4500.0  # ASSUMIDO — transmissor + instalação
    opex_frac_ano: float = 0.08           # ASSUMIDO — calibração e manutenção/ano
    custo_parada_brl_h: float = 0.0       # informar o valor da planta; 0 anula o risco
    prob_falha_ano: float = 0.02          # ASSUMIDO — eventos/ano não detectados
    horas_parada_evento: float = 24.0     # ASSUMIDO — duração de um evento


@dataclass
class ResultadoObservabilidade:
    cobertura_pct: float
    incerteza_pct: float
    potencia_kw: float
    energia_anual_kwh: float
    custo_anual_energia: float
    custo_anual_imprecisao: float
    custo_anual_risco: float
    custo_total_anual: float
    capex_lacuna: float
    opex_anual_lacuna: float
    payback_anos: Optional[float]
    faltantes: List[Dict[str, Any]] = field(default_factory=list)
    por_subsistema: List[Dict[str, Any]] = field(default_factory=list)
    por_transporte: List[Dict[str, Any]] = field(default_factory=list)
    recomendacoes: List[str] = field(default_factory=list)
    avisos: List[str] = field(default_factory=list)


def _incerteza_relativa(unidade: str) -> float:
    return INCERTEZA_POR_UNIDADE.get(unidade, 0.015)


def _sufixo(tag: str) -> str:
    return tag.split(":", 1)[1] if ":" in tag else tag


def _disponivel(item: Optional[Mapping[str, Any]]) -> bool:
    if item is None:
        return False
    if str(item.get("qualidade") or "Good") != "Good":
        return False
    valor = item.get("valor")
    if valor is None:
        return False
    if isinstance(valor, (int, float)) and not isinstance(valor, bool):
        return math.isfinite(float(valor))
    return True


def _catalogo_sensores(prefixo: str = "CMP01") -> List[Any]:
    return [t for t in pi_telemetry.obter_catalogo_tags_pi(prefixo) if t.tipo != "Calculated"]


def avaliar(
    snapshot: Mapping[str, Mapping[str, Any]],
    *,
    tags_ausentes: Iterable[str] = (),
    potencia_kw: float = 0.0,
    premissas: Optional[PremissasCusto] = None,
    prefixo: str = "CMP01",
    transportes: Optional[Mapping[str, protocolos.Transporte]] = None,
) -> ResultadoObservabilidade:
    """Avalia cobertura, incerteza e custo para o snapshot informado."""
    premissas = premissas or PremissasCusto()
    ausentes = {_sufixo(t) for t in tags_ausentes}

    por_subsistema: Dict[str, Dict[str, float]] = {}
    por_transporte: Dict[str, Dict[str, Any]] = {}
    faltantes: List[Dict[str, Any]] = []
    num = 0.0
    den = 0.0
    soma_peso = 0.0
    soma_peso_disponivel = 0.0

    for tag in _catalogo_sensores(prefixo):
        sufixo = tag.tag.split(":", 1)[1] if ":" in tag.tag else tag.tag
        peso = PESO_SUBSISTEMA.get(tag.subsistema, 1.0)
        item = None if sufixo in ausentes else snapshot.get(tag.tag)
        transporte = (transportes or {}).get(tag.tag) or protocolos.transporte_para_tag(tag.subsistema)
        conf = max(0.0, min(1.0, transporte.confiabilidade))
        disp = _disponivel(item) and conf > 0.0
        u_base = _incerteza_relativa(tag.unidade)
        u = (u_base ** 2 + transporte.incerteza_extra ** 2 + ((1.0 - conf) * INCERTEZA_SENSOR_AUSENTE) ** 2) ** 0.5
        if not disp:
            u = max(INCERTEZA_SENSOR_AUSENTE, u)
        tr = por_transporte.setdefault(
            transporte.id,
            {"Transporte": transporte.id, "Protocolo": transporte.protocolo, "Meio": transporte.meio,
             "Pontos": 0, "Disponíveis": 0, "Confiabilidade (%)": round(100*conf, 2),
             "Amostragem (s)": transporte.taxa_amostragem_s, "Latência (ms)": transporte.latencia_ms}
        )
        tr["Pontos"] += 1
        if disp:
            tr["Disponíveis"] += 1
        if not disp:
            faltantes.append({
                "tag": tag.tag,
                "sufixo": sufixo,
                "descricao": tag.descricao,
                "subsistema": tag.subsistema,
                "unidade": tag.unidade,
                "peso": peso,
                "impacto": peso * (u ** 2),
            })
        num += peso * (u ** 2)
        den += peso
        soma_peso += peso
        if disp:
            soma_peso_disponivel += peso * conf

        sub = por_subsistema.setdefault(
            tag.subsistema, {"peso": 0.0, "num": 0.0, "den": 0.0, "disp": 0.0, "total": 0.0}
        )
        sub["peso"] += peso
        sub["num"] += peso * (u ** 2)
        sub["den"] += peso
        sub["total"] += 1
        if disp:
            sub["disp"] += 1

    incerteza = math.sqrt(num / den) if den else 0.0
    cobertura = 100.0 * soma_peso_disponivel / soma_peso if soma_peso else 0.0

    energia = max(0.0, potencia_kw) * premissas.horas_ano
    custo_energia = energia * premissas.custo_energia_brl_kwh
    custo_imprecisao = custo_energia * incerteza * premissas.fator_penalidade_imprecisao
    custo_risco = (
        incerteza
        * premissas.prob_falha_ano
        * premissas.custo_parada_brl_h
        * premissas.horas_parada_evento
    )
    total = custo_imprecisao + custo_risco

    capex = len(faltantes) * premissas.capex_por_sensor_brl
    opex = capex * premissas.opex_frac_ano
    # ASSUMIDO — a economia potencial é estimada pela fração da incerteza
    # ponderada atribuível às lacunas; supõe que fechar a lacuna elimina a
    # parcela de custo correspondente, o que é um limite superior otimista.
    peso_lacuna = sum(f["impacto"] for f in faltantes)
    fracao_lacuna = peso_lacuna / num if num else 0.0
    economia = total * fracao_lacuna
    # Payback simples: o CAPEX é único e o OPEX é recorrente, logo o OPEX entra
    # abatendo a economia anual, não somado ao investimento. Se o OPEX consome a
    # economia, o investimento não se paga e o payback é indefinido.
    economia_liquida = economia - opex
    payback = (capex / economia_liquida) if economia_liquida > 1e-9 else None

    linhas = []
    for subsistema, v in sorted(por_subsistema.items(), key=lambda kv: -kv[1]["den"]):
        linhas.append({
            "Subsistema": subsistema,
            "Sensores": int(v["total"]),
            "Disponíveis": int(v["disp"]),
            "Cobertura (%)": round(100.0 * v["disp"] / v["total"], 1) if v["total"] else 0.0,
            "Incerteza (%)": round(100.0 * math.sqrt(v["num"] / v["den"]), 2) if v["den"] else 0.0,
            "Peso": v["peso"],
        })

    faltantes.sort(key=lambda f: -f["impacto"])
    recomendacoes = [
        f"Priorizar {f['tag']} ({f['descricao']}, {f['subsistema']}): maior impacto na incerteza."
        for f in faltantes[:3]
    ]
    if not faltantes:
        recomendacoes = ["Instrumentação completa para o catálogo atual; revisar apenas qualidade e calibração."]

    avisos: List[str] = []
    if premissas.custo_parada_brl_h <= 0.0:
        avisos.append(
            "Custo horário de parada não informado: o termo de risco está nulo e o "
            "custo total mostra apenas a parcela energética da imprecisão."
        )
    if payback is None and faltantes:
        avisos.append(
            "Com estas premissas o investimento não se paga: o OPEX anual da "
            "instrumentação faltante consome a economia estimada."
        )

    return ResultadoObservabilidade(
        cobertura_pct=round(cobertura, 1),
        incerteza_pct=round(100.0 * incerteza, 2),
        potencia_kw=potencia_kw,
        energia_anual_kwh=energia,
        custo_anual_energia=custo_energia,
        custo_anual_imprecisao=custo_imprecisao,
        custo_anual_risco=custo_risco,
        custo_total_anual=total,
        capex_lacuna=capex,
        opex_anual_lacuna=opex,
        payback_anos=payback,
        faltantes=faltantes,
        por_subsistema=linhas,
        por_transporte=list(por_transporte.values()),
        recomendacoes=recomendacoes,
        avisos=avisos,
    )
