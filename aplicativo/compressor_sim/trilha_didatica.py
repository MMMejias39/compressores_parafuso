"""Trilha didática de anatomia e diagnóstico causal para compressores de parafuso oil-free.

Conteúdo educativo e quizzes de múltipla escolha voltados a operadores e técnicos de
manutenção. Não simula física nova: a parte prática usa os cenários de falha já
implementados em ``cenarios_falha.py`` e ``treinamento_falhas.py``.
"""

from __future__ import annotations

from dataclasses import dataclass, field
from pathlib import Path
from typing import Any, Dict, List, Optional, Tuple


@dataclass
class PerguntaQuiz:
    pergunta: str
    opcoes: List[str]
    resposta_correta: int  # índice em `opcoes`
    explicacao: str


@dataclass
class ModuloDidatico:
    id: str
    titulo: str
    topico: str  # 'anatomia', 'diagnostico', 'operacao'
    objetivo: str
    conceitos: List[str]
    cenario_relacionado_id: Optional[str]  # id em cenarios_falha.CATALOGO_CENARIOS
    quiz: List[PerguntaQuiz] = field(default_factory=list)
    slides_dir: Optional[str] = None  # pasta relativa a aplicativo/ com os slides
    slides_paginas: Optional[Tuple[int, int]] = None  # faixa de páginas no PDF
    slides_titulo: Optional[str] = None  # título da seção na apresentação


