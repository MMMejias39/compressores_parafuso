//! Catálogo comercial e triagem de compatibilidade de unidades no mesmo header.
//!
//! A seleção é destinada à simulação e ao treinamento. Não substitui o projeto
//! do header, a análise do fabricante nem os procedimentos de segurança.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;

use crate::frota::MaquinaFrota;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModeloComercial {
    pub id: String,
    pub fabricante: String,
    pub modelo: String,
    pub configuracao: String,
    pub refrigeracao: String,
    pub acionamento: String,
    pub controle: String,
    pub pressao_min_bar: f64,
    pub pressao_max_bar: f64,
    pub pressao_nominal_bar: f64,
    pub fad_min_m3_min: f64,
    pub fad_max_m3_min: f64,
    pub qualidade_ar: String,
    pub fonte_url: String,
    pub fonte_descricao: String,
    pub data_consulta: String,
    pub manutencao: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequisitosHeader {
    pub setpoint_bar: f64,
    pub demanda_m3_min: f64,
    pub qualidade_requerida: String,
    pub controlador_comum: bool,
    pub retencao_individual: bool,
    pub isolamento_individual: bool,
    pub protecao_individual: bool,
}

impl Default for RequisitosHeader {
    fn default() -> Self {
        Self {
            setpoint_bar: 8.6,
            demanda_m3_min: 10.0,
            qualidade_requerida: "ISO 8573-1 Classe 0".to_string(),
            controlador_comum: true,
            retencao_individual: true,
            isolamento_individual: true,
            protecao_individual: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResultadoCompatibilidade {
    pub compativel: bool,
    pub erros: Vec<String>,
    pub avisos: Vec<String>,
    pub fad_total_m3_min: f64,
    pub pressao_min_comum_bar: f64,
    pub pressao_max_comum_bar: f64,
}

pub fn carregar_catalogo() -> Result<Vec<ModeloComercial>, String> {
    serde_json::from_str(include_str!("../../../../catalogo/compressores_comerciais.json"))
        .map_err(|erro| format!("Falha ao ler o catálogo comercial: {erro}"))
}

pub fn modelos_por_ids(ids: &[String]) -> Result<Vec<ModeloComercial>, String> {
    let catalogo = carregar_catalogo()?;
    let mut ids_unicos = Vec::new();
    for id in ids {
        if !ids_unicos.contains(id) {
            ids_unicos.push(id.clone());
        }
    }
    let mut modelos = Vec::new();
    for id in ids_unicos {
        let modelo = catalogo
            .iter()
            .find(|modelo| modelo.id == id)
            .cloned()
            .ok_or_else(|| format!("Modelo não catalogado: {id}"))?;
        modelos.push(modelo);
    }
    Ok(modelos)
}

pub fn validar_header(
    modelos: &[ModeloComercial],
    requisitos: &RequisitosHeader,
) -> ResultadoCompatibilidade {
    let mut erros = Vec::new();
    let mut avisos = Vec::new();
    if modelos.is_empty() {
        return ResultadoCompatibilidade {
            compativel: false,
            erros: vec!["Selecione pelo menos um modelo comercial.".to_string()],
            avisos,
            fad_total_m3_min: 0.0,
            pressao_min_comum_bar: f64::NAN,
            pressao_max_comum_bar: f64::NAN,
        };
    }

    let pressao_min = modelos
        .iter()
        .map(|modelo| modelo.pressao_min_bar)
        .fold(f64::NEG_INFINITY, f64::max);
    let pressao_max = modelos
        .iter()
        .map(|modelo| modelo.pressao_max_bar)
        .fold(f64::INFINITY, f64::min);
    let fad_total = modelos.iter().map(|modelo| modelo.fad_max_m3_min).sum::<f64>();

    if !requisitos.setpoint_bar.is_finite()
        || !requisitos.demanda_m3_min.is_finite()
        || requisitos.demanda_m3_min <= 0.0
    {
        erros.push("Setpoint e demanda devem ser finitos; a demanda deve ser positiva.".to_string());
    }
    if pressao_min > pressao_max {
        erros.push("As faixas de pressão documentadas não têm interseção.".to_string());
    } else if requisitos.setpoint_bar < pressao_min || requisitos.setpoint_bar > pressao_max {
        erros.push(format!(
            "Setpoint fora da interseção das faixas ({pressao_min:.2}--{pressao_max:.2} bar)."
        ));
    }
    if requisitos.demanda_m3_min > fad_total {
        erros.push(format!(
            "Demanda ({:.2} m³/min) excede a FAD máxima agregada ({fad_total:.2} m³/min).",
            requisitos.demanda_m3_min
        ));
    }
    if modelos
        .iter()
        .any(|modelo| modelo.qualidade_ar != requisitos.qualidade_requerida)
    {
        erros.push(format!(
            "A qualidade de uma ou mais unidades não atende a {}.",
            requisitos.qualidade_requerida
        ));
    }
    if modelos.len() > 1 && !requisitos.controlador_comum {
        erros.push("Unidades em paralelo exigem estratégia comum de controle e sequenciamento.".to_string());
    }
    if !requisitos.retencao_individual {
        erros.push("Cada unidade deve ter retenção individual para impedir refluxo do header.".to_string());
    }
    if !requisitos.isolamento_individual {
        erros.push("Cada unidade deve permitir isolamento individual para manutenção.".to_string());
    }
    if !requisitos.protecao_individual {
        erros.push("Cada unidade deve manter suas proteções e intertravamentos individuais.".to_string());
    }

    let controles = modelos
        .iter()
        .map(|modelo| modelo.controle.as_str())
        .collect::<HashSet<_>>();
    if controles.len() > 1 {
        avisos.push("A frota mistura estratégias de controle; definir mestre, cascata e anti-ciclagem.".to_string());
    }
    let fabricantes = modelos
        .iter()
        .map(|modelo| modelo.fabricante.as_str())
        .collect::<HashSet<_>>();
    if fabricantes.len() > 1 {
        avisos.push("Modelos diferentes exigem parâmetros, alarmes e manutenção específicos por unidade.".to_string());
    }
    let fad_min_total = modelos
        .iter()
        .map(|modelo| modelo.fad_min_m3_min)
        .sum::<f64>();
    if modelos.iter().any(|modelo| modelo.fad_min_m3_min > 0.0)
        && requisitos.demanda_m3_min < fad_min_total
    {
        avisos.push("A demanda está abaixo da soma das vazões mínimas documentadas; prever estágios em standby.".to_string());
    }

    ResultadoCompatibilidade {
        compativel: erros.is_empty(),
        erros,
        avisos,
        fad_total_m3_min: fad_total,
        pressao_min_comum_bar: pressao_min,
        pressao_max_comum_bar: pressao_max,
    }
}

pub fn configurar_frota_comercial(
    frota: &mut [MaquinaFrota],
    modelos: &[ModeloComercial],
) -> Result<(), String> {
    if frota.len() != modelos.len() {
        return Err("A frota e a seleção devem ter o mesmo número de unidades.".to_string());
    }
    for (maquina, modelo) in frota.iter_mut().zip(modelos.iter()) {
        maquina.nome = format!("{} — {} {}", maquina.id, modelo.fabricante, modelo.modelo);
        maquina.params.fad_m3_min = modelo.fad_max_m3_min;
        maquina.params.n_compressores = modelos.len() as u32;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frota::criar_frota_padrao_offshore;

    fn ids() -> Vec<String> {
        [
            "atlas_zt75_vsd_10_4",
            "ingersoll_nirvana_sh75",
            "gardner_ultima_u75",
            "kaeser_csg75_at_8_6",
        ]
        .iter()
        .map(|id| id.to_string())
        .collect()
    }

    #[test]
    fn catalogo_tem_quatro_modelos_com_fontes() {
        let catalogo = carregar_catalogo().unwrap();
        assert_eq!(catalogo.len(), 4);
        assert!(catalogo.iter().all(|modelo| modelo.fonte_url.starts_with("https://")));
    }

    #[test]
    fn header_misto_compativel() {
        let modelos = modelos_por_ids(&ids()).unwrap();
        let resultado = validar_header(
            &modelos,
            &RequisitosHeader {
                demanda_m3_min: 20.0,
                ..RequisitosHeader::default()
            },
        );
        assert!(resultado.compativel);
        assert!((resultado.fad_total_m3_min - 40.19).abs() < 1e-9);
    }

    #[test]
    fn rejeita_pressao_demanda_e_ausencia_de_protecoes() {
        let modelos = modelos_por_ids(&ids()).unwrap();
        let resultado = validar_header(
            &modelos,
            &RequisitosHeader {
                setpoint_bar: 12.0,
                demanda_m3_min: 100.0,
                controlador_comum: false,
                retencao_individual: false,
                isolamento_individual: false,
                protecao_individual: false,
                ..RequisitosHeader::default()
            },
        );
        assert!(!resultado.compativel);
        assert_eq!(resultado.erros.len(), 6);
    }

    #[test]
    fn configura_frota_mista() {
        let modelos = modelos_por_ids(&ids()[..2].to_vec()).unwrap();
        let mut frota = criar_frota_padrao_offshore(2);
        configurar_frota_comercial(&mut frota, &modelos).unwrap();
        assert_eq!(frota[0].params.fad_m3_min, 12.0);
        assert_eq!(frota[1].params.fad_m3_min, 10.7);
        assert!(frota[1].nome.contains("Ingersoll Rand"));
    }
}
