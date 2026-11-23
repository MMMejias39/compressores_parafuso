//! Cascata de exergia por componente — diagrama de Grassmann do trem (Subseção 17.6).
//!
//! Resolve o balanço exergético componente a componente ao longo dos nós A–G
//! (Eqs. 17.7–17.10 de compressores.tex), produzindo a destruição İ_k de cada
//! equipamento, a exergia entregue à rede Ė_G e a eficiência exergética global
//! η_ex (Eq. 17.4). Simplificações do livro, declaradas na Subseção 17.6:
//! a componente química da umidade é negligenciada (w entra só nas propriedades
//! da mistura); a exergia do calor rejeitado aos circuitos de água é contada
//! como destruída (a água opera próxima de T0); e a exergia do ar de purga e do
//! condensado é contada como perda do componente que a rejeita.
//!
//! Referência ambiente da cascata: T0 = `params.t_amb`, p0 = `params.p_amb`
//! (o nó A fica exatamente no estado morto e a Eq. 17.10 fecha por telescopia).
//! Espelha a implementação Python de referência `aplicativo/compressor_sim/exergia.py`.

use serde::{Deserialize, Serialize};

use crate::constantes::{P_ATM, R_AR, T_AMB_DEFAULT};
use crate::nucleo;
use crate::sistema::{simular, Params, ResultadoSistema};

/// Eq. 17.7 — avaliação de ψ (Eq. 17.3) para o ar úmido como gás ideal,
/// por quilograma de ar seco e relativa ao estado ambiente (T0, p0) [J/kg].
///
/// ψ = c̄p·(T − T0) − T0·c̄p·ln(T/T0) + T0·R_ar·(1 + w/0,622)·ln(p/p0),
/// com c̄p = cp_ar + w·1860 (Eq. 10.8, [`nucleo::cp_umido`]) e o fator 0,622
/// da razão de umidade (Eq. 10.6). Referência default do crate
/// ([`T_AMB_DEFAULT`], [`P_ATM`]); retorna 0 exatamente no estado morto.
pub fn exergia_especifica(t_k: f64, p_pa: f64, w: f64) -> f64 {
    exergia_especifica_ref(t_k, p_pa, w, T_AMB_DEFAULT, P_ATM)
}

/// Eq. 17.7 com referência ambiente explícita (T0, p0) — usada pela cascata
/// para que o nó A da simulação fique exatamente no estado morto.
pub fn exergia_especifica_ref(t_k: f64, p_pa: f64, w: f64, t0: f64, p0: f64) -> f64 {
    let cp_umido = nucleo::cp_umido(w); // Eq. 10.8
    let r_mistura = R_AR * (1.0 + w / 0.622); // constante gasosa por kg de ar seco
    cp_umido * (t_k - t0) - t0 * cp_umido * (t_k / t0).ln() + t0 * r_mistura * (p_pa / p0).ln()
}

/// Eq. 17.8 — exergia de fluxo de um nó: Ė = ṁ_seco · ψ [kW].
pub fn exergia_fluxo(m_dot_seco: f64, t_k: f64, p_pa: f64, w: f64) -> f64 {
    exergia_fluxo_ref(m_dot_seco, t_k, p_pa, w, T_AMB_DEFAULT, P_ATM)
}

/// Eq. 17.8 com referência ambiente explícita (T0, p0) [kW].
pub fn exergia_fluxo_ref(m_dot_seco: f64, t_k: f64, p_pa: f64, w: f64, t0: f64, p0: f64) -> f64 {
    m_dot_seco * exergia_especifica_ref(t_k, p_pa, w, t0, p0) / 1000.0
}

/// Estado exergético de um nó do trem: identificador, ψ e exergia de fluxo.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoExergia {
    pub id: String,        // "A".."G" e "F'" (pós-separador)
    pub nome: String,      // rótulo legível
    pub psi_j_kg: f64,     // ψ — Eq. 17.7 [J/kg de ar seco]
    pub e_kw: f64,         // Ė — Eq. 17.8 [kW]
}

/// Destruição de exergia por componente (Eq. 17.9) [kW].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DestruicaoExergia {
    pub filtro_admissao: f64,
    pub compressor_lp: f64,
    pub intercooler: f64,
    pub compressor_hp: f64,
    pub aftercooler: f64,
    pub separador: f64,
    pub secador_psa: f64,
    pub motor_transmissao: f64,
}

/// Cascata de exergia completa do trem (Tabela 17-2) [kW].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CascataExergia {
    pub nos: Vec<NoExergia>,
    pub destruicao: DestruicaoExergia,
    pub i_total_kw: f64,     // İ_total = Σ İ_k — Eq. 17.10
    pub eg_kw: f64,          // Ė_G — exergia entregue à rede
    pub w_eletrico_kw: f64,  // Ẇ_el — potência elétrica consumida
    pub eta_ex: f64,         // η_ex = Ė_G / Ẇ_el — Eqs. 17.4/17.10
}