TRILHA_ANATOMIA_DIAGNOSTICO: List[ModuloDidatico] = [
    ModuloDidatico(
        id="anatomia_rotores",
        titulo="Anatomia dos Rotores de Parafuso Oil-Free",
        topico="anatomia",
        objetivo=(
            "Reconhecer o par de rotores macho-fêmea, a função do envelope conjugado "
            "e a diferença entre compressão por volumes escalonados em parafuso duplo."
        ),
        conceitos=[
            "O rotor macho (masculino) tem lóbulos convexos e é tipicmente acionado pelo motor.",
            "O rotor fêmea (feminino) tem cavidades correspondentes e gira em sentido oposto, "
            "sincronizado por engrenagens de sincronismo — não há contato metal-metal entre os rotores.",
            "A câmara de compressão é delimitada pelo perfil dos rotores e pela carcaça; "
            "o selo é feito por folgas projetadas, não por óleo de lubrificação.",
            "No estágio LP o ar é comprimido da pressão atmosférica até uma pressão intermediária; "
            "no estágio HP a compressão prossegue até a pressão final da rede.",
            "A folga relativa δ/L é o parâmetro-chave de desgaste: quando cresce, aumenta a "
            "recirculação interna e cai a eficiência volumétrica (Eq. 9.3).",
        ],
        cenario_relacionado_id="folga_lp",
        slides_dir="assets/slides/anatomia_rotores",
        slides_titulo="Módulo 1 — Anatomia dos rotores",
        slides_paginas=(7, 18),
        quiz=[
            PerguntaQuiz(
                pergunta="Por que o compressor de parafuso oil-free não usa óleo para selar os rotores?",
                opcoes=[
                    "Porque o óleo aquece demais e queima no contato.",
                    "Porque o selo é feito por folgas geométricas projetadas entre os perfis conjugados.",
                    "Porque os rotores giram a velocidade muito baixa para formar filme de óleo.",
                    "Porque o ar comprimido dissolveria o óleo e contaminaria o sistema.",
                ],
                resposta_correta=1,
                explicacao=(
                    "Em oil-free o selo é geométrico: as folgas entre macho, fêmea e carcaça são "
                    "suficientemente pequenas para limitar a fuga interna, mas grandes o bastante "
                    "para evitar contato. Óleo só existe na gearbox/mancais, isolado do ar processo."
                ),
            ),
            PerguntaQuiz(
                pergunta="O que acontece com a eficiência volumétrica quando as folgas dos rotores aumentam?",
                opcoes=[
                    "Aumenta, porque o ar circula melhor entre as câmaras.",
                    "Diminui, porque parte do ar comprimido recircula para a sucção (Eq. 9.3).",
                    "Não muda, pois a folga é compensada pela rotação do rotor.",
                    "Diminui apenas no estágio HP, porque o LP trabalha com baixa pressão.",
                ],
                resposta_correta=1,
                explicacao=(
                    "A Eq. 9.3 diz η_v = 1 − K·(δ/L)·√(P2/P1). Folgas maiores aumentam a recirculação "
                    "de ar quente da descarga para a sucção, reduzindo a vazão efetiva e aquecendo a admissão."
                ),
            ),
        ],
    ),
    ModuloDidatico(
        id="sincronismo_engrenagens",
        titulo="Engrenagens de Sincronismo e Transmissão",
        topico="anatomia",
        objetivo=(
            "Entender a função das engrenagens de sincronismo, os riscos de folga/backlash "
            "e como a vibração e a temperatura de óleo indicam degradação mecânica."
        ),
        conceitos=[
            "As engrenagens de sincronismo mantêm a relação de fase entre macho e fêmea; "
            "qualquer desgaste ou quebra de dente gera impacto e desalinhamento de perfil.",
            "O atrito parasita nos mancais e engrenagens consome potência sem produzir ar comprimido, "
            "elevando o SPC e a temperatura de retorno de óleo.",
            "O simulador não decompõe a gearbox em cada dente, mas representa o efeito agregado "
            "pela eficiência mecânica η_mec e pela perda combinada VSD+gearbox no hood.",
            "A tensão de flexão na raiz do dente (σ_b) é usada no prognóstico de fadiga (Cap. 19).",
        ],
        cenario_relacionado_id="eta_mec_mancais",
        slides_dir="assets/slides/sincronismo_engrenagens",
        slides_titulo="Módulo 2 — Sincronismo e transmissão",
        slides_paginas=(19, 25),
        quiz=[
            PerguntaQuiz(
                pergunta="Qual é a principal função das engrenagens de sincronismo no compressor de parafuso?",
                opcoes=[
                    "Aumentar a razão de compressão total do trem.",
                    "Manter o rotor macho e o rotor fêmea em fase angular fixa, sem contato entre eles.",
                    "Resfriar o óleo da caixa de engrenagens durante a partida.",
                    "Compensar folgas térmicas do rotor em regime permanente.",
                ],
                resposta_correta=1,
                explicacao=(
                    "A sincronização angular garante que os perfis dos rotores escorreguem um sobre o "
                    "outro sem encostar. Se uma engrenagem perde dentes ou folga excessiva, o perfil "
                    "sai de fase e pode haver contato catastrófico."
                ),
            ),
            PerguntaQuiz(
                pergunta="Quais sintomas costumam indicar desgaste de mancais/engrenagens no dia a dia?",
                opcoes=[
                    "Queda da temperatura de descarga do LP e redução da corrente elétrica.",
                    "Aumento do SPC, temperatura de óleo de retorno e severidade vibratória global.",
                    "Queda do ponto de orvalho do secador PSA e aumento da vazão de purga.",
                    "Redução da pressão no vaso pulmão mesmo com a unidade parada.",
                ],
                resposta_correta=1,
                explicacao=(
                    "Perdas mecânicas aumentam o torque necessário para a mesma vazão (mais corrente), "
                    "aquecem o óleo e elevam a vibração. São indicadores agregados, já que o app não "
                    "resolve cada dente individualmente."
                ),
            ),
        ],
    ),
    ModuloDidatico(
        id="estagios_lp_hp",
        titulo="Estágios LP e HP: Caminho do Ar",
        topico="operacao",
        objetivo=(
            "Acompanhar o ar desde a admissão filtrada, passando pela compressão LP, "
            "resfriamento intermediário e compressão HP, até a entrega à rede."
        ),
        conceitos=[
            "Ponto A: painel elétrico/MCC (tensão, corrente, frequência VSD).",
            "Ponto B: transmissão/gearbox (RPM, torque, vibração, tensão no dente).",
            "Ponto C: estágio LP — admissão atmosférica pós-filtro e primeira compressão.",
            "Ponto D/E: intercooler — resfriamento intermediário que reduz o trabalho do HP.",
            "Ponto F: estágio HP — compressão até a pressão final da planta.",
            "Ponto G/H: aftercooler, separador e secador PSA — tratamento e qualidade do ar.",
            "Ponto I: vaso pulmão/rede — acumulação e distribuição para os consumidores.",
        ],
        cenario_relacionado_id="fouling_intercooler",
        slides_dir="assets/slides/estagios_lp_hp",
        slides_titulo="Módulo 3 — Estágios LP, HP e intercooler",
        slides_paginas=(26, 36),
        quiz=[
            PerguntaQuiz(
                pergunta="Por que o intercooler entre o LP e o HP é essencial para a eficiência?",
                opcoes=[
                    "Porque aumenta a pressão de sucção do HP sem consumir energia.",
                    "Porque resfria o ar entre os estágios, reduzindo o volume específico e o trabalho do HP.",
                    "Porque remove 100% da umidade do ar antes do HP.",
                    "Porque evita que o filtro de admissão seja aspirado pelo LP.",
                ],
                resposta_correta=1,
                explicacao=(
                    "Quanto menor a temperatura de admissão do HP, menor o volume específico do ar "
                    "e menor o trabalho de compressão. Fouling no intercooler eleva T_HP,in e penaliza "
                    "o consumo de energia (Eq. 10.4)."
                ),
            ),
            PerguntaQuiz(
                pergunta="Como diferenciar, na prática, fouling do intercooler de offloading térmico da água?",
                opcoes=[
                    "No fouling a efetividade térmica cai mesmo com T_w,in normal; no offloading T_w,in sobe e ε se mantém.",
                    "Não há diferença prática: ambos elevam T_HP,in da mesma forma.",
                    "O offloading sempre reduz a pressão de sucção do LP, enquanto o fouling não.",
                    "Fouling é detectado pela vibração do ventilador; offloading pelo ponto de orvalho.",
                ],
                resposta_correta=0,
                explicacao=(
                    "Fouling acrescenta resistência térmica no trocador, logo ε cai com T_w,in estável. "
                    "Offloading eleva T_w,in pela rede externa, mas a efetividade do próprio trocador "
                    "permanece a mesma."
                ),
            ),
        ],
    ),
    ModuloDidatico(
        id="secador_psa",
        titulo="Secador PSA e Qualidade do Ar Comprimido",
        topico="operacao",
        objetivo=(
            "Compreender o funcionamento do secador por adsorção (PSA) com torres em rodízio, "
            "o significado do ponto de orvalho sob pressão (PDP) e os limites da ISO 8573-1."
        ),
        conceitos=[
            "O secador PSA usa adsorção em leito dessecante para remover vapor d'água do ar comprimido.",
            "Torres alternam entre adsorção (produção de ar seco), regeneração (aquecimento + purga) "
            "e resfriamento (standby térmico).",
            "O PDP é a temperatura em que o vapor começa a condensar à pressão de trabalho; "
            "Classe 2 da ISO 8573-1 exige PDP ≤ −40 °C.",
            "Breakthrough ocorre quando o leito satura e o vapor passa sem ser adsorvido; "
            "aumenta o erro de reconstrução do VAE e eleva o PDP.",
            "Colmatagem do leito eleva a perda de carga e reduz o HI_des (Eq. 15.14).",
        ],
        cenario_relacionado_id="psa_breakthrough",
        slides_dir="assets/slides/secador_psa",
        slides_titulo="Módulo 4C — Admissão, tratamento e proteção",
        slides_paginas=(57, 74),
        quiz=[
            PerguntaQuiz(
                pergunta="O que indica que o leito dessecante está em breakthrough?",
                opcoes=[
                    "Queda da pressão de descarga do HP abaixo do nominal.",
                    "Elevação do PDP acima do limite de classe e aumento do erro de reconstrução do VAE.",
                    "Aumento da rotação do motor e redução da corrente elétrica.",
                    "Queda da temperatura ambiente ao redor do secador.",
                ],
                resposta_correta=1,
                explicacao=(
                    "Breakthrough é saturação do dessecante: o vapor escapa e o PDP sobe. Como a "
                    "máquina mecânica pode estar normal, o VAE é útil para detectar o padrão gradual."
                ),
            ),
            PerguntaQuiz(
                pergunta="Qual ação correta ao identificar colmatagem excessiva do leito PSA?",
                opcoes=[
                    "Aumentar a vazão de purga para compensar a perda de carga.",
                    "Despressurizar a torre, tamisar o dessecante e substituir cargas pulverizadas.",
                    "Elevar a temperatura de regeneração até queimar os contaminantes.",
                    "Reduzir a pressão de trabalho da planta para diminuir o ΔP.",
                ],
                resposta_correta=1,
                explicacao=(
                    "Colmatagem por poeira/finos aumenta ΔP e pode canalizar o fluxo. A ação prescritiva "
                    "é manutenção do leito, não compensação operacional que pode agravar o problema."
                ),
            ),
        ],
    ),
    ModuloDidatico(
        id="diagnostico_causal",
        titulo="Diagnóstico Causal: Ligando Sintomas a Causas",
        topico="diagnostico",
        objetivo=(
            "Treinar a leitura cruzada de tags PI para separar causa-raiz de efeitos em cascata, "
            "usando os mecanismos de falha já catalogados."
        ),
        conceitos=[
            "Um único sintoma raramente é suficiente: é preciso cruzar tags de subsistemas diferentes.",
            "Folga LP: T_d,LP sobe suavemente, corrente sobe, eficiência volumétrica cai — "
            "mas a vibração pode permanecer subliminar.",
            "Fouling intercooler: T_HP,in sobe com T_w,in normal; ε cai e SPC aumenta.",
            "Filtro obstruído: ΔP_filtro sobe, P_sucção cai, vazão cai e π efetivo aumenta.",
            "PSV vazando: dP/dt do vaso cai, SPC sobe e a unidade não mantém pressão de pico.",
        ],
        cenario_relacionado_id=None,
        slides_dir="assets/slides/diagnostico_causal",
        slides_titulo="Módulo 5 — Diagnóstico causal integrado",
        slides_paginas=(75, 80),
        quiz=[
            PerguntaQuiz(
                pergunta="Um operador observa: LP_TDISC subindo, ELE_I subindo, mas MEC_VIB_RMS quase normal. "
                         "Qual causa-raiz é mais consistente?",
                opcoes=[
                    "Quebra de dente de engrenagem de sincronismo.",
                    "Desgaste de folgas nos rotores do estágio LP.",
                    "Vazamento crítico no header de distribuição.",
                    "Breakthrough do secador PSA.",
                ],
                resposta_correta=1,
                explicacao=(
                    "Folga LP aumenta a recirculação interna (mais corrente para a mesma vazão) e "
                    "aquece a admissão por pré-aquecimento. Nos estágios iniciais a vibração mecânica "
                    "pode não ser expressiva, exigindo EKF para detectar δ/L."
                ),
            ),
            PerguntaQuiz(
                pergunta="A pressão do vaso pulmão cai mesmo com o compressor carregado, o SPC está alto "
                         "e há ruído contínuo no ramal de alívio. Qual a causa mais provável?",
                opcoes=[
                    "PSV parcialmente aberta/vazando.",
                    "Filtro de admissão saturado.",
                    "Offloading térmico da água de resfriamento.",
                    "Motor com escorregamento elevado.",
                ],
                resposta_correta=0,
                explicacao=(
                    "PSV vazando descarrega ar comprimido para a atmosfera (ruído no alívio), aumenta "
                    "o consumo específico e impede que o vaso atinja a pressão de corte."
                ),
            ),
        ],
    ),
]


