"""Cascata de exergia do trem de ar comprimido (Cap. 17, Subseção 17.6).

Eqs. 17.7–17.10 do livro compressores.tex: exergia específica de fluxo ψ
(avaliação da Eq. 17.3, notação de Kotas, para o ar úmido como gás ideal,
por kg de ar seco), exergia de fluxo Ė_k, destruição de exergia İ_k por
componente (Eq. 17.9) e eficiência exergética global η_ex (Eq. 17.4).

Simplificações declaradas (iguais ao livro):
- exergia química da umidade negligenciada — ψ físico apenas;
- exergia do calor rejeitado à água de resfriamento contada como
  destruída (İ do trocador engloba a exergia que sai com o calor, sem
  crédito de aproveitamento);
- exergia de purga/condensado contada como perda do componente que
  rejeita (não creditada como produto).

Convenções: SI, pressões absolutas (Pa), temperaturas em K.
"""

from __future__ import annotations

import math

from . import nucleo
from .constantes import P_ATM, R_AR, T_AMB_DEFAULT
from .sistema import parametros_default


def exergia_especifica(t_k: float, p_pa: float, w: float,
                       t0: float = T_AMB_DEFAULT,
                       p0: float = P_ATM) -> float:
    """Exergia específica de fluxo ψ do ar úmido [J/kg de ar seco].

    Eq. 17.7 — avaliação de ψ (Eq. 17.3) para ar úmido como gás ideal, por
    kg de ar seco, com referência ambiente (T0, p0):

        ψ = c̄p·(T − T0) − T0·c̄p·ln(T/T0) + T0·R_AR·(1 + w/0.622)·ln(p/p0)

    c̄p = CP_AR + w·1860 (Eq. 10.8, via `nucleo.cp_umido`); o fator 0.622 é
    o mesmo da Eq. 10.6 (razão das massas molares ar/água). `w` é a razão
    de umidade [kg/kg ar seco].
    """
    cp_bar = nucleo.cp_umido(w)  # Eq. 10.8 — c̄p = CP_AR + w·1860
    return (cp_bar * (t_k - t0)
            - t0 * cp_bar * math.log(t_k / t0)
            + t0 * R_AR * (1.0 + w / 0.622) * math.log(p_pa / p0))


def exergia_fluxo(m_dot_seco: float, t_k: float, p_pa: float, w: float,
                  t0: float = T_AMB_DEFAULT,
                  p0: float = P_ATM) -> float:
    """Exergia de fluxo no nó k [W] — Eq. 17.8: Ė_k = ṁ_seco,k · ψ.

    `m_dot_seco` em kg/s de AR SECO (mesma convenção dos nós de
    `sistema.simular`)."""
    return m_dot_seco * exergia_especifica(t_k, p_pa, w, t0, p0)


