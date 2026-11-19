//! Módulo de Treinamento Operacional, Diagnóstico de Falhas e Classificador Multi-Mecanismo.
//!
//! Implementa:
//! 1. Catálogo completo de mecanismos de falha (Tabela 28.2).
//! 2. Classificação de causa-raiz por resíduo mínimo ponderado m̂_falha (Eq. 29.2).
//! 3. Gerador de desafios para a Arena de Treinamento.
//! 4. Motor de pontuação e parecer técnico-normativo (API 619, ISO 1217, ISO 8573-1, ASME VIII).

use rand::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use crate::pi_telemetry;
use crate::sistema::{self, Params, ResultadoSistema};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MecanismoFalha {
    pub id: String,
    pub nome: String,
    pub capitulo: String,
    pub eq_ref: String,
    pub subsistema: String,
    pub parametro: String,
    pub valor_severo: f64,
    pub kpi_chave: String,
    pub direcao_piora: String,
    pub deteccao_primaria: String,
    pub dificuldade: String, // "Iniciante", "Intermediario", "Avancado", "Mestre"
    pub descricao_fisica: String,
    pub sintomas_pi: Vec<String>,
    pub norma_referencia: String,
    pub acao_prescritiva: String,
    pub explicacao_tecnica: String,
}

pub fn catalogo_falhas() -> Vec<MecanismoFalha> {
    vec![
        MecanismoFalha {
            id: "folga_lp".to_string(),
            nome: "Desgaste de Folgas nos Rotores (Estágio LP)".to_string(),
            capitulo: "Capítulo 9".to_string(),
            eq_ref: "Eq. 9.3 / Eq. 9.4".to_string(),
            subsistema: "Geração / Estágio LP".to_string(),
            parametro: "folga_rel".to_string(),
            valor_severo: 0.020,
            kpi_chave: "eta_v_lp".to_string(),
            direcao_piora: "diminui".to_string(),
            deteccao_primaria: "EKF (δ)".to_string(),
            dificuldade: "Avancado".to_string(),
            descricao_fisica: "Erosão e desgaste abrasivo aumentam as folgas radiais e de flanco (δ/L), elevando a recirculação interna de ar comprimido para a sucção.".to_string(),
            sintomas_pi: vec![
                "Elevação suave da temperatura de descarga LP (CMP01:LP_TDISC)".to_string(),
                "Aumento gradual da corrente do motor (CMP01:ELE_I)".to_string(),
                "Discreta elevação na componente de passagem de lóbulos (CMP01:MEC_VIB_RMS)".to_string(),
                "Queda sutil na eficiência volumétrica estimada pelo EKF".to_string(),
            ],
            norma_referencia: "API 619 / ISO 1217:2009 Amd 1".to_string(),
            acao_prescritiva: "Monitorar taxa de deriva do EKF; se RUL_δ < 6 semanas, programar recondicionamento ou troca do elemento LP.".to_string(),
            explicacao_tecnica: "O desgaste de folga reduz a eficiência volumétrica conforme η_v = 1 - K(δ/L)√(P2/P1) (Eq. 9.3). O ar recirculado aquece a admissão por pre-heating (Eq. 9.4).".to_string(),
        },
        MecanismoFalha {
            id: "fouling_intercooler".to_string(),
            nome: "Incrustação Térmica (Fouling) no Intercooler".to_string(),
            capitulo: "Capítulo 10".to_string(),
            eq_ref: "Eq. 10.5 / Eq. 10.3".to_string(),
            subsistema: "Resfriamento Intermediário".to_string(),
            parametro: "r_f_equiv".to_string(),
            valor_severo: 0.002,
            kpi_chave: "efetividade_intercooler".to_string(),
            direcao_piora: "diminui".to_string(),
            deteccao_primaria: "EKF (R_f)".to_string(),
            dificuldade: "Intermediario".to_string(),
            descricao_fisica: "Depósito biológico, calcário ou óxido nos tubos do trocador casco-tubo aumenta a resistência térmica Rf, reduzindo o coeficiente global U.".to_string(),
            sintomas_pi: vec![
                "Aumento progressivo da temperatura de sucção do 2º estágio".to_string(),
                "Redução da efetividade térmica ε".to_string(),
                "Aumento no consumo de potência específica (SPC) do estágio HP".to_string(),
                "Temperatura da água de entrada estável, descartando distúrbio externo".to_string(),
            ],
            norma_referencia: "TEMA / API 619".to_string(),
            acao_prescritiva: "Disparar ordem de limpeza química/mecânica do feixe tubular do intercooler.".to_string(),
            explicacao_tecnica: "A incrustação adiciona resistência térmica em série 1/U_real = 1/U_clean + R_f (Eq. 10.5). Como a temperatura da água é normal, a queda de efetividade térmica é interna ao trocador.".to_string(),
        },
        MecanismoFalha {
            id: "offloading_termico".to_string(),
            nome: "Sobrecarga Térmica Externa de Água (Offloading)".to_string(),
            capitulo: "Capítulo 10".to_string(),
            eq_ref: "Eq. 10.4".to_string(),
            subsistema: "Resfriamento Intermediário".to_string(),
            parametro: "t_agua".to_string(),
            valor_severo: 313.15,
            kpi_chave: "w_hp_kw".to_string(),
            direcao_piora: "aumenta".to_string(),
            deteccao_primaria: "PIML / Limiar Direto".to_string(),
            dificuldade: "Intermediario".to_string(),
            descricao_fisica: "Demanda excessiva de outros consumidores da plataforma eleva a temperatura de suprimento da água de resfriamento (T_w,in).".to_string(),
            sintomas_pi: vec![
                "Elevação na tag CMP01:IC_TW_IN acima de 35 °C".to_string(),
                "Elevação de T_d,hp sem alteração na resistência térmica R_f".to_string(),
                "Efetividade do trocador ε permanece constante".to_string(),
            ],
            norma_referencia: "ISO 10440-1".to_string(),
            acao_prescritiva: "Emitir alerta de sobrecarga na rede externa de resfriamento; reajustar vazão das bombas de serviço.".to_string(),
            explicacao_tecnica: "No distúrbio de offloading a efetividade térmica permanece constante, enquanto T_w,in e W_HP aumentam (Eq. 10.4).".to_string(),
        },
        MecanismoFalha {
            id: "filtro_admissao".to_string(),
            nome: "Obstrução / Colmatagem do Filtro de Admissão".to_string(),
            capitulo: "Capítulo 5 e 13".to_string(),
            eq_ref: "Eq. 5.4".to_string(),
            subsistema: "Admissão e Filtragem".to_string(),
            parametro: "zeta_filtro".to_string(),
            valor_severo: 10.0,
            kpi_chave: "dp_filtro_mbar".to_string(),
            direcao_piora: "aumenta".to_string(),
            deteccao_primaria: "Limiar direto".to_string(),
            dificuldade: "Iniciante".to_string(),
            descricao_fisica: "Acúmulo de partículas salinas e névoa marítima satura o meio poroso filtrante, aumentando o coeficiente de perda de carga ζ.".to_string(),
            sintomas_pi: vec![
                "Aumento expressivo na perda de carga (CMP01:FLT_DP)".to_string(),
                "Queda na pressão absoluta de sucção (CMP01:LP_PSUC < 0.95 bar)".to_string(),
                "Redução da vazão mássica total entregue".to_string(),
            ],
            norma_referencia: "ISO 8573-1 / API 619".to_string(),
            acao_prescritiva: "Substituição imediata dos elementos filtrantes de admissão de ar.".to_string(),
            explicacao_tecnica: "A perda de carga segue ΔP_filt = ζ · (ρ v² / 2) (Eq. 5.4). A restrição na sucção diminui a densidade do ar admitido.".to_string(),
        },
        MecanismoFalha {
            id: "exaustor_hood".to_string(),
            nome: "Falha do Exaustor do Invólucro Acústico (Canopy/Hood)".to_string(),
            capitulo: "Capítulo 2".to_string(),
            eq_ref: "Eq. 2.1 / Eq. 2.4".to_string(),
            subsistema: "Pacote / Invólucro (Hood)".to_string(),
            parametro: "m_dot_vent".to_string(),
            valor_severo: 0.10,
            kpi_chave: "t_hood_c".to_string(),
            direcao_piora: "aumenta".to_string(),
            deteccao_primaria: "PIML / Limiar Térmico".to_string(),
            dificuldade: "Intermediario".to_string(),
            descricao_fisica: "Queima do motor do exaustor ou venezianas travadas reduzem a vazão de ventilação forçada ṁ_vent, confinando o calor gerado.".to_string(),
            sintomas_pi: vec![
                "Elevação rápida da temperatura interna do invólucro (T_hood > 55 °C)".to_string(),
                "Superaquecimento do motor elétrico e módulos VSD".to_string(),
                "Aumento na temperatura da carcaça do compressor (T_c)".to_string(),
            ],
            norma_referencia: "IEC 60079 / ISO 2151".to_string(),
            acao_prescritiva: "Verificar alimentação do exaustor e desobstruir venezianas acústicas.".to_string(),
            explicacao_tecnica: "O balanço térmico impõe T_hood = T_amb + Q̇_gerado / (ṁ_vent · c_p) (Eq. 2.4).".to_string(),
        },
        MecanismoFalha {
            id: "psa_breakthrough".to_string(),
            nome: "Saturação do Leito Dessecante / Breakthrough PSA".to_string(),
            capitulo: "Capítulo 15".to_string(),
            eq_ref: "Eq. 15.1 / Eq. 15.7".to_string(),
            subsistema: "Tratamento / Secagem PSA".to_string(),
            parametro: "pdp_real_c".to_string(),
            valor_severo: -10.0,
            kpi_chave: "hi_des".to_string(),
            direcao_piora: "diminui".to_string(),
            deteccao_primaria: "Limiar PDP".to_string(),
            dificuldade: "Avancado".to_string(),
            descricao_fisica: "Perda de capacidade adsortiva por envelhecimento ou contaminação por óleo, permitindo passagem de umidade.".to_string(),
            sintomas_pi: vec![
                "Elevação do Ponto de Orvalho sob Pressão (CMP01:PSA_TDP) acima de -40 °C".to_string(),
                "Deterioração do índice HI_des (Eq. 15.14)".to_string(),
                "Pressões e temperaturas mecânicas da máquina normais".to_string(),
            ],
            norma_referencia: "ISO 8573-1 Classe 2 (-40 °C PDP)".to_string(),
            acao_prescritiva: "Antecipar tempo de ciclo de regeneração; planejar substituição do dessecante.".to_string(),
            explicacao_tecnica: "A capacidade dinâmica decai exponencialmente q_d = q_eq exp(-k_ads t_ads/t_res) (Eq. 15.1).".to_string(),
        },
        MecanismoFalha {
            id: "desgaste_mancais".to_string(),
            nome: "Desgaste e Perda de Eficiência Mecânica (Mancais/Gearbox)".to_string(),
            capitulo: "Capítulo 5 e 8".to_string(),
            eq_ref: "Eq. 5.5 / Eq. 8.4".to_string(),
            subsistema: "Transmissão e Mancais".to_string(),
            parametro: "eta_mec".to_string(),
            valor_severo: 0.85,
            kpi_chave: "spc".to_string(),
            direcao_piora: "aumenta".to_string(),
            deteccao_primaria: "Resíduo r_mec".to_string(),
            dificuldade: "Intermediario".to_string(),
            descricao_fisica: "Degradação do filme lubrificante e micro-pitting aumentam o atrito parasita e as perdas mecânicas.".to_string(),
            sintomas_pi: vec![
                "Aumento do Consumo de Potência Específica SPC".to_string(),
                "Elevação da temperatura de retorno de óleo (CMP01:OIL_TT_RET)".to_string(),
                "Aumento da corrente elétrica (CMP01:ELE_I)".to_string(),
                "Aumento da severidade vibratória (CMP01:MEC_VIB_RMS)".to_string(),
            ],
            norma_referencia: "API 619 / ISO 281".to_string(),
            acao_prescritiva: "Coletar amostra de óleo para análise (TAN, ISO 4406); inspecionar folga dos mancais.".to_string(),
            explicacao_tecnica: "A redução de η_mec desvia o torque real do torque teórico, gerando resíduo positivo r_mec > 0 (Eq. 6.6).".to_string(),
        },
        MecanismoFalha {
            id: "leito_psa_colmatado".to_string(),
            nome: "Colmatagem / Queda Excessiva de Pressão no Secador PSA".to_string(),
            capitulo: "Capítulo 15".to_string(),
            eq_ref: "Eq. 15.17 / Eq. 15.7".to_string(),
            subsistema: "Tratamento / Secagem PSA".to_string(),
            parametro: "dp_real_psa".to_string(),
            valor_severo: 1.2e5,
            kpi_chave: "dp_psa_bar".to_string(),
            direcao_piora: "aumenta".to_string(),
            deteccao_primaria: "Limiar direto (HI_des)".to_string(),
            dificuldade: "Iniciante".to_string(),
            descricao_fisica: "Compactação ou poeira de dessecante causam restrição severa ao fluxo segundo a equação de Ergun.".to_string(),
            sintomas_pi: vec![
                "Queda acentuada na pressão de entrega à rede".to_string(),
                "Diferencial de pressão no secador muito acima do nominal".to_string(),
                "Degradação drástica do índice HI_des".to_string(),
            ],
            norma_referencia: "ASME VIII Div 1 / ISO 8573-1".to_string(),
            acao_prescritiva: "Despressurizar e descarregar a torre; tamisar dessecante e substituir cargas pulverizadas.".to_string(),
            explicacao_tecnica: "A perda de carga no leito empacotado obedece à equação de Ergun (Eq. 15.17).".to_string(),
        },
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CasoCego {
    pub mecanismo_id: String,
    pub mecanismo_nome: String,
    pub severidade: f64,
    pub nivel_dificuldade: String,
    pub params_com_falha: Params,
    pub resultado_com_falha: ResultadoSistema,
}

pub fn gerar_caso_cego(nivel: &str, seed: u64) -> CasoCego {
    let catalogo = catalogo_falhas();
    let mut rng = StdRng::seed_from_u64(seed);

    let candidatos: Vec<&MecanismoFalha> = match nivel {
        "Iniciante" => catalogo.iter().filter(|m| m.dificuldade == "Iniciante").collect(),
        "Intermediario" => catalogo.iter().filter(|m| m.dificuldade == "Iniciante" || m.dificuldade == "Intermediario").collect(),
        "Avancado" => catalogo.iter().filter(|m| m.dificuldade != "Mestre").collect(),
        _ => catalogo.iter().collect(),
    };

    let mec = if !candidatos.is_empty() {
        candidatos[rng.gen_range(0..candidatos.len())]
    } else {
        &catalogo[0]
    };

    let severidade = rng.gen_range(0.35..=0.85);
    let mut params = Params::default();

    match mec.id.as_str() {
        "folga_lp" => {
            params.folga_rel = 0.002 + (mec.valor_severo - 0.002) * severidade;
        }
        "fouling_intercooler" => {
            params.r_f_equiv = mec.valor_severo * severidade;
        }
        "offloading_termico" => {
            params.t_agua = 298.15 + (mec.valor_severo - 298.15) * severidade;
        }
        "filtro_admissao" => {
            params.zeta_filtro = 2.5 + (mec.valor_severo - 2.5) * severidade;
        }
        "exaustor_hood" => {
            params.m_dot_vent = (0.5 - (0.5 - mec.valor_severo) * severidade).max(0.05);
        }
        "psa_breakthrough" => {
            params.pdp_real_c = -40.0 + (mec.valor_severo - (-40.0)) * severidade;
        }
        "desgaste_mancais" => {
            params.eta_mec = 0.96 - (0.96 - mec.valor_severo) * severidade;
        }
        "leito_psa_colmatado" => {
            params.dp_real_psa = 0.30e5 + (mec.valor_severo - 0.30e5) * severidade;
        }
        _ => {}
    }

    let resultado = sistema::simular(&params);

    CasoCego {
        mecanismo_id: mec.id.clone(),
        mecanismo_nome: mec.nome.clone(),
        severidade,
        nivel_dificuldade: nivel.to_string(),
        params_com_falha: params,
        resultado_com_falha: resultado,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AvaliacaoResposta {
    pub mecanismo_correto: bool,
    pub severidade_correta: bool,
    pub subsistema_correto: bool,
    pub pontuacao: u32,
    pub parecer_tecnico: String,
    pub explicacao_tecnica: String,
}

pub fn avaliar_resposta(
    caso: &CasoCego,
    resposta_mecanismo_id: &str,
    resposta_severidade: f64,
    resposta_subsistema: &str,
) -> AvaliacaoResposta {
    let catalogo = catalogo_falhas();
    let mec_real = catalogo.iter().find(|m| m.id == caso.mecanismo_id);

    let mec_correto = caso.mecanismo_id == resposta_mecanismo_id;
    let sev_diff = (caso.severidade - resposta_severidade).abs();
    let sev_correta = sev_diff <= 0.20;

    let sub_real = mec_real.map(|m| m.subsistema.as_str()).unwrap_or("");
    let sub_correto = sub_real.eq_ignore_ascii_case(resposta_subsistema) || mec_correto;

    let mut pts = 0;
    if mec_correto { pts += 50; }
    if sev_correta { pts += 25; }
    if sub_correto { pts += 25; }

    let parecer = if pts >= 90 {
        "Diagnóstico EXCELENTE: Identificação exata da causa-raiz e da severidade operacional.".to_string()
    } else if pts >= 60 {
        "Diagnóstico BOM: Subsistema correto, mas com imprecisão na severidade ou no mecanismo exato.".to_string()
    } else {
        "Diagnóstico INADEQUADO: Mecanismo não condizente com os sintomas de telemetria observados.".to_string()
    };

    let explicacao = mec_real
        .map(|m| format!("{} (Norma: {} - Ação: {})", m.explicacao_tecnica, m.norma_referencia, m.acao_prescritiva))
        .unwrap_or_default();

    AvaliacaoResposta {
        mecanismo_correto: mec_correto,
        severidade_correta: sev_correta,
        subsistema_correto: sub_correto,
        pontuacao: pts,
        parecer_tecnico: parecer,
        explicacao_tecnica: explicacao,
    }
}

pub fn aplicar_falha(
    params_base: &Params,
    mecanismo_id: &str,
    severidade: f64,
) -> Result<Params, String> {
    if !severidade.is_finite() || !(0.0..=1.0).contains(&severidade) {
        return Err("A severidade deve ser um número entre 0 e 1.".to_string());
    }
    let catalogo = catalogo_falhas();
    let mec = catalogo
        .iter()
        .find(|m| m.id == mecanismo_id)
        .ok_or_else(|| format!("Mecanismo não simulável no laboratório Rust: {mecanismo_id}"))?;
    let mut params = params_base.clone();
    let interpolar = |inicial: f64| inicial + severidade * (mec.valor_severo - inicial);
    match mec.parametro.as_str() {
        "folga_rel" => params.folga_rel = interpolar(params.folga_rel),
        "r_f_equiv" => params.r_f_equiv = interpolar(params.r_f_equiv),
        "t_agua" => params.t_agua = interpolar(params.t_agua),
        "zeta_filtro" => params.zeta_filtro = interpolar(params.zeta_filtro),
        "m_dot_vent" => params.m_dot_vent = interpolar(params.m_dot_vent),
        "pdp_real_c" => params.pdp_real_c = interpolar(params.pdp_real_c),
        "eta_mec" => params.eta_mec = interpolar(params.eta_mec),
        "dp_real_psa" => params.dp_real_psa = interpolar(params.dp_real_psa),
        parametro => return Err(format!("Parâmetro sem modelo no núcleo Rust: {parametro}")),
    }
    Ok(params)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContribuicaoResiduo {
    pub tag: String,
    pub descricao: String,
    pub unidade: String,
    pub observado: f64,
    pub previsto: f64,
    pub contribuicao_j: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HipoteseDiagnostico {
    pub mecanismo_id: String,
    pub mecanismo_nome: String,
    pub custo_j: f64,
    pub peso_relativo: f64,
    pub contribuicoes: Vec<ContribuicaoResiduo>,
}

fn sigma_tag(sufixo: &str) -> f64 {
    match sufixo {
        "LP_PSUC" => 0.01,
        "LP_TDISC" => 1.5,
        "LP_CLEARANCE" => 0.5,
        "IC_TW_IN" => 0.8,
        "IC_PINT" => 0.05,
        "IC_DP" => 5.0,
        "IC_MCOND" => 0.5,
        "HP_PDISC" => 0.08,
        "HP_TDISC" => 1.8,
        "HP_AXIAL" => 2.0,
        "AC_TAC_OUT" => 1.0,
        "PSA_TDP" => 2.0,
        "PSA_MPURGE" => 0.005,
        "FLT_DP" => 8.0,
        "TK_PTK" => 0.05,
        "TK_LTK" => 2.0,
        "HDR_MTOT" => 0.01,
        "ELE_VL" => 20.0,
        "ELE_I" => 0.8,
        "ELE_FREQ" => 0.2,
        "MEC_RPM" => 15.0,
        "MEC_TORQ" => 10.0,
        "MEC_VIB_RMS" => 0.2,
        "OIL_TT_RET" => 1.2,
        "OIL_PT_SUP" => 0.05,
        _ => 1.0,
    }
}

pub fn classificar_falha_detalhado(
    params_base: &Params,
    params_observado: &Params,
    res_obs: &ResultadoSistema,
) -> Vec<HipoteseDiagnostico> {
    let snap_obs = pi_telemetry::extrair_snapshot_pi(
        res_obs,
        params_observado,
        "CMP01",
        false,
        None,
    );
    classificar_falha_snapshot(params_base, &snap_obs)
}

pub fn classificar_falha_snapshot(
    params_base: &Params,
    snap_obs: &HashMap<String, pi_telemetry::SnapshotTag>,
) -> Vec<HipoteseDiagnostico> {
    let mut hipoteses: Vec<HipoteseDiagnostico> = catalogo_falhas()
        .iter()
        .map(|mec| {
            let p_test = aplicar_falha(params_base, &mec.id, 1.0)
                .expect("o catálogo do laboratório deve conter apenas mecanismos simuláveis");
            let res_test = sistema::simular(&p_test);
            let snap_test = pi_telemetry::extrair_snapshot_pi(
                &res_test,
                &p_test,
                "CMP01",
                false,
                None,
            );
            let mut contribuicoes: Vec<ContribuicaoResiduo> = snap_obs
                .values()
                .filter_map(|obs| {
                    snap_test.values().find(|prev| prev.sufixo == obs.sufixo).map(|prev| {
                        let residuo = (obs.valor - prev.valor) / sigma_tag(&obs.sufixo);
                        ContribuicaoResiduo {
                            tag: obs.tag.clone(),
                            descricao: obs.descricao.clone(),
                            unidade: obs.unidade.clone(),
                            observado: obs.valor,
                            previsto: prev.valor,
                            contribuicao_j: residuo * residuo,
                        }
                    })
                })
                .collect();
            let n_tags = contribuicoes.len().max(1) as f64;
            let custo_j = contribuicoes
                .iter()
                .map(|contribuicao| contribuicao.contribuicao_j)
                .sum::<f64>()
                / n_tags;
            for contribuicao in &mut contribuicoes {
                contribuicao.contribuicao_j /= n_tags;
            }
            contribuicoes.sort_by(|a, b| {
                b.contribuicao_j
                    .total_cmp(&a.contribuicao_j)
                    .then_with(|| a.tag.cmp(&b.tag))
            });
            HipoteseDiagnostico {
                mecanismo_id: mec.id.clone(),
                mecanismo_nome: mec.nome.clone(),
                custo_j,
                peso_relativo: 0.0,
                contribuicoes,
            }
        })
        .collect();

    hipoteses.sort_by(|a, b| {
        a.custo_j
            .total_cmp(&b.custo_j)
            .then_with(|| a.mecanismo_id.cmp(&b.mecanismo_id))
    });
    let custo_minimo = hipoteses.first().map(|h| h.custo_j).unwrap_or(0.0);
    let pesos: Vec<f64> = hipoteses
        .iter()
        .map(|h| (-(h.custo_j - custo_minimo) / 2.0).exp())
        .collect();
    let soma_pesos: f64 = pesos.iter().sum();
    for (hipotese, peso) in hipoteses.iter_mut().zip(pesos) {
        hipotese.peso_relativo = if soma_pesos > 0.0 {
            peso / soma_pesos
        } else {
            0.0
        };
    }
    hipoteses
}

pub fn classificar_falha(
    params_base: &Params,
    res_obs: &ResultadoSistema,
) -> Vec<(String, f64)> {
    classificar_falha_detalhado(params_base, params_base, res_obs)
        .into_iter()
        .map(|hipotese| (hipotese.mecanismo_id, hipotese.peso_relativo))
        .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResultadoLaboratorio {
    pub mecanismo: MecanismoFalha,
    pub severidade: f64,
    pub params_com_falha: Params,
    pub resultado_base: ResultadoSistema,
    pub resultado_com_falha: ResultadoSistema,
    pub hipoteses: Vec<HipoteseDiagnostico>,
    pub diagnostico_confere: bool,
    pub kpi_nome: String,
    pub kpi_unidade: String,
    pub kpi_base: f64,
    pub kpi_falha: f64,
    pub kpi_delta_pct: f64,
}

fn valor_kpi(mecanismo: &str, params: &Params, resultado: &ResultadoSistema) -> (f64, &'static str) {
    match mecanismo {
        "eta_v_lp" => (resultado.kpis.eta_v_lp, "-"),
        "efetividade_intercooler" => (resultado.kpis.efetividade_intercooler, "-"),
        "w_hp_kw" => (resultado.potencias.w_hp / 1000.0, "kW"),
        "dp_filtro_mbar" => (resultado.kpis.dp_filtro_mbar, "mbar"),
        "t_hood_c" => (resultado.kpis.t_hood_c, "°C"),
        "hi_des" => (resultado.kpis.hi_des, "-"),
        "spc" => (resultado.kpis.spc, "kW·min/m³"),
        "dp_psa_bar" => (params.dp_real_psa / 1.0e5, "bar"),
        _ => (resultado.kpis.spc, "kW·min/m³"),
    }
}

pub fn simular_laboratorio(
    params_base: &Params,
    mecanismo_id: &str,
    severidade: f64,
) -> Result<ResultadoLaboratorio, String> {
    let params_com_falha = aplicar_falha(params_base, mecanismo_id, severidade)?;
    let mecanismo = catalogo_falhas()
        .into_iter()
        .find(|m| m.id == mecanismo_id)
        .ok_or_else(|| format!("Mecanismo desconhecido: {mecanismo_id}"))?;
    let resultado_base = sistema::simular(params_base);
    let resultado_com_falha = sistema::simular(&params_com_falha);
    let hipoteses = classificar_falha_detalhado(
        params_base,
        &params_com_falha,
        &resultado_com_falha,
    );
    let diagnostico_confere = hipoteses
        .first()
        .map(|hipotese| hipotese.mecanismo_id == mecanismo_id)
        .unwrap_or(false);
    let (kpi_base, kpi_unidade) = valor_kpi(&mecanismo.kpi_chave, params_base, &resultado_base);
    let (kpi_falha, _) = valor_kpi(
        &mecanismo.kpi_chave,
        &params_com_falha,
        &resultado_com_falha,
    );
    let kpi_delta_pct = if kpi_base.abs() > f64::EPSILON {
        100.0 * (kpi_falha - kpi_base) / kpi_base.abs()
    } else {
        0.0
    };

    Ok(ResultadoLaboratorio {
        kpi_nome: mecanismo.kpi_chave.clone(),
        mecanismo,
        severidade,
        params_com_falha,
        resultado_base,
        resultado_com_falha,
        hipoteses,
        diagnostico_confere,
        kpi_unidade: kpi_unidade.to_string(),
        kpi_base,
        kpi_falha,
        kpi_delta_pct,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_treinamento_gerar_e_avaliar() {
        let caso = gerar_caso_cego("Iniciante", 42);
        assert!(!caso.mecanismo_id.is_empty());

        let aval = avaliar_resposta(&caso, &caso.mecanismo_id, caso.severidade, "subsistema_teste");
        assert!(aval.mecanismo_correto);
        assert!(aval.severidade_correta);
        assert!(aval.pontuacao >= 75);
    }

    #[test]
    fn test_classificador_multi_mecanismo() {
        let base = Params::default();
        let mut falha = base.clone();
        falha.folga_rel = 0.012;
        let res = sistema::simular(&falha);

        let ranking = classificar_falha(&base, &res);
        assert!(!ranking.is_empty());
        assert!(ranking[0].1 > 0.0);
    }

    #[test]
    fn test_aplicar_falha_interpola_e_rejeita_entradas() {
        let base = Params::default();
        let falha = aplicar_falha(&base, "folga_lp", 0.5).unwrap();
        let esperado = base.folga_rel + 0.5 * (0.020 - base.folga_rel);
        assert!((falha.folga_rel - esperado).abs() < 1e-12);
        assert!((falha.r_f_equiv - base.r_f_equiv).abs() < 1e-12);
        assert!(aplicar_falha(&base, "folga_lp", -0.1).is_err());
        assert!(aplicar_falha(&base, "folga_lp", f64::NAN).is_err());
        assert!(aplicar_falha(&base, "mecanismo_inexistente", 0.5).is_err());
    }

    #[test]
    fn test_laboratorio_severidade_altera_resultado_observado() {
        let base = Params::default();
        let leve = simular_laboratorio(&base, "filtro_admissao", 0.25).unwrap();
        let severa = simular_laboratorio(&base, "filtro_admissao", 0.75).unwrap();
        assert!(severa.resultado_com_falha.kpis.dp_filtro_mbar
            > leve.resultado_com_falha.kpis.dp_filtro_mbar);
        assert_eq!(leve.mecanismo.id, "filtro_admissao");
        assert_eq!(leve.severidade, 0.25);
        assert!(leve.kpi_falha > leve.kpi_base);
        assert!(leve.hipoteses.iter().any(|h| h.mecanismo_id == "filtro_admissao"));
    }

    #[test]
    fn test_classificador_snapshot_externo_tem_paridade_com_observado() {
        let base = Params::default();
        let observado = Params {
            folga_rel: 0.010,
            ..base.clone()
        };
        let resultado = sistema::simular(&observado);
        let snapshot = pi_telemetry::extrair_snapshot_pi(
            &resultado,
            &observado,
            "CMP01",
            false,
            None,
        );
        let esperado = classificar_falha_detalhado(&base, &observado, &resultado);
        let externo = classificar_falha_snapshot(&base, &snapshot);
        assert_eq!(externo.len(), esperado.len());
        for (a, b) in externo.iter().zip(esperado.iter()) {
            assert_eq!(a.mecanismo_id, b.mecanismo_id);
            assert!((a.custo_j - b.custo_j).abs() < 1e-12);
        }
    }

    #[test]
    fn test_contribuicoes_recompoem_custo_e_pesos_somam_um() {
        let base = Params::default();
        let laboratorio = simular_laboratorio(&base, "fouling_intercooler", 0.5).unwrap();
        let soma_pesos: f64 = laboratorio.hipoteses.iter().map(|h| h.peso_relativo).sum();
        assert!((soma_pesos - 1.0).abs() < 1e-12);
        assert!(laboratorio.hipoteses.windows(2).all(|par| par[0].custo_j <= par[1].custo_j));
        for hipotese in laboratorio.hipoteses {
            let soma: f64 = hipotese.contribuicoes.iter().map(|c| c.contribuicao_j).sum();
            assert!((soma - hipotese.custo_j).abs() < 1e-9);
            assert!(hipotese.contribuicoes.iter().any(|c| c.contribuicao_j > 0.0));
        }
    }
}