def listar_modulos(topico: Optional[str] = None) -> List[ModuloDidatico]:
    """Retorna os módulos da trilha, opcionalmente filtrados por tópico."""
    if topico is None:
        return list(TRILHA_ANATOMIA_DIAGNOSTICO)
    return [m for m in TRILHA_ANATOMIA_DIAGNOSTICO if m.topico == topico]


def obter_modulo(modulo_id: str) -> Optional[ModuloDidatico]:
    """Localiza um módulo pelo id."""
    for m in TRILHA_ANATOMIA_DIAGNOSTICO:
        if m.id == modulo_id:
            return m
    return None


def avaliar_respostas(
    modulo_id: str,
    respostas: Dict[int, int],
) -> Dict[str, Any]:
    """Avalia as respostas de um módulo.

    `respostas` é um dict {indice_pergunta: indice_opcao_escolhida}.
    Retorna score, total de perguntas, detalhamento por pergunta e aprovacao.
    """
    modulo = obter_modulo(modulo_id)
    if modulo is None:
        raise ValueError(f"Módulo '{modulo_id}' não encontrado.")

    acertos = 0
    detalhes = []
    for idx, pergunta in enumerate(modulo.quiz):
        escolha = respostas.get(idx, -1)
        correta = escolha == pergunta.resposta_correta
        if correta:
            acertos += 1
        detalhes.append({
            "pergunta_idx": idx,
            "escolha": escolha,
            "correta": pergunta.resposta_correta,
            "acertou": correta,
            "explicacao": pergunta.explicacao,
        })

    total = len(modulo.quiz)
    score = (acertos / total * 100.0) if total > 0 else 0.0
    aprovado = score >= 70.0

    return {
        "modulo_id": modulo_id,
        "titulo": modulo.titulo,
        "score_pct": score,
        "acertos": acertos,
        "total": total,
        "aprovado": aprovado,
        "detalhes": detalhes,
    }