def cascata_exergia(res: dict, params: dict | None = None) -> dict:
    """Destruição de exergia por componente e η_ex da cascata (Eqs. 17.9/17.10).

    Lê os estados A–G de `res["nos"]` e as potências de `res["potencias"]`
    (retorno de `sistema.simular`) e aplica a Eq. 17.9 componente a
    componente, na direção do fluxo:

    - filtro_admissao (A→B):        İ = ĖA − ĖB
    - compressor_lp (B→C):          İ = ĖB + Ẇ_LP − ĖC
    - intercooler (C→D):            İ = ĖC − ĖD
    - compressor_hp (D→E):          İ = ĖD + Ẇ_HP − ĖE
    - aftercooler (E→F):            İ = ĖE − ĖF
    - separador (F→F′):             İ = ĖF − ĖF′
    - secador_psa (F′→G):           İ = ĖF′ − ĖG (purga contada como perda)
    - motor_transmissao:            İ = Ẇ_el − Ẇ_LP − Ẇ_HP

    Detalhes de mapeamento (nenhum valor fabricado — tudo de `res`):
    - "F" aqui é a saída do aftercooler com TODA a água ainda transportada
      (w do nó E); "F′" é o nó F da tabela de `res["nos"]` (que já reporta
      w pós-separador). O separador reduz w pelo condensado rejeitado —
      mesma base de `sistema.py` (condensado − arraste, Eqs. 10.6/14.3/14.4).
    - Ẇ_el = `potencias["w_total"]` do app (potência de eixo + aquecedor de
      regeneração, base da Eq. 11.11) — não decomposta em perdas elétricas
      internas do motor (Eqs. 4.10–4.12). Por isso İ_motor_transmissao
      agrega, além do acionamento, as perdas por descasamento V_i
      (Eqs. 5.8/5.9) e o aquecedor — agrupamento ASSUMIDO do app.
    - Referência ambiente: T0 = params["t_amb"], p0 = params["p_amb"] e w
      do ambiente via Eq. 10.6 — o nó A fica exatamente no estado morto
      (ĖA = 0) e a soma telescópica fecha İ_total = Ẇ_el − Ė_G (Eq. 17.10).

    Retorna dict com chaves: `nos` (Ė de A a G [kW]), `destruicao` (İ por
    componente [kW]), `i_total_kw`, `eg_kw`, `w_eletrico_kw` e `eta_ex`
    (Eq. 17.4: η_ex = Ė_G/Ẇ_el ≡ 1 − İ_total/Ẇ_el).
    """
    p = {**parametros_default(), **(params or {})}
    t0 = p["t_amb"]
    p0 = p["p_amb"]
    w_amb = nucleo.razao_umidade(t0, p0, p["ur_amb"])  # Eq. 10.6

    nos_res = res["nos"]  # A..G na direção do fluxo
    pot = res["potencias"]

    def ex_no_kw(i: int) -> float:
        """Ė do nó i de `res["nos"]` [kW] — Eq. 17.8 sobre o estado da tabela."""
        no = nos_res[i]
        return exergia_fluxo(no["m_dot"], no["t_c"] + 273.15,
                             no["p_bar"] * 1e5, no["w"], t0, p0) / 1000.0

    e = {letra: ex_no_kw(i) for i, letra in enumerate("ABCDE")}

    # F: saída do aftercooler antes da separação — mesmo T, p do nó F da
    # tabela, com a água toda ainda no vapor (w do nó E; Eq. 10.6 cuida da
    # saturação apenas como modelo interno de sistema.py, não aqui).
    t_f_k = nos_res[5]["t_c"] + 273.15
    p_f_pa = nos_res[5]["p_bar"] * 1e5
    e["F"] = exergia_fluxo(nos_res[4]["m_dot"], t_f_k, p_f_pa,
                           nos_res[4]["w"], t0, p0) / 1000.0
    # F′ (interno): nó F da tabela de estados — w já reduzido pelo
    # condensado rejeitado (inclui o arraste da Eq. 14.4 que segue jusante).
    e_f_linha = ex_no_kw(5)
    e["G"] = ex_no_kw(6)

    w_el_kw = pot["w_total"] / 1000.0
    w_lp_kw = pot["w_lp"] / 1000.0
    w_hp_kw = pot["w_hp"] / 1000.0

    destruicao = {
        "filtro_admissao": e["A"] - e["B"],
        "compressor_lp": e["B"] + w_lp_kw - e["C"],
        "intercooler": e["C"] - e["D"],
        "compressor_hp": e["D"] + w_hp_kw - e["E"],
        "aftercooler": e["E"] - e["F"],
        "separador": e["F"] - e_f_linha,
        "secador_psa": e_f_linha - e["G"],
        "motor_transmissao": w_el_kw - w_lp_kw - w_hp_kw,
    }
    i_total_kw = sum(destruicao.values())  # Eq. 17.10 (fecha por telescopia)
    eg_kw = e["G"]
    eta_ex = eg_kw / w_el_kw if w_el_kw > 0.0 else 0.0  # Eq. 17.4
    return {
        "nos": e,
        "destruicao": destruicao,
        "i_total_kw": i_total_kw,
        "eg_kw": eg_kw,
        "w_eletrico_kw": w_el_kw,
        "eta_ex": eta_ex,
    }


__all__ = ["cascata_exergia", "exergia_especifica", "exergia_fluxo"]
