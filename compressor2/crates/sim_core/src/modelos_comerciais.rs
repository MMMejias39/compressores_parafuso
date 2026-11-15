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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnidadeFrota {
    pub modelo_id: String,
    pub quantidade: usize,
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
    pub posicao: Option<PosicaoLayout>,
}

pub fn vasos_padrao() -> Vec<VasoLayout> {
    vec![
        VasoLayout {
            id: "TK-AR-01".to_string(),
            nome: "Vaso pulmão de ar".to_string(),
            tipo: "vaso_pulmao".to_string(),
            diametro_m: 1.20,
            altura_m: 2.40,
            volume_m3: Some(2.0),
            posicao: None,
        },
        VasoLayout {
            id: "PSA-A".to_string(),
            nome: "Torre de adsorção A".to_string(),
            tipo: "torre_psa".to_string(),
            diametro_m: 0.30,
            altura_m: 2.80,
            volume_m3: None,
            posicao: None,
        },
        VasoLayout {
            id: "PSA-B".to_string(),
            nome: "Torre de adsorção B".to_string(),
            tipo: "torre_psa".to_string(),
            diametro_m: 0.30,
            altura_m: 2.80,
            volume_m3: None,
            posicao: None,
        },
    ]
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
    pub layout: LayoutFrota,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComposicaoValidada {
    pub composicao: ComposicaoFrota,
    pub modelos: Vec<ModeloComercial>,
    pub setpoints_bar: Vec<f64>,
    pub posicoes_layout: Vec<PosicaoLayout>,
    pub total_unidades: usize,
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
            x += vaso.diametro_m.max(0.0) + 2.0 * afastamento;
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
        if !vaso.diametro_m.is_finite()
            || !vaso.altura_m.is_finite()
            || vaso.diametro_m <= 0.0
            || vaso.altura_m <= 0.0
        {
            erros.push(format!("{}: diâmetro e altura devem ser positivos e finitos.", vaso.id));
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
        envelopes.push((
            format!("vaso {}", vaso.id),
            [
                posicao.x_m - afastamento,
                posicao.y_m - afastamento,
                posicao.x_m + vaso.diametro_m + afastamento,
                posicao.y_m + vaso.diametro_m + afastamento,
            ],
        ));
    }
    for i in 0..envelopes.len() {
        for j in (i + 1)..envelopes.len() {
            let a = envelopes[i].1;
            let b = envelopes[j].1;
            let sobrepoe = a[0] < b[2] && a[2] > b[0] && a[1] < b[3] && a[3] > b[1];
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
        largura_total = largura_total.max(posicao.x_m + vaso.diametro_m + layout.afastamento_m);
        altura_total = altura_total.max(posicao.y_m + vaso.diametro_m + layout.afastamento_m);
    }
    (largura_total, altura_total)
}

fn dxf_linha(dxf: &mut String, camada: &str, x0: f64, y0: f64, x1: f64, y1: f64) {
    dxf.push_str(&format!(
        "0\nLINE\n8\n{camada}\n10\n{x0:.4}\n20\n{y0:.4}\n11\n{x1:.4}\n21\n{y1:.4}\n"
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
    let mut dxf = String::from("0\nSECTION\n2\nENTITIES\n");
    dxf_linha(&mut dxf, "HEADER", 0.0, y_ar, largura_total, y_ar);
    dxf_linha(&mut dxf, "AGUA_ALIMENTACAO", 0.0, y_agua_entrada, largura_total, y_agua_entrada);
    dxf_linha(&mut dxf, "AGUA_RETORNO", 0.0, y_agua_retorno, largura_total, y_agua_retorno);
    dxf_linha(&mut dxf, "AR_SECO", 0.0, y_ar_seco, largura_total, y_ar_seco);
    dxf_texto(&mut dxf, 0.0, y_ar + 0.20, 0.16, "HEADER COMUM DE AR UMIDO");
    dxf_texto(&mut dxf, 0.0, y_agua_entrada - 0.20, 0.12, "AGUA DE RESFRIAMENTO - ALIMENTACAO");
    dxf_texto(&mut dxf, 0.0, y_agua_retorno - 0.20, 0.12, "AGUA DE RESFRIAMENTO - RETORNO");
    dxf_texto(&mut dxf, 0.0, y_ar_seco - 0.20, 0.12, "AR SECO PARA O VASO PULMAO");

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
        dxf_linha(&mut dxf, "AR_COMPRIMIDO", centro_x, posicao.y_m, centro_x, y_ar);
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
        let centro_x = posicao.x_m + vaso.diametro_m / 2.0;
        let centro_y = posicao.y_m + vaso.diametro_m / 2.0;
        dxf.push_str(&format!(
            "0\nCIRCLE\n8\nVASOS\n10\n{centro_x:.4}\n20\n{centro_y:.4}\n40\n{:.4}\n",
            vaso.diametro_m / 2.0
        ));
        dxf.push_str(&format!(
            "0\nCIRCLE\n8\nAFASTAMENTOS\n10\n{centro_x:.4}\n20\n{centro_y:.4}\n40\n{:.4}\n",
            vaso.diametro_m / 2.0 + layout.afastamento_m
        ));
        dxf_texto(
            &mut dxf,
            centro_x,
            centro_y + vaso.diametro_m / 2.0 + 0.15,
            0.12,
            &format!("{} — {} — D {:.2} m × H {:.2} m", vaso.id, vaso.nome, vaso.diametro_m, vaso.altura_m),
        );
        match vaso.tipo.as_str() {
            "torre_psa" => {
                dxf_linha(&mut dxf, "AR_COMPRIMIDO", centro_x, posicao.y_m, centro_x, y_ar);
                dxf_linha(&mut dxf, "AR_SECO", centro_x, posicao.y_m, centro_x, y_ar_seco);
            }
            "vaso_pulmao" => {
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
    let mut erros = Vec::new();
    let mut avisos = Vec::new();
    let mut ids = HashSet::new();
    let mut modelos = Vec::new();
    let mut setpoints_bar = Vec::new();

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
        for _ in 0..unidade.quantidade {
            modelos.push(modelo.clone());
            setpoints_bar.push(unidade.setpoint_bar);
        }
    }

    let mut validacao = validar_header(&modelos, &composicao.requisitos);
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

    Ok(ComposicaoValidada {
        composicao: composicao.clone(),
        modelos,
        setpoints_bar,
        posicoes_layout,
        total_unidades,
        validacao,
    })
}

pub fn configurar_frota_composicao(
    frota: &mut [MaquinaFrota],
    modelos: &[ModeloComercial],
    setpoints_bar: &[f64],
) -> Result<(), String> {
    if frota.len() != setpoints_bar.len() {
        return Err("A frota e os setpoints devem ter o mesmo número de unidades.".to_string());
    }
    configurar_frota_comercial(frota, modelos)?;
    for (maquina, setpoint) in frota.iter_mut().zip(setpoints_bar.iter()) {
        maquina.params.pi_total = setpoint * 1e5 / maquina.params.p_amb;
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

    fn composicao_duas_mais_uma() -> ComposicaoFrota {
        ComposicaoFrota {
            id: "frota-teste".to_string(),
            nome: "Frota 2+1".to_string(),
            unidades: vec![
                UnidadeFrota {
                    modelo_id: "atlas_zt75_vsd_10_4".to_string(),
                    quantidade: 2,
                    setpoint_bar: 8.4,
                },
                UnidadeFrota {
                    modelo_id: "gardner_ultima_u75".to_string(),
                    quantidade: 1,
                    setpoint_bar: 8.6,
                },
            ],
            requisitos: RequisitosHeader {
                demanda_m3_min: 20.0,
                ..RequisitosHeader::default()
            },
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
        assert_eq!(validada.composicao.layout.vasos.len(), 3);
        let posicoes = posicoes_vasos(
            &validada.modelos,
            &validada.composicao.layout,
            &validada.posicoes_layout,
        );
        assert_eq!(posicoes.len(), 3);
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
        assert!(validada.validacao.erros.iter().any(|erro| erro.contains("vaso TK-AR-01")));
    }

    #[test]
    fn layout_antigo_sem_vasos_recebe_equipamentos_preliminares() {
        let json = r#"{
            "afastamento_m": 0.8,
            "corredor_m": 1.5,
            "posicoes": []
        }"#;
        let layout: LayoutFrota = serde_json::from_str(json).unwrap();
        assert_eq!(layout.vasos.len(), 3);
        assert_eq!(layout.vasos[0].id, "TK-AR-01");
    }
}