/// Monta a cascata de exergia (Eqs. 17.9/17.10) a partir do resultado da
/// simulação, mapeando os nós A–G de [`ResultadoSistema`] conforme a
/// Tabela 17-2 do livro. Nó ausente ⇒ recalcula com [`simular`].
///
/// Balanços (Eq. 17.9, trabalho entra com sinal positivo):
/// - Filtro (A→B): İ = Ė_A − Ė_B
/// - LP (B→C): İ = Ė_B + Ẇ_LP − Ė_C
/// - Intercooler (C→D): İ = Ė_C − Ė_D
/// - HP (D→E): İ = Ė_D + Ẇ_HP − Ė_E
/// - Aftercooler (E→F): İ = Ė_E − Ė_F
/// - Separador (F→F′): İ = Ė_F − Ė_F′ — F′ compartilha T e P de F com a
///   razão de umidade reduzida pelo condensado (F carrega o w de entrada,
///   armazenado no nó E; F′ é o nó F da tabela com w pós-separador).
/// - Secador PSA (F′→G): İ = Ė_F′ − Ė_G (purga contada como perda)
/// - Motor/transmissão: İ = Ẇ_el − Ẇ_LP − Ẇ_HP
///
/// Referência ambiente: T0 = `params.t_amb`, p0 = `params.p_amb` — o nó A
/// fica exatamente no estado morto (Ė_A = 0) e a soma telescópica fecha
/// İ_total = Ẇ_el − Ė_G (Eq. 17.10).
pub fn cascata_exergia(res: &ResultadoSistema, params: &Params) -> CascataExergia {
    let local;
    let res = if res.nos.len() < 7 {
        local = simular(params);
        &local
    } else {
        res
    };
    let t0 = params.t_amb;
    let p0 = params.p_amb;

    // (T [K], p [Pa], w, ṁ_seco [kg/s]) de cada nó armazenado.
    let estado = |i: usize| -> (f64, f64, f64, f64) {
        let n = &res.nos[i];
        (n.t_c + 273.15, n.p_bar * 1e5, n.w, n.m_dot)
    };

    let (t_a, p_a, w_a, m_a) = estado(0);
    let (t_b, p_b, w_b, m_b) = estado(1);
    let (t_c, p_c, w_c, m_c) = estado(2);
    let (t_d, p_d, w_d, m_d) = estado(3);
    let (t_e, p_e, w_e, m_e) = estado(4);
    let (t_f, p_f, w_fl, m_f) = estado(5); // nó F da tabela: T, P pós-aftercooler, w pós-separador
    let (t_g, p_g, w_g, m_g) = estado(6);

    // Nó F (saída do aftercooler, pré-separador): mesmo T e P do nó F da
    // tabela, com o w de entrada do separador (armazenado no nó E).
    let e_a = exergia_fluxo_ref(m_a, t_a, p_a, w_a, t0, p0);
    let e_b = exergia_fluxo_ref(m_b, t_b, p_b, w_b, t0, p0);
    let e_c = exergia_fluxo_ref(m_c, t_c, p_c, w_c, t0, p0);
    let e_d = exergia_fluxo_ref(m_d, t_d, p_d, w_d, t0, p0);
    let e_e = exergia_fluxo_ref(m_e, t_e, p_e, w_e, t0, p0);
    let e_f = exergia_fluxo_ref(m_f, t_f, p_f, w_e, t0, p0);
    let e_fl = exergia_fluxo_ref(m_f, t_f, p_f, w_fl, t0, p0); // F′
    let e_g = exergia_fluxo_ref(m_g, t_g, p_g, w_g, t0, p0);

    let w_lp = res.potencias.w_lp / 1000.0;
    let w_hp = res.potencias.w_hp / 1000.0;
    let w_el = res.potencias.w_total / 1000.0;

    let destruicao = DestruicaoExergia {
        filtro_admissao: e_a - e_b,
        compressor_lp: e_b + w_lp - e_c,
        intercooler: e_c - e_d,
        compressor_hp: e_d + w_hp - e_e,
        aftercooler: e_e - e_f,
        separador: e_f - e_fl,
        secador_psa: e_fl - e_g,
        motor_transmissao: w_el - w_lp - w_hp,
    };

    let i_total = destruicao.filtro_admissao
        + destruicao.compressor_lp
        + destruicao.intercooler
        + destruicao.compressor_hp
        + destruicao.aftercooler
        + destruicao.separador
        + destruicao.secador_psa
        + destruicao.motor_transmissao;

    let eta_ex = if w_el > 0.0 { e_g / w_el } else { 0.0 };

    CascataExergia {
        nos: vec![
            no_exergia("A", "Atmosfera (ambiente)", m_a, t_a, p_a, w_a, t0, p0),
            no_exergia("B", "Sucção LP (pós-filtro)", m_b, t_b, p_b, w_b, t0, p0),
            no_exergia("C", "Descarga LP", m_c, t_c, p_c, w_c, t0, p0),
            no_exergia("D", "Entrada HP (pós-intercooler)", m_d, t_d, p_d, w_d, t0, p0),
            no_exergia("E", "Descarga HP", m_e, t_e, p_e, w_e, t0, p0),
            no_exergia("F", "Saída aftercooler (pré-separador)", m_f, t_f, p_f, w_e, t0, p0),
            no_exergia("F'", "Pós-separador", m_f, t_f, p_f, w_fl, t0, p0),
            no_exergia("G", "Rede (pós-secador)", m_g, t_g, p_g, w_g, t0, p0),
        ],
        destruicao,
        i_total_kw: i_total,
        eg_kw: e_g,
        w_eletrico_kw: w_el,
        eta_ex,
    }
}

