//! Catálogo comercial e triagem de compatibilidade de unidades no mesmo header.
//!
//! A seleção é destinada à simulação e ao treinamento. Não substitui o projeto
//! do header, a análise do fabricante nem os procedimentos de segurança.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;

use crate::frota::MaquinaFrota;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DimensoesEnvelope {
    pub comprimento: f64,
    pub largura: f64,
    pub altura: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModeloComercial {
    pub id: String,
    pub fabricante: String,
    #[serde(default)]
    pub pais_origem: Option<String>,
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
    #[serde(default)]
    pub dimensoes_m: DimensoesEnvelope,
    pub massa_kg: Option<f64>,
    pub potencia_nominal_kw: Option<f64>,
    pub ruido_db_a: Option<f64>,
    pub fonte_dimensoes_url: Option<String>,
    pub fonte_dimensoes_descricao: Option<String>,
    #[serde(default)]
    pub manual_url: Option<String>,
    #[serde(default)]
    pub manual_descricao: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TecnologiaSecagem {
    Psa,
    TamborRotativo,
    Refrigeracao,
}

impl Default for TecnologiaSecagem {
    fn default() -> Self {
        Self::Psa
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecadoraComercial {
    pub id: String,
    pub fabricante: String,
    pub modelo: String,
    pub tecnologia: TecnologiaSecagem,
    pub capacidade_m3_min: f64,
    pub ponto_orvalho_c: f64,
    pub pressao_max_bar: f64,
    pub perda_carga_bar: f64,
    pub potencia_kw: Option<f64>,
    pub dimensoes_m: DimensoesEnvelope,
    pub massa_kg: Option<f64>,
    pub fonte_url: String,
    pub fonte_descricao: String,
    pub data_consulta: String,
    pub manual_url: Option<String>,
    pub manual_descricao: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FiltroComercial {
    pub id: String,
    pub fabricante: String,
    pub modelo: String,
    pub capacidade_m3_min: f64,
    pub pressao_referencia_bar: f64,
    pub pressao_max_bar: f64,
    pub eficiencia_oleo_mg_m3: f64,
    pub dimensoes_m: DimensoesEnvelope,
    pub massa_kg: Option<f64>,
    pub fonte_url: String,
    pub fonte_descricao: String,
    pub data_consulta: String,
}

pub fn carregar_catalogo_secadoras() -> Result<Vec<SecadoraComercial>, String> {
    serde_json::from_str(include_str!("../../../../catalogo/secadoras_comerciais.json"))
        .map_err(|erro| format!("Falha ao ler o catálogo de secadoras: {erro}"))
}

pub fn carregar_catalogo_filtros() -> Result<Vec<FiltroComercial>, String> {
    serde_json::from_str(include_str!("../../../../catalogo/filtros_comerciais.json"))
        .map_err(|erro| format!("Falha ao ler o catálogo de filtros: {erro}"))
}

pub fn fator_correcao_filtro(pressao_bar: f64) -> Option<f64> {
    const PRESSOES: [f64; 12] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 10.0, 12.0, 14.0, 16.0];
    const FATORES: [f64; 12] = [0.38, 0.53, 0.65, 0.75, 0.83, 0.92, 1.0, 1.06, 1.20, 1.31, 1.41, 1.50];
    if !pressao_bar.is_finite() || pressao_bar < PRESSOES[0] || pressao_bar > PRESSOES[PRESSOES.len() - 1] {
        return None;
    }
    let indice = PRESSOES
        .iter()
        .position(|pressao| (pressao_bar - pressao).abs() < 1e-9)
        .or_else(|| PRESSOES.windows(2).position(|faixa| pressao_bar >= faixa[0] && pressao_bar <= faixa[1]).map(|i| i + 1))?;
    if (pressao_bar - PRESSOES[indice]).abs() < 1e-9 {
        Some(FATORES[indice])
    } else {
        let fracao = (pressao_bar - PRESSOES[indice - 1]) / (PRESSOES[indice] - PRESSOES[indice - 1]);
        Some(FATORES[indice - 1] + fracao * (FATORES[indice] - FATORES[indice - 1]))
    }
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
    #[serde(default)]
    pub demanda_pico_m3_min: Option<f64>,
    #[serde(default = "ponto_orvalho_padrao")]
    pub ponto_orvalho_requerido_c: f64,
    #[serde(default)]
    pub perdas_rede_percent: f64,
    #[serde(default)]
    pub margem_capacidade_percent: f64,
    #[serde(default)]
    pub autonomia_reserva_s: f64,
    #[serde(default = "pressao_minima_padrao")]
    pub pressao_minima_rede_bar: f64,
}

fn ponto_orvalho_padrao() -> f64 {
    -40.0
}

fn pressao_minima_padrao() -> f64 {
    7.0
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
            demanda_pico_m3_min: None,
            ponto_orvalho_requerido_c: ponto_orvalho_padrao(),
            perdas_rede_percent: 0.0,
            margem_capacidade_percent: 0.0,
            autonomia_reserva_s: 0.0,
            pressao_minima_rede_bar: pressao_minima_padrao(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DistribuicaoUtilidade {
    Comum,
    PorTrem,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfiguracaoSecadoras {
    pub quantidade: usize,
    pub capacidade_unitaria_m3_min: f64,
    pub distribuicao: DistribuicaoUtilidade,
    #[serde(default)]
    pub tecnologia: TecnologiaSecagem,
    #[serde(default = "modelo_secadora_padrao")]
    pub modelo_id: String,
    #[serde(default = "ponto_orvalho_secadora_padrao")]
    pub ponto_orvalho_c: Option<f64>,
    #[serde(default)]
    pub purga_percentual: f64,
}

fn modelo_secadora_padrao() -> String {
    "personalizada".to_string()
}

fn ponto_orvalho_secadora_padrao() -> Option<f64> {
    Some(-40.0)
}

impl Default for ConfiguracaoSecadoras {
    fn default() -> Self {
        Self {
            quantidade: 1,
            capacidade_unitaria_m3_min: 25.0,
            distribuicao: DistribuicaoUtilidade::Comum,
            tecnologia: TecnologiaSecagem::Psa,
            modelo_id: modelo_secadora_padrao(),
            ponto_orvalho_c: ponto_orvalho_secadora_padrao(),
            purga_percentual: 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfiguracaoVasosPulmao {
    pub quantidade: usize,
    pub volume_unitario_m3: f64,
    pub distribuicao: DistribuicaoUtilidade,
}

impl Default for ConfiguracaoVasosPulmao {
    fn default() -> Self {
        Self {
            quantidade: 1,
            volume_unitario_m3: 2.0,
            distribuicao: DistribuicaoUtilidade::Comum,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfiguracaoFiltragem {
    pub quantidade: usize,
    pub modelo_id: String,
    pub distribuicao: DistribuicaoUtilidade,
    pub pre_coalescente: bool,
    pub pos_particulas: bool,
    pub carvao_ativado: bool,
}

impl Default for ConfiguracaoFiltragem {
    fn default() -> Self {
        Self {
            quantidade: 1,
            modelo_id: "atlas_ud_550_plus".to_string(),
            distribuicao: DistribuicaoUtilidade::Comum,
            pre_coalescente: true,
            pos_particulas: true,
            carvao_ativado: false,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UtilidadesFrota {
    pub secadoras: ConfiguracaoSecadoras,
    #[serde(default)]
    pub filtros: ConfiguracaoFiltragem,
    pub vasos_pulmao: ConfiguracaoVasosPulmao,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DimensionamentoFrota {
    pub demanda_m3_min: f64,
    pub demanda_rede_m3_min: f64,
    pub demanda_projeto_m3_min: f64,
    pub purga_secagem_percentual: f64,
    pub ponto_orvalho_requerido_c: f64,
    pub tecnologia_secagem: TecnologiaSecagem,
    pub secadora_modelo: String,
    pub ponto_orvalho_secadora_c: Option<f64>,
    pub unidades_instaladas: usize,
    pub unidades_em_servico: usize,
    pub unidades_reserva: usize,
    pub filosofia_operacao: String,
    pub fad_instalada_m3_min: f64,
    pub fad_em_servico_m3_min: f64,
    pub minimo_unidades_em_servico: Option<usize>,
    pub minimo_unidades_instaladas: Option<usize>,
    pub compressores_atendem_demanda: bool,
    pub secadoras_instaladas: usize,
    pub capacidade_secagem_total_m3_min: f64,
    pub secagem_atende_demanda: bool,
    pub filtros_instalados: usize,
    pub filtro_modelo: String,
    pub capacidade_filtragem_total_m3_min: f64,
    pub filtragem_atende_demanda: bool,
    pub distribuicao_filtros: DistribuicaoUtilidade,
    pub vasos_pulmao_instalados: usize,
    pub volume_pulmao_total_m3: f64,
    pub volume_pulmao_recomendado_m3: Option<f64>,
    pub distribuicao_secadoras: DistribuicaoUtilidade,
    pub distribuicao_vasos: DistribuicaoUtilidade,
    pub atende_demanda: bool,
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
    if requisitos.demanda_pico_m3_min.is_some_and(|pico| !pico.is_finite() || pico <= 0.0) {
        erros.push("A demanda de pico, quando informada, deve ser positiva e finita.".to_string());
    }
    if !requisitos.ponto_orvalho_requerido_c.is_finite() {
        erros.push("O ponto de orvalho requerido deve ser finito.".to_string());
    }
    if !requisitos.perdas_rede_percent.is_finite()
        || !(0.0..95.0).contains(&requisitos.perdas_rede_percent)
        || !requisitos.margem_capacidade_percent.is_finite()
        || !(0.0..=200.0).contains(&requisitos.margem_capacidade_percent)
    {
        erros.push("Perdas da rede devem ficar entre 0 e 95%; a margem deve ficar entre 0 e 200%.".to_string());
    }
    if !requisitos.autonomia_reserva_s.is_finite() || requisitos.autonomia_reserva_s < 0.0 {
        erros.push("A autonomia de reserva deve ser finita e não negativa.".to_string());
    }
    if !requisitos.pressao_minima_rede_bar.is_finite()
        || requisitos.pressao_minima_rede_bar <= 0.0
        || (requisitos.autonomia_reserva_s > 0.0
            && requisitos.pressao_minima_rede_bar >= requisitos.setpoint_bar)
    {
        erros.push("Para calcular autonomia, a pressão mínima da rede deve ser positiva e menor que o setpoint.".to_string());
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
        maquina.em_servico = true;
    }
    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnidadeFrota {
    pub modelo_id: String,
    pub quantidade: usize,
    #[serde(default)]
    pub em_servico: Option<usize>,
    pub setpoint_bar: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PosicaoLayout {
    pub x_m: f64,
    pub y_m: f64,
    pub rotacao_graus: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VasoLayout {
    pub id: String,
    pub nome: String,
    pub tipo: String,
    pub diametro_m: f64,
    pub altura_m: f64,
    pub volume_m3: Option<f64>,
    #[serde(default)]
    pub comprimento_m: Option<f64>,
    #[serde(default)]
    pub largura_m: Option<f64>,
    #[serde(default)]
    pub trem: Option<usize>,
    #[serde(default)]
    pub posicao: Option<PosicaoLayout>,
}

pub fn dimensoes_vaso_layout(vaso: &VasoLayout) -> (f64, f64) {
    (
        vaso.comprimento_m.unwrap_or(vaso.diametro_m),
        vaso.largura_m.unwrap_or(vaso.diametro_m),
    )
}

pub fn vasos_configurados(
    utilidades: &UtilidadesFrota,
    existentes: &[VasoLayout],
) -> Vec<VasoLayout> {
    let mut vasos = Vec::new();
    let configuracao_vasos = &utilidades.vasos_pulmao;
    for indice in 0..configuracao_vasos.quantidade {
        let numero = indice + 1;
        let por_trem = configuracao_vasos.distribuicao == DistribuicaoUtilidade::PorTrem;
        let id = if por_trem {
            format!("TK-AR-T{numero:02}")
        } else {
            format!("TK-AR-{numero:02}")
        };
        let nome = if por_trem {
            format!("Vaso pulmão — trem {numero}")
        } else {
            format!("Vaso pulmão de ar {numero}")
        };
        let existente = existentes.iter().find(|vaso| vaso.id == id);
        vasos.push(VasoLayout {
            id,
            nome,
            tipo: "vaso_pulmao".to_string(),
            diametro_m: existente.map(|vaso| vaso.diametro_m).unwrap_or(1.20),
            altura_m: existente.map(|vaso| vaso.altura_m).unwrap_or(2.40),
            volume_m3: Some(configuracao_vasos.volume_unitario_m3),
            comprimento_m: None,
            largura_m: None,
            trem: por_trem.then_some(numero),
            posicao: existente.and_then(|vaso| vaso.posicao.clone()),
        });
    }

    let configuracao_secadoras = &utilidades.secadoras;
    let catalogo_secadoras = carregar_catalogo_secadoras().unwrap_or_default();
    let secadora_comercial = catalogo_secadoras
        .iter()
        .find(|modelo| modelo.id == configuracao_secadoras.modelo_id);
    for indice in 0..configuracao_secadoras.quantidade {
        let numero = indice + 1;
        let por_trem = configuracao_secadoras.distribuicao == DistribuicaoUtilidade::PorTrem;
        let prefixo = if por_trem {
            format!("PSA-T{numero:02}")
        } else if configuracao_secadoras.quantidade == 1 {
            "PSA".to_string()
        } else {
            format!("PSA-{numero:02}")
        };
        if configuracao_secadoras.tecnologia == TecnologiaSecagem::Psa {
            for torre in ["A", "B"] {
                let id = format!("{prefixo}-{torre}");
                let nome = if por_trem {
                    format!("Torre {torre} — secadora do trem {numero}")
                } else {
                    format!("Torre {torre} — secadora {numero}")
                };
                let existente = existentes.iter().find(|vaso| vaso.id == id);
                vasos.push(VasoLayout {
                    id,
                    nome,
                    tipo: "torre_psa".to_string(),
                    diametro_m: existente.map(|vaso| vaso.diametro_m).unwrap_or(0.30),
                    altura_m: existente.map(|vaso| vaso.altura_m).unwrap_or(2.80),
                    volume_m3: None,
                    comprimento_m: None,
                    largura_m: None,
                    trem: por_trem.then_some(numero),
                    posicao: existente.and_then(|vaso| vaso.posicao.clone()),
                });
            }
        } else {
            let id = if por_trem { format!("DRY-T{numero:02}") } else { format!("DRY-{numero:02}") };
            let existente = existentes.iter().find(|vaso| vaso.id == id);
            let dimensoes = secadora_comercial.map(|modelo| &modelo.dimensoes_m);
            let tipo = if configuracao_secadoras.tecnologia == TecnologiaSecagem::TamborRotativo {
                "secadora_tambor"
            } else {
                "secadora_refrigeracao"
            };
            let nome_modelo = secadora_comercial
                .map(|modelo| format!("{} {}", modelo.fabricante, modelo.modelo))
                .unwrap_or_else(|| "Secadora personalizada".to_string());
            vasos.push(VasoLayout {
                id,
                nome: format!("{nome_modelo} — {}", if por_trem { format!("trem {numero}") } else { "comum".to_string() }),
                tipo: tipo.to_string(),
                diametro_m: existente.map(|vaso| vaso.diametro_m).unwrap_or(0.80),
                altura_m: existente.map(|vaso| vaso.altura_m).or(dimensoes.map(|dim| dim.altura)).unwrap_or(1.80),
                volume_m3: None,
                comprimento_m: existente.and_then(|vaso| vaso.comprimento_m).or(dimensoes.map(|dim| dim.comprimento)).or(Some(1.20)),
                largura_m: existente.and_then(|vaso| vaso.largura_m).or(dimensoes.map(|dim| dim.largura)).or(Some(0.80)),
                trem: por_trem.then_some(numero),
                posicao: existente.and_then(|vaso| vaso.posicao.clone()),
            });
        }
    }

    let configuracao_filtros = &utilidades.filtros;
    let catalogo_filtros = carregar_catalogo_filtros().unwrap_or_default();
    let filtro_comercial = catalogo_filtros
        .iter()
        .find(|modelo| modelo.id == configuracao_filtros.modelo_id);
    for indice in 0..configuracao_filtros.quantidade {
        let numero = indice + 1;
        let por_trem = configuracao_filtros.distribuicao == DistribuicaoUtilidade::PorTrem;
        for (ativa, sufixo, tipo, nome_estagio) in [
            (configuracao_filtros.pre_coalescente, "PRE", "filtro_pre", "Pré-filtro coalescente"),
            (configuracao_filtros.pos_particulas, "POS", "filtro_pos", "Filtro final de partículas"),
            (configuracao_filtros.carvao_ativado, "CAR", "filtro_carvao", "Filtro de carvão ativado"),
        ] {
            if !ativa {
                continue;
            }
            let id = if por_trem { format!("FLT-{sufixo}-T{numero:02}") } else { format!("FLT-{sufixo}-{numero:02}") };
            let existente = existentes.iter().find(|vaso| vaso.id == id);
            let dimensoes = filtro_comercial.map(|modelo| &modelo.dimensoes_m);
            let nome_modelo = filtro_comercial
                .map(|modelo| format!("{} {}", modelo.fabricante, modelo.modelo))
                .unwrap_or_else(|| "Filtro personalizado".to_string());
            vasos.push(VasoLayout {
                id,
                nome: format!("{nome_estagio} {nome_modelo}"),
                tipo: tipo.to_string(),
                diametro_m: existente.map(|vaso| vaso.diametro_m).unwrap_or(0.20),
                altura_m: existente.map(|vaso| vaso.altura_m).or(dimensoes.map(|dim| dim.altura)).unwrap_or(0.60),
                volume_m3: None,
                comprimento_m: existente.and_then(|vaso| vaso.comprimento_m).or(dimensoes.map(|dim| dim.comprimento)).or(Some(0.20)),
                largura_m: existente.and_then(|vaso| vaso.largura_m).or(dimensoes.map(|dim| dim.largura)).or(Some(0.20)),
                trem: por_trem.then_some(numero),
                posicao: existente.and_then(|vaso| vaso.posicao.clone()),
            });
        }
    }
    vasos
}

pub fn vasos_padrao() -> Vec<VasoLayout> {
    vasos_configurados(&UtilidadesFrota::default(), &[])
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutFrota {
    pub afastamento_m: f64,
    pub corredor_m: f64,
    #[serde(default)]
    pub posicoes: Vec<PosicaoLayout>,
    #[serde(default = "vasos_padrao")]
    pub vasos: Vec<VasoLayout>,
}

impl Default for LayoutFrota {
    fn default() -> Self {
        Self {
            afastamento_m: 0.8,
            corredor_m: 1.5,
            posicoes: Vec::new(),
            vasos: vasos_padrao(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComposicaoFrota {
    #[serde(default)]
    pub id: String,
    pub nome: String,
    pub unidades: Vec<UnidadeFrota>,
    #[serde(flatten)]
    pub requisitos: RequisitosHeader,
    #[serde(default)]
    pub utilidades: UtilidadesFrota,
    #[serde(default)]
    pub layout: LayoutFrota,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComposicaoValidada {
    pub composicao: ComposicaoFrota,
    pub modelos: Vec<ModeloComercial>,
    pub setpoints_bar: Vec<f64>,
    pub em_servico: Vec<bool>,
    pub posicoes_layout: Vec<PosicaoLayout>,
    pub total_unidades: usize,
    pub dimensionamento: DimensionamentoFrota,
    pub validacao: ResultadoCompatibilidade,
}

fn dimensoes_orientadas(modelo: &ModeloComercial, rotacao_graus: f64) -> (f64, f64) {
    let rotacao = rotacao_graus.rem_euclid(360.0);
    if (rotacao - 90.0).abs() < 1e-6 || (rotacao - 270.0).abs() < 1e-6 {
        (modelo.dimensoes_m.largura, modelo.dimensoes_m.comprimento)
    } else {
        (modelo.dimensoes_m.comprimento, modelo.dimensoes_m.largura)
    }
}

pub fn layout_automatico(
    modelos: &[ModeloComercial],
    layout: &LayoutFrota,
) -> Vec<PosicaoLayout> {
    let afastamento = layout.afastamento_m.max(0.0);
    let mut posicoes = Vec::with_capacity(modelos.len());
    let mut y = afastamento;
    for linha in modelos.chunks(4) {
        let mut x = afastamento;
        let mut largura_maxima: f64 = 0.0;
        for modelo in linha {
            posicoes.push(PosicaoLayout {
                x_m: x,
                y_m: y,
                rotacao_graus: 0.0,
            });
            x += modelo.dimensoes_m.comprimento + 2.0 * afastamento;
            largura_maxima = largura_maxima.max(modelo.dimensoes_m.largura);
        }
        y += largura_maxima + 2.0 * afastamento + layout.corredor_m.max(0.0);
    }
    posicoes
}

pub fn posicoes_vasos(
    modelos: &[ModeloComercial],
    layout: &LayoutFrota,
    posicoes_maquinas: &[PosicaoLayout],
) -> Vec<PosicaoLayout> {
    let afastamento = layout.afastamento_m.max(0.0);
    let mut y = modelos
        .iter()
        .zip(posicoes_maquinas.iter())
        .map(|(modelo, posicao)| {
            let (_, largura) = dimensoes_orientadas(modelo, posicao.rotacao_graus);
            posicao.y_m + largura
        })
        .fold(0.0_f64, f64::max)
        + layout.corredor_m.max(0.0)
        + afastamento;
    if modelos.is_empty() {
        y = afastamento;
    }
    let mut x = afastamento;
    layout
        .vasos
        .iter()
        .map(|vaso| {
            let automatica = PosicaoLayout {
                x_m: x,
                y_m: y,
                rotacao_graus: 0.0,
            };
            x += dimensoes_vaso_layout(vaso).0.max(0.0) + 2.0 * afastamento;
            vaso.posicao.clone().unwrap_or(automatica)
        })
        .collect()
}

pub fn validar_layout(
    modelos: &[ModeloComercial],
    layout: &LayoutFrota,
) -> Result<Vec<PosicaoLayout>, Vec<String>> {
    let mut erros = Vec::new();
    if !layout.afastamento_m.is_finite() || layout.afastamento_m < 0.0 {
        erros.push("O afastamento deve ser finito e não negativo.".to_string());
    }
    if !layout.corredor_m.is_finite() || layout.corredor_m < 0.0 {
        erros.push("O corredor deve ser finito e não negativo.".to_string());
    }
    if modelos.iter().any(|modelo| {
        modelo.dimensoes_m.comprimento <= 0.0
            || modelo.dimensoes_m.largura <= 0.0
            || modelo.dimensoes_m.altura <= 0.0
    }) {
        erros.push("Há modelos sem envelope dimensional documentado.".to_string());
    }
    let mut ids_vasos = HashSet::new();
    for vaso in &layout.vasos {
        if vaso.id.trim().is_empty() || !ids_vasos.insert(vaso.id.as_str()) {
            erros.push("Os vasos devem ter identificações únicas e não vazias.".to_string());
        }
        let (comprimento, largura) = dimensoes_vaso_layout(vaso);
        if !comprimento.is_finite()
            || !largura.is_finite()
            || !vaso.altura_m.is_finite()
            || comprimento <= 0.0
            || largura <= 0.0
            || vaso.altura_m <= 0.0
        {
            erros.push(format!("{}: comprimento, largura e altura devem ser positivos e finitos.", vaso.id));
        }
        if vaso.volume_m3.map(|volume| !volume.is_finite() || volume <= 0.0).unwrap_or(false) {
            erros.push(format!("{}: o volume informado deve ser positivo e finito.", vaso.id));
        }
    }

    let posicoes = if layout.posicoes.is_empty() {
        layout_automatico(modelos, layout)
    } else {
        layout.posicoes.clone()
    };
    if posicoes.len() != modelos.len() {
        erros.push(format!(
            "O layout tem {} posições para {} unidades; use o arranjo automático ou ajuste as posições.",
            posicoes.len(), modelos.len()
        ));
        return Err(erros);
    }

    let afastamento = layout.afastamento_m.max(0.0);
    let mut envelopes = Vec::with_capacity(modelos.len() + layout.vasos.len());
    for (indice, (modelo, posicao)) in modelos.iter().zip(posicoes.iter()).enumerate() {
        if !posicao.x_m.is_finite()
            || !posicao.y_m.is_finite()
            || posicao.x_m < 0.0
            || posicao.y_m < 0.0
        {
            erros.push(format!("Unidade {}: posição inválida; use coordenadas não negativas.", indice + 1));
        }
        if !posicao.rotacao_graus.is_finite()
            || posicao.rotacao_graus.rem_euclid(360.0) % 90.0 > 1e-6
        {
            erros.push(format!("Unidade {}: a rotação deve ser múltipla de 90°.", indice + 1));
        }
        let (comprimento, largura) = dimensoes_orientadas(modelo, posicao.rotacao_graus);
        envelopes.push((
            format!("unidades {}", indice + 1),
            [
                posicao.x_m - afastamento,
                posicao.y_m - afastamento,
                posicao.x_m + comprimento + afastamento,
                posicao.y_m + largura + afastamento,
            ],
        ));
    }
    let posicoes_vasos = posicoes_vasos(modelos, layout, &posicoes);
    for (vaso, posicao) in layout.vasos.iter().zip(posicoes_vasos.iter()) {
        if !posicao.x_m.is_finite()
            || !posicao.y_m.is_finite()
            || posicao.x_m < 0.0
            || posicao.y_m < 0.0
        {
            erros.push(format!("{}: posição inválida; use coordenadas não negativas.", vaso.id));
        }
        let (comprimento, largura) = dimensoes_vaso_layout(vaso);
        envelopes.push((
            format!("equipamento {}", vaso.id),
            [
                posicao.x_m - afastamento,
                posicao.y_m - afastamento,
                posicao.x_m + comprimento + afastamento,
                posicao.y_m + largura + afastamento,
            ],
        ));
    }
    for i in 0..envelopes.len() {
        for j in (i + 1)..envelopes.len() {
            let a = envelopes[i].1;
            let b = envelopes[j].1;
            let tolerancia = 1e-9;
            let sobrepoe = a[0] < b[2] - tolerancia
                && a[2] > b[0] + tolerancia
                && a[1] < b[3] - tolerancia
                && a[3] > b[1] + tolerancia;
            if sobrepoe {
                if envelopes[i].0.starts_with("unidades ") && envelopes[j].0.starts_with("unidades ") {
                    erros.push(format!(
                        "Colisão ou afastamento insuficiente entre as unidades {} e {}.",
                        envelopes[i].0.trim_start_matches("unidades "),
                        envelopes[j].0.trim_start_matches("unidades ")
                    ));
                } else {
                    erros.push(format!(
                        "Colisão ou afastamento insuficiente entre {} e {}.",
                        envelopes[i].0,
                        envelopes[j].0
                    ));
                }
            }
        }
    }
    if erros.is_empty() {
        Ok(posicoes)
    } else {
        Err(erros)
    }
}

pub fn limites_layout(
    modelos: &[ModeloComercial],
    layout: &LayoutFrota,
    posicoes: &[PosicaoLayout],
) -> (f64, f64) {
    let mut largura_total: f64 = 0.0;
    let mut altura_total: f64 = 0.0;
    for (modelo, posicao) in modelos.iter().zip(posicoes.iter()) {
        let (comprimento, largura) = dimensoes_orientadas(modelo, posicao.rotacao_graus);
        largura_total = largura_total.max(posicao.x_m + comprimento + layout.afastamento_m);
        altura_total = altura_total.max(posicao.y_m + largura + layout.afastamento_m);
    }
    for (vaso, posicao) in layout
        .vasos
        .iter()
        .zip(posicoes_vasos(modelos, layout, posicoes).iter())
    {
        let (comprimento, largura) = dimensoes_vaso_layout(vaso);
        largura_total = largura_total.max(posicao.x_m + comprimento + layout.afastamento_m);
        altura_total = altura_total.max(posicao.y_m + largura + layout.afastamento_m);
    }
    (largura_total, altura_total)
}

fn dxf_linha(dxf: &mut String, camada: &str, x0: f64, y0: f64, x1: f64, y1: f64) {
    dxf.push_str(&format!(
        "0\nLINE\n8\n{camada}\n10\n{x0:.4}\n20\n{y0:.4}\n11\n{x1:.4}\n21\n{y1:.4}\n"
    ));
}

fn dxf_retangulo(dxf: &mut String, camada: &str, x0: f64, y0: f64, x1: f64, y1: f64) {
    dxf.push_str(&format!(
        "0\nLWPOLYLINE\n8\n{camada}\n90\n4\n70\n1\n10\n{x0:.4}\n20\n{y0:.4}\n10\n{x1:.4}\n20\n{y0:.4}\n10\n{x1:.4}\n20\n{y1:.4}\n10\n{x0:.4}\n20\n{y1:.4}\n"
    ));
}

fn dxf_texto(dxf: &mut String, x: f64, y: f64, altura: f64, texto: &str) {
    dxf.push_str(&format!(
        "0\nTEXT\n8\nTEXTOS\n10\n{x:.4}\n20\n{y:.4}\n40\n{altura:.4}\n1\n{texto}\n"
    ));
}

pub fn exportar_layout_dxf(
    modelos: &[ModeloComercial],
    layout: &LayoutFrota,
) -> Result<String, String> {
    let posicoes = validar_layout(modelos, layout).map_err(|erros| erros.join(" "))?;
    let posicoes_vasos = posicoes_vasos(modelos, layout, &posicoes);
    let (largura_total, _) = limites_layout(modelos, layout, &posicoes);
    let y_ar = -layout.corredor_m / 2.0;
    let y_agua_entrada = y_ar - 0.35;
    let y_agua_retorno = y_ar - 0.70;
    let y_ar_seco = y_ar - 1.05;
    let secadora_comum = layout.vasos.iter().any(|vaso| {
        matches!(vaso.tipo.as_str(), "torre_psa" | "secadora_tambor" | "secadora_refrigeracao")
            && vaso.trem.is_none()
    });
    let vaso_comum = layout.vasos.iter().any(|vaso| {
        vaso.tipo == "vaso_pulmao" && vaso.trem.is_none()
    });
    let header_seco = secadora_comum || vaso_comum;
    let mut dxf = String::from("0\nSECTION\n2\nENTITIES\n");
    if secadora_comum {
        dxf_linha(&mut dxf, "HEADER", 0.0, y_ar, largura_total, y_ar);
        dxf_texto(&mut dxf, 0.0, y_ar + 0.20, 0.16, "HEADER COMUM DE AR UMIDO");
    }
    dxf_linha(&mut dxf, "AGUA_ALIMENTACAO", 0.0, y_agua_entrada, largura_total, y_agua_entrada);
    dxf_linha(&mut dxf, "AGUA_RETORNO", 0.0, y_agua_retorno, largura_total, y_agua_retorno);
    dxf_texto(&mut dxf, 0.0, y_agua_entrada - 0.20, 0.12, "AGUA DE RESFRIAMENTO - ALIMENTACAO");
    dxf_texto(&mut dxf, 0.0, y_agua_retorno - 0.20, 0.12, "AGUA DE RESFRIAMENTO - RETORNO");
    if header_seco {
        dxf_linha(&mut dxf, "AR_SECO", 0.0, y_ar_seco, largura_total, y_ar_seco);
        dxf_texto(&mut dxf, 0.0, y_ar_seco - 0.20, 0.12, "HEADER COMUM DE AR SECO");
    }

    for (indice, (modelo, posicao)) in modelos.iter().zip(posicoes.iter()).enumerate() {
        let (comprimento, largura) = dimensoes_orientadas(modelo, posicao.rotacao_graus);
        for (camada, afastamento) in [("MAQUINAS", 0.0), ("AFASTAMENTOS", layout.afastamento_m)] {
            let x0 = posicao.x_m - afastamento;
            let y0 = posicao.y_m - afastamento;
            let x1 = posicao.x_m + comprimento + afastamento;
            let y1 = posicao.y_m + largura + afastamento;
            dxf.push_str(&format!(
                "0\nLWPOLYLINE\n8\n{camada}\n90\n4\n70\n1\n10\n{x0:.4}\n20\n{y0:.4}\n10\n{x1:.4}\n20\n{y0:.4}\n10\n{x1:.4}\n20\n{y1:.4}\n10\n{x0:.4}\n20\n{y1:.4}\n"
            ));
        }
        let centro_x = posicao.x_m + comprimento / 2.0;
        let centro_y = posicao.y_m + largura / 2.0;
        dxf_texto(
            &mut dxf,
            centro_x,
            centro_y,
            0.12,
            &format!("{} {} — unidade {}", modelo.fabricante, modelo.modelo, indice + 1),
        );
        let secadoras_trem = layout
            .vasos
            .iter()
            .zip(posicoes_vasos.iter())
            .filter(|(vaso, _)| {
                matches!(vaso.tipo.as_str(), "torre_psa" | "secadora_tambor" | "secadora_refrigeracao")
                    && vaso.trem == Some(indice + 1)
            })
            .collect::<Vec<_>>();
        if secadoras_trem.is_empty() {
            dxf_linha(&mut dxf, "AR_COMPRIMIDO", centro_x, posicao.y_m, centro_x, y_ar);
        } else {
            for (secadora, posicao_secadora) in secadoras_trem {
                let (comprimento_secadora, _) = dimensoes_vaso_layout(secadora);
                dxf_linha(
                    &mut dxf,
                    "AR_COMPRIMIDO",
                    centro_x,
                    posicao.y_m,
                    posicao_secadora.x_m + comprimento_secadora / 2.0,
                    posicao_secadora.y_m,
                );
            }
        }
        dxf_linha(&mut dxf, "AGUA_ALIMENTACAO", centro_x - 0.12, posicao.y_m, centro_x - 0.12, y_agua_entrada);
        dxf_linha(&mut dxf, "AGUA_RETORNO", centro_x + 0.12, posicao.y_m, centro_x + 0.12, y_agua_retorno);
        let x0 = posicao.x_m + 0.15 * comprimento;
        let x1 = posicao.x_m + 0.45 * comprimento;
        let y0 = posicao.y_m + 0.15 * largura;
        let y1 = posicao.y_m + 0.45 * largura;
        dxf.push_str(&format!(
            "0\nLWPOLYLINE\n8\nLUBRIFICACAO\n90\n4\n70\n1\n10\n{x0:.4}\n20\n{y0:.4}\n10\n{x1:.4}\n20\n{y0:.4}\n10\n{x1:.4}\n20\n{y1:.4}\n10\n{x0:.4}\n20\n{y1:.4}\n"
        ));
    }

    for (vaso, posicao) in layout.vasos.iter().zip(posicoes_vasos.iter()) {
        let (comprimento_vaso, largura_vaso) = dimensoes_vaso_layout(vaso);
        let centro_x = posicao.x_m + comprimento_vaso / 2.0;
        let centro_y = posicao.y_m + largura_vaso / 2.0;
        if vaso.comprimento_m.is_some() || vaso.largura_m.is_some() {
            let camada = if vaso.tipo.starts_with("filtro_") { "FILTRAGEM" } else { "SECAGEM" };
            dxf_retangulo(&mut dxf, camada, posicao.x_m, posicao.y_m, posicao.x_m + comprimento_vaso, posicao.y_m + largura_vaso);
            dxf_retangulo(
                &mut dxf,
                "AFASTAMENTOS",
                posicao.x_m - layout.afastamento_m,
                posicao.y_m - layout.afastamento_m,
                posicao.x_m + comprimento_vaso + layout.afastamento_m,
                posicao.y_m + largura_vaso + layout.afastamento_m,
            );
        } else {
            dxf.push_str(&format!(
                "0\nCIRCLE\n8\nVASOS\n10\n{centro_x:.4}\n20\n{centro_y:.4}\n40\n{:.4}\n",
                vaso.diametro_m / 2.0
            ));
            dxf.push_str(&format!(
                "0\nCIRCLE\n8\nAFASTAMENTOS\n10\n{centro_x:.4}\n20\n{centro_y:.4}\n40\n{:.4}\n",
                vaso.diametro_m / 2.0 + layout.afastamento_m
            ));
        }
        let dimensoes_texto = if vaso.comprimento_m.is_some() || vaso.largura_m.is_some() {
            format!("C {:.2} m × L {:.2} m × H {:.2} m", comprimento_vaso, largura_vaso, vaso.altura_m)
        } else {
            format!("D {:.2} m × H {:.2} m", vaso.diametro_m, vaso.altura_m)
        };
        dxf_texto(
            &mut dxf,
            centro_x,
            posicao.y_m + largura_vaso + 0.15,
            0.12,
            &format!("{} — {} — {}", vaso.id, vaso.nome, dimensoes_texto),
        );
        match vaso.tipo.as_str() {
            "torre_psa" | "secadora_tambor" | "secadora_refrigeracao" => {
                if vaso.trem.is_none() {
                    dxf_linha(&mut dxf, "AR_COMPRIMIDO", centro_x, posicao.y_m, centro_x, y_ar);
                    dxf_linha(&mut dxf, "AR_SECO", centro_x, posicao.y_m, centro_x, y_ar_seco);
                } else if let Some(receptor) = layout
                    .vasos
                    .iter()
                    .zip(posicoes_vasos.iter())
                    .find(|(receptor, _)| receptor.tipo == "vaso_pulmao" && receptor.trem == vaso.trem)
                {
                    dxf_linha(
                        &mut dxf,
                        "AR_SECO",
                        centro_x,
                        posicao.y_m,
                        receptor.1.x_m + dimensoes_vaso_layout(receptor.0).0 / 2.0,
                        receptor.1.y_m,
                    );
                } else {
                    dxf_linha(&mut dxf, "AR_SECO", centro_x, posicao.y_m, centro_x, y_ar_seco);
                }
            }
            "vaso_pulmao" => {
                let alimentado_diretamente = vaso.trem.is_some()
                    && layout.vasos.iter().any(|secadora| {
                        matches!(secadora.tipo.as_str(), "torre_psa" | "secadora_tambor" | "secadora_refrigeracao")
                            && secadora.trem == vaso.trem
                    });
                if !alimentado_diretamente {
                    dxf_linha(&mut dxf, "AR_SECO", centro_x, posicao.y_m, centro_x, y_ar_seco);
                }
            }
            "filtro_pre" => {
                dxf_linha(&mut dxf, "AR_COMPRIMIDO", centro_x, posicao.y_m, centro_x, y_ar);
            }
            "filtro_pos" | "filtro_carvao" => {
                dxf_linha(&mut dxf, "AR_SECO", centro_x, posicao.y_m, centro_x, y_ar_seco);
            }
            _ => {
                dxf_linha(&mut dxf, "AR_COMPRIMIDO", centro_x, posicao.y_m, centro_x, y_ar);
            }
        }
    }
    dxf.push_str("0\nENDSEC\n0\nEOF\n");
    Ok(dxf)
}

pub fn validar_composicao(
    composicao: &ComposicaoFrota,
) -> Result<ComposicaoValidada, String> {
    let catalogo = carregar_catalogo()?;
    let catalogo_secadoras = carregar_catalogo_secadoras()?;
    let catalogo_filtros = carregar_catalogo_filtros()?;
    let mut composicao = composicao.clone();
    let secadora_comercial = if composicao.utilidades.secadoras.modelo_id == "personalizada" {
        None
    } else {
        let modelo = catalogo_secadoras
            .iter()
            .find(|modelo| modelo.id == composicao.utilidades.secadoras.modelo_id)
            .ok_or_else(|| format!("Secadora não catalogada: {}", composicao.utilidades.secadoras.modelo_id))?;
        composicao.utilidades.secadoras.tecnologia = modelo.tecnologia;
        composicao.utilidades.secadoras.capacidade_unitaria_m3_min = modelo.capacidade_m3_min;
        composicao.utilidades.secadoras.ponto_orvalho_c = Some(modelo.ponto_orvalho_c);
        Some(modelo)
    };
    composicao.layout.vasos = vasos_configurados(
        &composicao.utilidades,
        &composicao.layout.vasos,
    );
    let mut erros = Vec::new();
    let mut avisos = Vec::new();
    let mut ids = HashSet::new();
    let mut modelos = Vec::new();
    let mut modelos_em_servico = Vec::new();
    let mut setpoints_bar = Vec::new();
    let mut em_servico = Vec::new();

    if composicao.nome.trim().is_empty() {
        erros.push("Informe um nome para a composição da frota.".to_string());
    }
    if composicao.unidades.is_empty() {
        erros.push("Inclua pelo menos um grupo de compressores.".to_string());
    }

    let total_unidades = composicao.unidades.iter().map(|unidade| unidade.quantidade).sum::<usize>();
    if total_unidades > 16 {
        erros.push("A composição deve ter no máximo 16 unidades.".to_string());
    }

    for unidade in &composicao.unidades {
        if unidade.quantidade == 0 {
            erros.push(format!("{}: a quantidade deve ser maior que zero.", unidade.modelo_id));
            continue;
        }
        let quantidade_em_servico = unidade.em_servico.unwrap_or(unidade.quantidade);
        if quantidade_em_servico > unidade.quantidade {
            erros.push(format!(
                "{}: unidades em serviço ({quantidade_em_servico}) excedem a quantidade instalada ({}).",
                unidade.modelo_id, unidade.quantidade
            ));
        }
        if !ids.insert(unidade.modelo_id.as_str()) {
            erros.push(format!(
                "{}: modelo repetido; edite a quantidade na mesma linha.",
                unidade.modelo_id
            ));
            continue;
        }
        let modelo = catalogo
            .iter()
            .find(|modelo| modelo.id == unidade.modelo_id)
            .ok_or_else(|| format!("Modelo não catalogado: {}", unidade.modelo_id))?;
        if !unidade.setpoint_bar.is_finite()
            || unidade.setpoint_bar < modelo.pressao_min_bar
            || unidade.setpoint_bar > modelo.pressao_max_bar
        {
            erros.push(format!(
                "{} {}: setpoint fora da faixa documentada ({:.2}--{:.2} bar).",
                modelo.fabricante, modelo.modelo, modelo.pressao_min_bar, modelo.pressao_max_bar
            ));
        }
        if (unidade.setpoint_bar - composicao.requisitos.setpoint_bar).abs() > 0.2 {
            avisos.push(format!(
                "{} {}: setpoint do grupo difere do header em mais de 0,2 bar; revisar cascata e anti-ciclagem.",
                modelo.fabricante, modelo.modelo
            ));
        }
        for indice in 0..unidade.quantidade {
            let ativa = indice < quantidade_em_servico;
            modelos.push(modelo.clone());
            setpoints_bar.push(unidade.setpoint_bar);
            em_servico.push(ativa);
            if ativa {
                modelos_em_servico.push(modelo.clone());
            }
        }
    }

    let total_em_servico = em_servico.iter().filter(|ativa| **ativa).count();
    let fad_em_servico = modelos_em_servico
        .iter()
        .map(|modelo| modelo.fad_max_m3_min)
        .sum::<f64>();
    let requisitos = &composicao.requisitos;
    let demanda = requisitos
        .demanda_pico_m3_min
        .map(|pico| pico.max(requisitos.demanda_m3_min))
        .unwrap_or(requisitos.demanda_m3_min);
    let purga_percentual = if composicao.utilidades.secadoras.tecnologia == TecnologiaSecagem::Psa {
        composicao.utilidades.secadoras.purga_percentual
    } else {
        0.0
    };
    if !purga_percentual.is_finite() || !(0.0..95.0).contains(&purga_percentual) {
        erros.push("A purga da secadora PSA deve ser finita e ficar entre 0 e 95%.".to_string());
    }
    let parametros_validos = requisitos.perdas_rede_percent.is_finite()
        && (0.0..95.0).contains(&requisitos.perdas_rede_percent)
        && requisitos.margem_capacidade_percent.is_finite()
        && (0.0..=200.0).contains(&requisitos.margem_capacidade_percent)
        && purga_percentual.is_finite()
        && (0.0..95.0).contains(&purga_percentual);
    let demanda_tratamento = if parametros_validos {
        demanda * (1.0 + requisitos.margem_capacidade_percent / 100.0)
            / (1.0 - requisitos.perdas_rede_percent / 100.0)
    } else {
        demanda
    };
    let demanda_projeto = if parametros_validos {
        demanda_tratamento / (1.0 - purga_percentual / 100.0)
    } else {
        demanda_tratamento
    };
    let compressores_atendem = demanda_projeto.is_finite()
        && demanda_projeto > 0.0
        && total_em_servico > 0
        && fad_em_servico + 1e-9 >= demanda_projeto;
    if !compressores_atendem {
        erros.push(format!(
            "A filosofia {total_em_servico} de {total_unidades} disponibiliza {fad_em_servico:.2} m³/min em serviço, abaixo da demanda de projeto de {demanda_projeto:.2} m³/min (rede {demanda:.2} m³/min, perdas, margem e purga)."
        ));
    }

    let mut capacidades = modelos
        .iter()
        .map(|modelo| modelo.fad_max_m3_min)
        .collect::<Vec<_>>();
    capacidades.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));
    let mut capacidade_acumulada = 0.0;
    let mut minimo_em_servico = None;
    for (indice, capacidade) in capacidades.iter().enumerate() {
        capacidade_acumulada += capacidade;
        if demanda_projeto.is_finite() && demanda_projeto > 0.0 && capacidade_acumulada + 1e-9 >= demanda_projeto {
            minimo_em_servico = Some(indice + 1);
            break;
        }
    }
    let reserva = total_unidades.saturating_sub(total_em_servico);
    let minimo_instalados = minimo_em_servico.map(|minimo| minimo + reserva);

    let secadoras = &composicao.utilidades.secadoras;
    if let Some(modelo) = secadora_comercial {
        if requisitos.setpoint_bar > modelo.pressao_max_bar {
            erros.push(format!(
                "{} {}: setpoint de {:.2} bar excede a pressão máxima documentada de {:.2} bar.",
                modelo.fabricante, modelo.modelo, requisitos.setpoint_bar, modelo.pressao_max_bar
            ));
        }
        if modelo.ponto_orvalho_c > requisitos.ponto_orvalho_requerido_c + 1e-9 {
            erros.push(format!(
                "{} {} atinge PDP de {:.1} °C, acima do requisito de {:.1} °C.",
                modelo.fabricante, modelo.modelo, modelo.ponto_orvalho_c, requisitos.ponto_orvalho_requerido_c
            ));
        }
    } else {
        match secadoras.ponto_orvalho_c {
            None => erros.push("Informe o ponto de orvalho da secadora personalizada.".to_string()),
            Some(pdp) if !pdp.is_finite() => erros.push("O ponto de orvalho da secadora deve ser finito.".to_string()),
            Some(pdp) if pdp > requisitos.ponto_orvalho_requerido_c + 1e-9 => erros.push(format!(
                "A secadora personalizada atinge PDP de {pdp:.1} °C, acima do requisito de {:.1} °C.",
                requisitos.ponto_orvalho_requerido_c
            )),
            _ => {}
        }
    }
    if secadoras.tecnologia == TecnologiaSecagem::TamborRotativo
        && modelos.iter().any(|modelo| modelo.qualidade_ar != "ISO 8573-1 Classe 0")
    {
        erros.push("A secadora de tambor rotativo por calor da compressão exige compressores isentos de óleo compatíveis; confirmar a combinação com os OEMs.".to_string());
    }
    if secadoras.tecnologia != TecnologiaSecagem::Psa && secadoras.purga_percentual > 0.0 {
        avisos.push("A purga informada é usada somente na tecnologia PSA; o modelo selecionado foi calculado sem purga de regeneração.".to_string());
    }
    let capacidade_secagem = secadoras.quantidade as f64 * secadoras.capacidade_unitaria_m3_min;
    let capacidade_secadora_valida = secadoras.capacidade_unitaria_m3_min.is_finite()
        && secadoras.capacidade_unitaria_m3_min > 0.0;
    if secadoras.quantidade == 0 || secadoras.quantidade > 16 {
        erros.push("A quantidade de secadoras deve estar entre 1 e 16.".to_string());
    }
    if !capacidade_secadora_valida {
        erros.push("A capacidade unitária das secadoras deve ser positiva e finita.".to_string());
    }
    let secagem_atende = match secadoras.distribuicao {
        DistribuicaoUtilidade::Comum => {
            let atende = capacidade_secadora_valida && capacidade_secagem + 1e-9 >= demanda_tratamento;
            if !atende {
                erros.push(format!(
                    "A secagem comum disponibiliza {capacidade_secagem:.2} m³/min, abaixo da demanda de tratamento de {demanda_tratamento:.2} m³/min."
                ));
            } else if capacidade_secagem + 1e-9 < fad_em_servico {
                avisos.push("A secagem comum atende à demanda, mas não à FAD máxima das unidades em serviço; confirmar a condição de projeto e a purga.".to_string());
            }
            atende
        }
        DistribuicaoUtilidade::PorTrem => {
            if secadoras.quantidade != total_unidades {
                erros.push(format!(
                    "Na distribuição por trem são necessárias {total_unidades} secadoras, uma por compressor instalado; foram informadas {}.",
                    secadoras.quantidade
                ));
            }
            let atende = capacidade_secadora_valida
                && secadoras.quantidade == total_unidades
                && modelos.iter().all(|modelo| {
                    secadoras.capacidade_unitaria_m3_min + 1e-9 >= modelo.fad_max_m3_min
                });
            if capacidade_secadora_valida && !atende && secadoras.quantidade == total_unidades {
                erros.push("Na distribuição por trem, cada secadora deve atender à FAD máxima do respectivo compressor.".to_string());
            }
            atende
        }
    };

    let filtros = &composicao.utilidades.filtros;
    let filtro_comercial = catalogo_filtros
        .iter()
        .find(|modelo| modelo.id == filtros.modelo_id)
        .ok_or_else(|| format!("Filtro não catalogado: {}", filtros.modelo_id))?;
    if filtros.quantidade == 0 || filtros.quantidade > 16 {
        erros.push("A quantidade de linhas de filtragem deve estar entre 1 e 16.".to_string());
    }
    if requisitos.setpoint_bar > filtro_comercial.pressao_max_bar {
        erros.push(format!(
            "{} {}: setpoint acima da pressão máxima de {:.1} bar.",
            filtro_comercial.fabricante, filtro_comercial.modelo, filtro_comercial.pressao_max_bar
        ));
    }
    let fator_filtro = fator_correcao_filtro(requisitos.setpoint_bar);
    if fator_filtro.is_none() {
        erros.push("A correção documentada do filtro cobre somente pressões de 1 a 16 bar(g).".to_string());
    }
    let capacidade_filtro_unitario = filtro_comercial.capacidade_m3_min * fator_filtro.unwrap_or(0.0);
    let capacidade_filtragem = filtros.quantidade as f64 * capacidade_filtro_unitario;
    let filtragem_atende = match filtros.distribuicao {
        DistribuicaoUtilidade::Comum => {
            let atende = capacidade_filtragem + 1e-9 >= demanda_tratamento;
            if !atende {
                erros.push(format!(
                    "A filtragem comum disponibiliza {capacidade_filtragem:.2} m³/min na pressão do projeto, abaixo da demanda de tratamento de {demanda_tratamento:.2} m³/min."
                ));
            }
            atende
        }
        DistribuicaoUtilidade::PorTrem => {
            if filtros.quantidade != total_unidades {
                erros.push(format!(
                    "Na distribuição por trem são necessárias {total_unidades} linhas de filtragem; foram informadas {}.",
                    filtros.quantidade
                ));
            }
            let atende = filtros.quantidade == total_unidades
                && modelos.iter().all(|modelo| capacidade_filtro_unitario + 1e-9 >= modelo.fad_max_m3_min);
            if filtros.quantidade == total_unidades && !atende {
                erros.push("Cada linha de filtragem por trem deve atender à FAD máxima do compressor correspondente na pressão do projeto.".to_string());
            }
            atende
        }
    };
    if !filtros.pre_coalescente && modelos.iter().any(|modelo| modelo.qualidade_ar != "ISO 8573-1 Classe 0") {
        erros.push("Compressores com injeção de óleo exigem pré-filtragem coalescente antes da secagem; definir também dreno e tratamento de condensado.".to_string());
    }
    if requisitos.qualidade_requerida == "ISO 8573-1 Classe 0" && !filtros.carvao_ativado {
        avisos.push("Para Classe 0 no ponto de uso, a necessidade de carvão ativado e a cadeia completa de filtros deve ser especificada com o OEM; compressor isento de óleo, sozinho, não certifica o ar da rede.".to_string());
    }

    let vasos = &composicao.utilidades.vasos_pulmao;
    if vasos.quantidade == 0 || vasos.quantidade > 16 {
        erros.push("A quantidade de vasos pulmão deve estar entre 1 e 16.".to_string());
    }
    if !vasos.volume_unitario_m3.is_finite() || vasos.volume_unitario_m3 <= 0.0 {
        erros.push("O volume unitário dos vasos pulmão deve ser positivo e finito.".to_string());
    }
    if vasos.distribuicao == DistribuicaoUtilidade::PorTrem && vasos.quantidade != total_unidades {
        erros.push(format!(
            "Na distribuição por trem são necessários {total_unidades} vasos pulmão, um por compressor instalado; foram informados {}.",
            vasos.quantidade
        ));
    }
    let volume_pulmao_total = vasos.quantidade as f64 * vasos.volume_unitario_m3;
    let volume_pulmao_recomendado = if requisitos.autonomia_reserva_s > 0.0
        && requisitos.pressao_minima_rede_bar < requisitos.setpoint_bar
    {
        let delta_pressao = requisitos.setpoint_bar - requisitos.pressao_minima_rede_bar;
        let volume = demanda * requisitos.autonomia_reserva_s / 60.0 * 1.01325 / delta_pressao;
        if volume_pulmao_total + 1e-9 < volume {
            erros.push(format!(
                "O volume pulmão total de {volume_pulmao_total:.2} m³ é insuficiente para {:.0} s de reserva entre {:.2} e {:.2} bar; estimativa isotérmica: {volume:.2} m³, sem margem adicional.",
                requisitos.autonomia_reserva_s, requisitos.setpoint_bar, requisitos.pressao_minima_rede_bar
            ));
        }
        Some(volume)
    } else {
        None
    };

    let mut requisitos_compressores = composicao.requisitos.clone();
    requisitos_compressores.demanda_m3_min = demanda_projeto;
    requisitos_compressores.demanda_pico_m3_min = None;
    let mut validacao = validar_header(&modelos, &requisitos_compressores);
    validacao.erros.splice(0..0, erros);
    validacao.avisos.splice(0..0, avisos);
    let posicoes_layout = match validar_layout(&modelos, &composicao.layout) {
        Ok(posicoes) => posicoes,
        Err(erros_layout) => {
            validacao.erros.extend(erros_layout);
            layout_automatico(&modelos, &composicao.layout)
        }
    };
    validacao.compativel = validacao.erros.is_empty();
    let dimensionamento = DimensionamentoFrota {
        demanda_m3_min: demanda,
        demanda_rede_m3_min: demanda,
        demanda_projeto_m3_min: demanda_projeto,
        purga_secagem_percentual: purga_percentual,
        ponto_orvalho_requerido_c: requisitos.ponto_orvalho_requerido_c,
        tecnologia_secagem: secadoras.tecnologia,
        secadora_modelo: secadora_comercial
            .map(|modelo| format!("{} {}", modelo.fabricante, modelo.modelo))
            .unwrap_or_else(|| "Personalizada".to_string()),
        ponto_orvalho_secadora_c: secadoras.ponto_orvalho_c,
        unidades_instaladas: total_unidades,
        unidades_em_servico: total_em_servico,
        unidades_reserva: reserva,
        filosofia_operacao: format!("{total_em_servico} de {total_unidades}"),
        fad_instalada_m3_min: modelos.iter().map(|modelo| modelo.fad_max_m3_min).sum(),
        fad_em_servico_m3_min: fad_em_servico,
        minimo_unidades_em_servico: minimo_em_servico,
        minimo_unidades_instaladas: minimo_instalados,
        compressores_atendem_demanda: compressores_atendem,
        secadoras_instaladas: secadoras.quantidade,
        capacidade_secagem_total_m3_min: capacidade_secagem,
        secagem_atende_demanda: secagem_atende,
        filtros_instalados: filtros.quantidade
            * (usize::from(filtros.pre_coalescente)
                + usize::from(filtros.pos_particulas)
                + usize::from(filtros.carvao_ativado)),
        filtro_modelo: format!("{} {}", filtro_comercial.fabricante, filtro_comercial.modelo),
        capacidade_filtragem_total_m3_min: capacidade_filtragem,
        filtragem_atende_demanda: filtragem_atende,
        distribuicao_filtros: filtros.distribuicao,
        vasos_pulmao_instalados: vasos.quantidade,
        volume_pulmao_total_m3: volume_pulmao_total,
        volume_pulmao_recomendado_m3: volume_pulmao_recomendado,
        distribuicao_secadoras: secadoras.distribuicao,
        distribuicao_vasos: vasos.distribuicao,
        atende_demanda: compressores_atendem
            && secagem_atende
            && filtragem_atende
            && volume_pulmao_recomendado.is_none_or(|volume| volume_pulmao_total + 1e-9 >= volume),
    };

    Ok(ComposicaoValidada {
        composicao,
        modelos,
        setpoints_bar,
        em_servico,
        posicoes_layout,
        total_unidades,
        dimensionamento,
        validacao,
    })
}

pub fn configurar_frota_composicao(
    frota: &mut [MaquinaFrota],
    modelos: &[ModeloComercial],
    setpoints_bar: &[f64],
    em_servico: &[bool],
) -> Result<(), String> {
    if frota.len() != setpoints_bar.len() || frota.len() != em_servico.len() {
        return Err("A frota, os setpoints e os estados operacionais devem ter o mesmo número de unidades.".to_string());
    }
    configurar_frota_comercial(frota, modelos)?;
    let total_em_servico = em_servico.iter().filter(|ativa| **ativa).count() as u32;
    for ((maquina, setpoint), ativa) in frota
        .iter_mut()
        .zip(setpoints_bar.iter())
        .zip(em_servico.iter())
    {
        maquina.params.pi_total = setpoint * 1e5 / maquina.params.p_amb;
        maquina.params.n_compressores = total_em_servico.max(1);
        maquina.em_servico = *ativa;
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
    fn catalogo_cobre_pequenas_e_grandes_vazoes_com_fontes() {
        let catalogo = carregar_catalogo().unwrap();
        assert_eq!(catalogo.len(), 22);
        assert!(catalogo.iter().all(|modelo| modelo.fonte_url.starts_with("https://")));
        assert!(catalogo.iter().all(|modelo| modelo.manual_url.as_deref().is_some_and(|url| url.starts_with("https://"))));
        assert!(catalogo.iter().any(|modelo| modelo.fad_max_m3_min <= 0.25));
        assert!(catalogo.iter().any(|modelo| modelo.fad_max_m3_min >= 50.0));
        let secadoras = carregar_catalogo_secadoras().unwrap();
        for tecnologia in [TecnologiaSecagem::Psa, TecnologiaSecagem::TamborRotativo, TecnologiaSecagem::Refrigeracao] {
            assert!(secadoras.iter().any(|modelo| modelo.tecnologia == tecnologia));
        }
        assert!(carregar_catalogo_filtros().unwrap().iter().all(|filtro| filtro.fonte_url.starts_with("https://")));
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

    fn composicao_duas_mais_uma() -> ComposicaoFrota {
        ComposicaoFrota {
            id: "frota-teste".to_string(),
            nome: "Frota 2+1".to_string(),
            unidades: vec![
                UnidadeFrota {
                    modelo_id: "atlas_zt75_vsd_10_4".to_string(),
                    quantidade: 2,
                    em_servico: Some(2),
                    setpoint_bar: 8.4,
                },
                UnidadeFrota {
                    modelo_id: "gardner_ultima_u75".to_string(),
                    quantidade: 1,
                    em_servico: Some(0),
                    setpoint_bar: 8.6,
                },
            ],
            requisitos: RequisitosHeader {
                demanda_m3_min: 20.0,
                ..RequisitosHeader::default()
            },
            utilidades: UtilidadesFrota::default(),
            layout: LayoutFrota::default(),
        }
    }

    #[test]
    fn composicao_expande_quantidades_e_aplica_setpoints() {
        let validada = validar_composicao(&composicao_duas_mais_uma()).unwrap();
        assert!(validada.validacao.compativel);
        assert_eq!(validada.total_unidades, 3);
        assert_eq!(validada.modelos.len(), 3);
        assert!((validada.validacao.fad_total_m3_min - 35.9).abs() < 1e-9);

        let mut frota = criar_frota_padrao_offshore(validada.total_unidades);
        configurar_frota_composicao(
            &mut frota,
            &validada.modelos,
            &validada.setpoints_bar,
            &validada.em_servico,
        )
        .unwrap();
        assert_eq!(frota.len(), 3);
        assert_eq!(frota[0].params.fad_m3_min, 12.0);
        assert_eq!(frota[1].params.fad_m3_min, 12.0);
        assert_eq!(frota[2].params.fad_m3_min, 11.9);
        for maquina in &frota[..2] {
            assert!((maquina.params.pi_total - 8.4 * 1e5 / maquina.params.p_amb).abs() < 1e-9);
        }
        assert!((frota[2].params.pi_total - 8.6 * 1e5 / frota[2].params.p_amb).abs() < 1e-9);
    }

    #[test]
    fn filosofia_dois_de_tres_usa_somente_fad_em_servico() {
        let validada = validar_composicao(&composicao_duas_mais_uma()).unwrap();
        let dimensionamento = &validada.dimensionamento;
        assert!(validada.validacao.compativel);
        assert_eq!(dimensionamento.filosofia_operacao, "2 de 3");
        assert_eq!(dimensionamento.unidades_reserva, 1);
        assert_eq!(dimensionamento.fad_em_servico_m3_min, 24.0);
        assert_eq!(dimensionamento.fad_instalada_m3_min, 35.9);
        assert_eq!(dimensionamento.minimo_unidades_em_servico, Some(2));
        assert_eq!(dimensionamento.minimo_unidades_instaladas, Some(3));
        assert!(dimensionamento.atende_demanda);

        let mut uma_ativa = composicao_duas_mais_uma();
        uma_ativa.unidades[0].em_servico = Some(1);
        let invalida = validar_composicao(&uma_ativa).unwrap();
        assert!(!invalida.validacao.compativel);
        assert_eq!(invalida.dimensionamento.fad_em_servico_m3_min, 12.0);

        let mut todas_ativas = composicao_duas_mais_uma();
        todas_ativas.unidades[1].em_servico = Some(1);
        let validada = validar_composicao(&todas_ativas).unwrap();
        assert!(validada.validacao.compativel);
        assert_eq!(validada.dimensionamento.filosofia_operacao, "3 de 3");
        assert_eq!(validada.dimensionamento.fad_em_servico_m3_min, 35.9);
    }

    #[test]
    fn utilidades_comuns_somam_capacidade_e_volume() {
        let mut composicao = composicao_duas_mais_uma();
        composicao.utilidades.secadoras.quantidade = 2;
        composicao.utilidades.secadoras.capacidade_unitaria_m3_min = 10.0;
        composicao.utilidades.vasos_pulmao.quantidade = 2;
        composicao.utilidades.vasos_pulmao.volume_unitario_m3 = 3.0;
        let validada = validar_composicao(&composicao).unwrap();
        assert!(validada.validacao.compativel);
        assert_eq!(validada.dimensionamento.capacidade_secagem_total_m3_min, 20.0);
        assert_eq!(validada.dimensionamento.volume_pulmao_total_m3, 6.0);
        assert_eq!(validada.composicao.layout.vasos.len(), 8);
        assert!(validada.validacao.avisos.iter().any(|aviso| aviso.contains("FAD máxima")));
    }

    #[test]
    fn utilidades_por_trem_geram_tags_e_rotas_dedicadas() {
        let mut composicao = composicao_duas_mais_uma();
        composicao.utilidades.secadoras.distribuicao = DistribuicaoUtilidade::PorTrem;
        composicao.utilidades.secadoras.quantidade = 3;
        composicao.utilidades.secadoras.capacidade_unitaria_m3_min = 12.0;
        composicao.utilidades.vasos_pulmao.distribuicao = DistribuicaoUtilidade::PorTrem;
        composicao.utilidades.vasos_pulmao.quantidade = 3;
        composicao.utilidades.vasos_pulmao.volume_unitario_m3 = 1.5;
        let validada = validar_composicao(&composicao).unwrap();
        assert!(validada.validacao.compativel, "{:?}", validada.validacao.erros);
        assert_eq!(validada.composicao.layout.vasos.len(), 11);
        assert!(validada.composicao.layout.vasos.iter().any(|vaso| vaso.id == "PSA-T03-B"));
        assert!(validada.composicao.layout.vasos.iter().any(|vaso| vaso.id == "TK-AR-T03"));
        let dxf = exportar_layout_dxf(&validada.modelos, &validada.composicao.layout).unwrap();
        assert!(!dxf.contains("HEADER COMUM DE AR UMIDO"));
        assert!(!dxf.contains("HEADER COMUM DE AR SECO"));
        assert!(dxf.contains("AR_SECO"));
    }

    #[test]
    fn distribuicao_por_trem_exige_quantidade_e_capacidade_por_maquina() {
        let mut composicao = composicao_duas_mais_uma();
        composicao.utilidades.secadoras.distribuicao = DistribuicaoUtilidade::PorTrem;
        composicao.utilidades.secadoras.quantidade = 3;
        composicao.utilidades.secadoras.capacidade_unitaria_m3_min = 10.0;
        composicao.utilidades.vasos_pulmao.distribuicao = DistribuicaoUtilidade::PorTrem;
        composicao.utilidades.vasos_pulmao.quantidade = 2;
        let validada = validar_composicao(&composicao).unwrap();
        assert!(!validada.validacao.compativel);
        assert!(validada.validacao.erros.iter().any(|erro| erro.contains("cada secadora")));
        assert!(validada.validacao.erros.iter().any(|erro| erro.contains("3 vasos pulmão")));
    }

    #[test]
    fn composicao_rejeita_quantidade_duplicata_e_setpoint_invalido() {
        let mut composicao = composicao_duas_mais_uma();
        composicao.unidades[0].quantidade = 0;
        composicao.unidades[1].setpoint_bar = 12.0;
        composicao.unidades.push(composicao.unidades[1].clone());
        let validada = validar_composicao(&composicao).unwrap();
        assert!(!validada.validacao.compativel);
        assert!(validada.validacao.erros.iter().any(|erro| erro.contains("quantidade")));
        assert!(validada.validacao.erros.iter().any(|erro| erro.contains("modelo repetido")));
        assert!(validada.validacao.erros.iter().any(|erro| erro.contains("setpoint fora")));
    }

    #[test]
    fn layout_automatico_evita_colisao_e_exporta_dxf() {
        let validada = validar_composicao(&composicao_duas_mais_uma()).unwrap();
        assert_eq!(validada.posicoes_layout.len(), 3);
        let (largura, altura) = limites_layout(
            &validada.modelos,
            &validada.composicao.layout,
            &validada.posicoes_layout,
        );
        assert!((largura - 12.604).abs() < 1e-9);
        assert!(altura > 3.0);
        let dxf = exportar_layout_dxf(&validada.modelos, &validada.composicao.layout).unwrap();
        assert!(dxf.contains("MAQUINAS"));
        assert!(dxf.contains("AFASTAMENTOS"));
        assert!(dxf.contains("HEADER COMUM"));
        assert!(dxf.ends_with("0\nEOF\n"));
    }

    #[test]
    fn layout_detecta_colisao_de_envelopes() {
        let mut composicao = composicao_duas_mais_uma();
        composicao.layout.posicoes = vec![
            PosicaoLayout { x_m: 0.0, y_m: 0.0, rotacao_graus: 0.0 },
            PosicaoLayout { x_m: 0.5, y_m: 0.5, rotacao_graus: 0.0 },
            PosicaoLayout { x_m: 8.0, y_m: 0.0, rotacao_graus: 0.0 },
        ];
        let validada = validar_composicao(&composicao).unwrap();
        assert!(!validada.validacao.compativel);
        assert!(validada.validacao.erros.iter().any(|erro| erro.contains("unidades 1 e 2")));
    }

    #[test]
    fn layout_inclui_vasos_e_utilidades_no_dxf() {
        let validada = validar_composicao(&composicao_duas_mais_uma()).unwrap();
        assert!(validada.validacao.compativel);
        assert_eq!(validada.composicao.layout.vasos.len(), 5);
        let posicoes = posicoes_vasos(
            &validada.modelos,
            &validada.composicao.layout,
            &validada.posicoes_layout,
        );
        assert_eq!(posicoes.len(), 5);
        assert_eq!(validada.composicao.layout.vasos[0].volume_m3, Some(2.0));
        let dxf = exportar_layout_dxf(&validada.modelos, &validada.composicao.layout).unwrap();
        for camada in [
            "VASOS",
            "AR_COMPRIMIDO",
            "AR_SECO",
            "AGUA_ALIMENTACAO",
            "AGUA_RETORNO",
            "LUBRIFICACAO",
        ] {
            assert!(dxf.contains(camada), "camada ausente: {camada}");
        }
        assert!(dxf.contains("CIRCLE"));
        assert!(dxf.contains("TK-AR-01"));
    }

    #[test]
    fn layout_detecta_colisao_entre_vaso_e_compressor() {
        let mut composicao = composicao_duas_mais_uma();
        composicao.layout.vasos[0].posicao = Some(PosicaoLayout {
            x_m: 0.8,
            y_m: 0.8,
            rotacao_graus: 0.0,
        });
        let validada = validar_composicao(&composicao).unwrap();
        assert!(!validada.validacao.compativel);
        assert!(validada.validacao.erros.iter().any(|erro| erro.contains("equipamento TK-AR-01")));
    }

    #[test]
    fn purga_psa_entra_na_demanda_dos_compressores() {
        let mut composicao = composicao_duas_mais_uma();
        composicao.utilidades.secadoras.purga_percentual = 10.0;
        let validada = validar_composicao(&composicao).unwrap();
        assert!(validada.validacao.compativel, "{:?}", validada.validacao.erros);
        assert!((validada.dimensionamento.demanda_rede_m3_min - 20.0).abs() < 1e-9);
        assert!((validada.dimensionamento.demanda_projeto_m3_min - 20.0 / 0.9).abs() < 1e-9);
        assert_eq!(validada.dimensionamento.minimo_unidades_em_servico, Some(2));
    }

    #[test]
    fn refrigeracao_valida_ponto_de_orvalho_e_capacidade() {
        let mut composicao = composicao_duas_mais_uma();
        composicao.utilidades.secadoras.modelo_id = "atlas_fd_610_a".to_string();
        let invalida = validar_composicao(&composicao).unwrap();
        assert!(!invalida.validacao.compativel);
        assert!(invalida.validacao.erros.iter().any(|erro| erro.contains("PDP")));
        composicao.requisitos.ponto_orvalho_requerido_c = 3.0;
        let validada = validar_composicao(&composicao).unwrap();
        assert!(validada.validacao.compativel, "{:?}", validada.validacao.erros);
        assert_eq!(validada.dimensionamento.tecnologia_secagem, TecnologiaSecagem::Refrigeracao);
        assert_eq!(validada.composicao.layout.vasos.iter().filter(|vaso| vaso.tipo == "secadora_refrigeracao").count(), 1);
        assert!(!validada.composicao.layout.vasos.iter().any(|vaso| vaso.tipo == "torre_psa"));
    }

    #[test]
    fn tambor_rotativo_gera_pacote_unico_sem_purga() {
        let mut composicao = composicao_duas_mais_uma();
        composicao.requisitos.ponto_orvalho_requerido_c = -25.0;
        composicao.utilidades.secadoras.modelo_id = "atlas_md_1100_vsd_w".to_string();
        composicao.utilidades.secadoras.purga_percentual = 15.0;
        let validada = validar_composicao(&composicao).unwrap();
        assert!(validada.validacao.compativel, "{:?}", validada.validacao.erros);
        assert_eq!(validada.dimensionamento.demanda_projeto_m3_min, 20.0);
        assert_eq!(validada.composicao.layout.vasos.iter().filter(|vaso| vaso.tipo == "secadora_tambor").count(), 1);
        let dxf = exportar_layout_dxf(&validada.modelos, &validada.composicao.layout).unwrap();
        assert!(dxf.contains("SECAGEM"));
        assert!(dxf.contains("FILTRAGEM"));
    }

    #[test]
    fn filtragem_usa_fator_de_pressao_do_fabricante() {
        assert_eq!(fator_correcao_filtro(7.0), Some(1.0));
        assert_eq!(fator_correcao_filtro(8.0), Some(1.06));
        assert_eq!(fator_correcao_filtro(17.0), None);
        let mut composicao = composicao_duas_mais_uma();
        composicao.requisitos.setpoint_bar = 8.0;
        let validada = validar_composicao(&composicao).unwrap();
        assert!((validada.dimensionamento.capacidade_filtragem_total_m3_min - 34.98).abs() < 1e-9);
        assert!(validada.dimensionamento.filtragem_atende_demanda);
    }

    #[test]
    fn autonomia_define_volume_minimo_de_reserva() {
        let mut composicao = composicao_duas_mais_uma();
        composicao.requisitos.autonomia_reserva_s = 60.0;
        let invalida = validar_composicao(&composicao).unwrap();
        let recomendado = invalida.dimensionamento.volume_pulmao_recomendado_m3.unwrap();
        assert!((recomendado - 20.0 * 1.01325 / 1.6).abs() < 1e-9);
        assert!(!invalida.validacao.compativel);
        composicao.utilidades.vasos_pulmao.volume_unitario_m3 = recomendado + 0.5;
        let validada = validar_composicao(&composicao).unwrap();
        assert!(validada.validacao.compativel, "{:?}", validada.validacao.erros);
    }

    #[test]
    fn layout_antigo_sem_vasos_recebe_equipamentos_preliminares() {
        let json = r#"{
            "afastamento_m": 0.8,
            "corredor_m": 1.5,
            "posicoes": []
        }"#;
        let layout: LayoutFrota = serde_json::from_str(json).unwrap();
        assert_eq!(layout.vasos.len(), 5);
        assert_eq!(layout.vasos[0].id, "TK-AR-01");
    }
}