def progresso_geral(respostas_por_modulo: Dict[str, Dict[int, int]]) -> Dict[str, Any]:
    """Calcula progresso acumulado da trilha a partir das respostas já submetidas."""
    total_modulos = len(TRILHA_ANATOMIA_DIAGNOSTICO)
    concluidos = 0
    score_medio = 0.0
    resultados = []

    for modulo in TRILHA_ANATOMIA_DIAGNOSTICO:
        if modulo.id in respostas_por_modulo:
            aval = avaliar_respostas(modulo.id, respostas_por_modulo[modulo.id])
            if aval["aprovado"]:
                concluidos += 1
            score_medio += aval["score_pct"]
            resultados.append({"modulo_id": modulo.id, "titulo": modulo.titulo, **aval})
        else:
            resultados.append({
                "modulo_id": modulo.id,
                "titulo": modulo.titulo,
                "score_pct": 0.0,
                "acertos": 0,
                "total": len(modulo.quiz),
                "aprovado": False,
            })

    modulos_respondidos = sum(
        modulo.id in respostas_por_modulo for modulo in TRILHA_ANATOMIA_DIAGNOSTICO
    )
    score_medio = (score_medio / modulos_respondidos) if modulos_respondidos > 0 else 0.0

    return {
        "total_modulos": total_modulos,
        "concluidos": concluidos,
        "pct_concluidos": 100.0 * concluidos / total_modulos if total_modulos > 0 else 0.0,
        "score_medio_pct": score_medio,
        "modulos": resultados,
    }


def slides_do_modulo(modulo_id: str) -> List[Path]:
    """Retorna os slides PNG da apresentação associados a um módulo."""
    modulo = obter_modulo(modulo_id)
    if modulo is None or not modulo.slides_dir:
        return []
    base = Path(__file__).resolve().parent.parent / modulo.slides_dir
    if not base.is_dir():
        return []
    return sorted(base.glob("slide-*.png"), key=lambda p: int(p.stem.split("-")[-1]))