/// Monta um [`NoExergia`] com ψ (Eq. 17.7) e Ė (Eq. 17.8).
#[allow(clippy::too_many_arguments)]
fn no_exergia(
    id: &str, nome: &str, m_dot_seco: f64, t_k: f64, p_pa: f64, w: f64, t0: f64, p0: f64,
) -> NoExergia {
    NoExergia {
        id: id.to_string(),
        nome: nome.to_string(),
        psi_j_kg: exergia_especifica_ref(t_k, p_pa, w, t0, p0),
        e_kw: exergia_fluxo_ref(m_dot_seco, t_k, p_pa, w, t0, p0),
    }
}

// ── Testes ────────────────────────────────────────────────────────────────────
#[cfg(test)]
mod tests {
    use super::*;

    /// Valor de η_ex do cenário default obtido da implementação Python de
    /// referência (`aplicativo/compressor_sim/exergia.py`, cascata_exergia
    /// sobre sistema.simular(parametros_default())): 0,6787579813863145 —
    /// tolerância do teste ±0,5 % relativo.
    const ETA_EX_PARIDADE: f64 = 0.67876;

    fn cascata_default() -> CascataExergia {
        let res = simular(&Params::default());
        cascata_exergia(&res, &Params::default())
    }

    /// (a) No estado morto (T0, p0) a exergia específica é nula.
    #[test]
    fn test_exergia_nula_no_estado_morto() {
        let w_amb = nucleo::razao_umidade(T_AMB_DEFAULT, P_ATM, 0.80);
        let psi = exergia_especifica(T_AMB_DEFAULT, P_ATM, w_amb);
        assert!(psi.abs() < 1e-9, "ψ(T0, p0) deve ser ~0, obteve {psi}");
    }

    /// (b) Consistência da Eq. 17.10: İ_total = Σ İ_k = Ẇ_el − Ė_G (≤ 2 % rel.).
    #[test]
    fn test_consistencia_eq_17_10() {
        let cas = cascata_default();
        let residuo = cas.w_eletrico_kw - cas.eg_kw - cas.i_total_kw;
        assert!(
            residuo.abs() / cas.w_eletrico_kw <= 0.02,
            "İ_total desvia de Ẇ_el − Ė_G em {} kW ({:.3} %)",
            residuo,
            100.0 * residuo.abs() / cas.w_eletrico_kw
        );
    }

    /// (c) Eficiência exergética no intervalo físico (0, 1).
    #[test]
    fn test_eta_ex_entre_zero_e_um() {
        let cas = cascata_default();
        assert!(cas.eta_ex > 0.0 && cas.eta_ex < 1.0, "η_ex = {}", cas.eta_ex);
    }

    /// (d) Nenhuma destruição de exergia negativa (2ª Lei) — tolerância numérica.
    #[test]
    fn test_destruicoes_nao_negativas() {
        let cas = cascata_default();
        let d = &cas.destruicao;
        for (nome, valor) in [
            ("filtro_admissao", d.filtro_admissao),
            ("compressor_lp", d.compressor_lp),
            ("intercooler", d.intercooler),
            ("compressor_hp", d.compressor_hp),
            ("aftercooler", d.aftercooler),
            ("separador", d.separador),
            ("secador_psa", d.secador_psa),
            ("motor_transmissao", d.motor_transmissao),
        ] {
            assert!(valor >= -1e-6, "İ_{nome} = {valor} kW é negativo");
        }
    }

    /// (e) Paridade com a implementação Python de referência (±0,5 % rel.).
    #[test]
    fn test_paridade_python() {
        let cas = cascata_default();
        let desvio = (cas.eta_ex - ETA_EX_PARIDADE).abs() / ETA_EX_PARIDADE;
        assert!(
            desvio <= 0.005,
            "η_ex Rust = {} difere da paridade Python {} em {:.3} %",
            cas.eta_ex,
            ETA_EX_PARIDADE,
            100.0 * desvio
        );
    }
}

