//! Importação offline de telemetria CSV/JSON, normalização de tags e preparação
//! das observações usadas pelo EKF, sem conexão com o OSIsoft PI.

use crate::pi_telemetry::{
    avaliar_alarme, obter_catalogo_tags_pi, QualidadeSinal, SnapshotTag, StatusAlarme, TagPI,
};
use chrono::{DateTime, NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap, HashSet};

pub const TAG_M_DOT_SECO: &str = "DT_M_DOT_SECO";
pub const TAG_T_HP_IN: &str = "IC_TAC_OUT";
const MAX_REGISTROS: usize = 100_000;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MedicaoImportada {
    pub timestamp: String,
    #[serde(skip)]
    pub tempo_ms: i64,
    pub tag_original: String,
    pub tag: String,
    pub valor: f64,
    pub unidade: String,
    pub qualidade: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ResumoImportacao {
    pub formato: String,
    pub registros_lidos: usize,
    pub registros_validos: usize,
    pub registros_descartados: usize,
    pub tags_mapeadas: Vec<String>,
    pub tags_desconhecidas: Vec<String>,
    pub avisos: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportacaoPi {
    pub resumo: ResumoImportacao,
    pub registros: Vec<MedicaoImportada>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObservacaoEkf {
    pub timestamp: String,
    #[serde(skip)]
    pub tempo_ms: i64,
    pub m_dot_seco: f64,
    pub t_hp_in_k: f64,
    pub delta_alinhamento_s: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreparacaoEkf {
    pub observacoes: Vec<ObservacaoEkf>,
    pub medicoes_sem_par: usize,
    pub avisos: Vec<String>,
}

#[derive(Debug, Clone)]
struct RegistroBruto {
    timestamp: String,
    tag: String,
    valor: String,
    unidade: String,
    qualidade: String,
}

pub fn importar(
    conteudo: &str,
    aliases: &HashMap<String, String>,
) -> Result<ImportacaoPi, String> {
    let texto = conteudo.trim();
    if texto.is_empty() {
        return Err("O arquivo está vazio.".to_string());
    }
    let (formato, brutos) = if texto.starts_with('[') || texto.starts_with('{') {
        ("JSON", ler_json(texto)?)
    } else {
        ("CSV", ler_csv(texto)?)
    };
    if brutos.is_empty() {
        return Err("Nenhuma medição foi encontrada no arquivo.".to_string());
    }
    if brutos.len() > MAX_REGISTROS {
        return Err(format!(
            "O arquivo contém {} medições; o limite por importação é {}.",
            brutos.len(), MAX_REGISTROS
        ));
    }

    let definicoes = catalogo_por_sufixo("IMPORTADO");
    let suportadas: HashSet<String> = definicoes
        .keys()
        .cloned()
        .chain([TAG_M_DOT_SECO.to_string(), TAG_T_HP_IN.to_string()])
        .collect();
    for (origem, destino) in aliases {
        if canonicalizar_sem_aliases(destino, &suportadas).is_none() {
            return Err(format!(
                "O alias '{origem}' aponta para o canal desconhecido '{destino}'."
            ));
        }
    }

    let mut registros = Vec::new();
    let mut desconhecidas = BTreeSet::new();
    let mut mapeadas = BTreeSet::new();
    let mut avisos = BTreeSet::new();
    let mut descartados = 0;
    let mut duplicatas = HashSet::new();
    let mut sem_qualidade = 0;
    let mut qualidade_indisponivel = 0;

    for bruto in &brutos {
        let Some(tag) = canonicalizar(&bruto.tag, aliases, &suportadas) else {
            desconhecidas.insert(bruto.tag.clone());
            descartados += 1;
            continue;
        };
        match normalizar_medicao(bruto, &tag, &definicoes) {
            Ok(medicao) => {
                if !duplicatas.insert((medicao.tempo_ms, medicao.tag.clone())) {
                    descartados += 1;
                    avisos.insert(format!(
                        "Medições duplicadas de {} no mesmo instante foram descartadas.",
                        medicao.tag
                    ));
                    continue;
                }
                match medicao.qualidade.as_str() {
                    "NaoInformada" | "Desconhecida" => sem_qualidade += 1,
                    "Bad" | "Substituted" => qualidade_indisponivel += 1,
                    _ => {}
                }
                mapeadas.insert(medicao.tag.clone());
                registros.push(medicao);
            }
            Err(_) => descartados += 1,
        }
    }

    if !desconhecidas.is_empty() {
        avisos.insert(
            "Tags sem mapeamento foram ignoradas; cadastre aliases para utilizá-las.".to_string(),
        );
    }
    if descartados > 0 {
        avisos.insert(format!(
            "{descartados} medições foram descartadas por tag desconhecida, duplicidade ou dado inválido."
        ));
    }
    if sem_qualidade > 0 {
        avisos.insert(format!(
            "{sem_qualidade} medições sem qualidade Good explícita foram aceitas como NaoInformada/Desconhecida."
        ));
    }
    if qualidade_indisponivel > 0 {
        avisos.insert(format!(
            "{qualidade_indisponivel} medições Bad/Substituted não serão usadas pelo EKF nem pelo diagnóstico."
        ));
    }
    if registros.is_empty() {
        return Err(format!(
            "Nenhum registro válido após a normalização. Tags desconhecidas: {}.",
            lista_ou_vazio(desconhecidas)
        ));
    }

    let resumo = ResumoImportacao {
        formato: formato.to_string(),
        registros_lidos: brutos.len(),
        registros_validos: registros.len(),
        registros_descartados: descartados,
        tags_mapeadas: mapeadas.into_iter().collect(),
        tags_desconhecidas: desconhecidas.into_iter().collect(),
        avisos: avisos.into_iter().collect(),
    };
    Ok(ImportacaoPi { resumo, registros })
}

impl ImportacaoPi {
    pub fn preparar_ekf(&self, tolerancia_s: f64) -> Result<PreparacaoEkf, String> {
        if !tolerancia_s.is_finite() || !(0.0..=3600.0).contains(&tolerancia_s) {
            return Err("A tolerância de alinhamento deve estar entre 0 e 3600 s.".to_string());
        }
        let vazoes = self.serie(TAG_M_DOT_SECO);
        let temperaturas = self.serie(TAG_T_HP_IN);
        if vazoes.is_empty() || temperaturas.is_empty() {
            return Err(format!(
                "O EKF exige {} [kg/s] e {} [°C]. Cadastre aliases para esses canais; não serão usados substitutos fictícios.",
                TAG_M_DOT_SECO, TAG_T_HP_IN
            ));
        }

        let tolerancia_ms = (tolerancia_s * 1000.0) as i64;
        let mut observacoes = Vec::new();
        let mut i = 0;
        let mut j = 0;
        while i < vazoes.len() && j < temperaturas.len() {
            let vazao = vazoes[i];
            let temperatura = temperaturas[j];
            let delta = vazao.tempo_ms - temperatura.tempo_ms;
            if delta.abs() <= tolerancia_ms {
                observacoes.push(ObservacaoEkf {
                    timestamp: vazao.timestamp.clone(),
                    tempo_ms: vazao.tempo_ms,
                    m_dot_seco: vazao.valor,
                    t_hp_in_k: temperatura.valor + 273.15,
                    delta_alinhamento_s: delta.abs() as f64 / 1000.0,
                });
                i += 1;
                j += 1;
            } else if delta < 0 {
                i += 1;
            } else {
                j += 1;
            }
        }
        if observacoes.is_empty() {
            return Err(format!(
                "Os canais do EKF não têm pares dentro da tolerância de {tolerancia_s} s. Revise timestamps e unidades."
            ));
        }
        let medicoes_sem_par = (vazoes.len() + temperaturas.len()) - 2 * observacoes.len();
        let mut avisos = Vec::new();
        if medicoes_sem_par > 0 {
            avisos.push(format!(
                "{medicoes_sem_par} medições dos canais EKF ficaram sem par dentro da tolerância e não foram analisadas."
            ));
        }
        Ok(PreparacaoEkf {
            observacoes,
            medicoes_sem_par,
            avisos,
        })
    }

    pub fn snapshot_mais_recente(&self, prefixo: &str) -> HashMap<String, SnapshotTag> {
        let definicoes = catalogo_por_sufixo(prefixo);
        let mut mais_recentes: HashMap<&str, &MedicaoImportada> = HashMap::new();
        for registro in &self.registros {
            if !definicoes.contains_key(registro.tag.as_str()) || !qualidade_util(&registro.qualidade)
            {
                continue;
            }
            let substituir = mais_recentes
                .get(registro.tag.as_str())
                .map(|atual| registro.tempo_ms >= atual.tempo_ms)
                .unwrap_or(true);
            if substituir {
                mais_recentes.insert(&registro.tag, registro);
            }
        }
        mais_recentes
            .into_iter()
            .map(|(sufixo, registro)| {
                let definicao = &definicoes[sufixo];
                let status = avaliar_alarme(registro.valor, definicao);
                let qualidade = match registro.qualidade.as_str() {
                    "Good" => QualidadeSinal::Good,
                    "Bad" => QualidadeSinal::Bad,
                    "Substituted" => QualidadeSinal::Substituted,
                    _ => QualidadeSinal::Unknown,
                };
                let snapshot = SnapshotTag {
                    tag: definicao.tag.clone(),
                    sufixo: definicao.sufixo.clone(),
                    descricao: definicao.descricao.clone(),
                    ponto: definicao.ponto.clone(),
                    subsistema: definicao.subsistema.clone(),
                    unidade: definicao.unidade.clone(),
                    valor: registro.valor,
                    valor_engenharia: registro.valor,
                    qualidade,
                    status_alarme_str: texto_alarme(&status).to_string(),
                    status_alarme: status,
                    timestamp: registro.timestamp.clone(),
                };
                (snapshot.tag.clone(), snapshot)
            })
            .collect()
    }

    fn serie(&self, tag: &str) -> Vec<&MedicaoImportada> {
        let mut serie: Vec<_> = self
            .registros
            .iter()
            .filter(|r| r.tag == tag && qualidade_util(&r.qualidade))
            .collect();
        serie.sort_by_key(|r| r.tempo_ms);
        serie
    }
}

fn normalizar_medicao(
    bruto: &RegistroBruto,
    tag: &str,
    definicoes: &HashMap<String, TagPI>,
) -> Result<MedicaoImportada, String> {
    let (timestamp, tempo_ms) = parse_tempo(&bruto.timestamp)
        .ok_or_else(|| format!("Timestamp inválido: {}", bruto.timestamp))?;
    let valor_bruto = parse_numero(&bruto.valor)
        .ok_or_else(|| format!("Valor inválido para {}: {}", bruto.tag, bruto.valor))?;
    let unidade = unidade_canonica(tag, definicoes);
    let valor = converter_unidade(tag, &bruto.unidade, &unidade, valor_bruto)?;
    if !valor.is_finite() {
        return Err(format!("Valor não finito para {}", bruto.tag));
    }
    if tag == TAG_M_DOT_SECO && valor <= 0.0 {
        return Err("A vazão mássica do EKF deve ser positiva.".to_string());
    }
    if tag == TAG_T_HP_IN && valor + 273.15 <= 0.0 {
        return Err("A temperatura do EKF resulta em valor absoluto inválido.".to_string());
    }
    Ok(MedicaoImportada {
        timestamp,
        tempo_ms,
        tag_original: bruto.tag.clone(),
        tag: tag.to_string(),
        valor,
        unidade,
        qualidade: normalizar_qualidade(&bruto.qualidade),
    })
}

fn converter_unidade(tag: &str, origem: &str, destino: &str, valor: f64) -> Result<f64, String> {
    let u = normalizar_unidade(origem);
    if u.is_empty() {
        return Ok(valor);
    }
    if tag == TAG_M_DOT_SECO || tag == "HDR_MTOT" || tag == "PSA_MPURGE" {
        return match u.as_str() {
            "kg/s" | "kgps" | "kg/sec" | "kgsecond" => Ok(valor),
            "kg/min" | "kgmin" => Ok(valor / 60.0),
            "kg/h" | "kgh" | "kg/hr" => Ok(valor / 3600.0),
            "g/s" | "gps" => Ok(valor / 1000.0),
            "t/h" | "th" | "ton/h" => Ok(valor / 3.6),
            _ => Err(format!("Conversão de vazão mássica não suportada: {origem}")),
        };
    }
    if e_temperatura(tag) {
        return match u.as_str() {
            "c" | "°c" | "celsius" | "degc" => Ok(valor),
            "k" | "kelvin" => Ok(valor - 273.15),
            "f" | "°f" | "fahrenheit" => Ok((valor - 32.0) * 5.0 / 9.0),
            _ => Err(format!("Conversão de temperatura não suportada: {origem}")),
        };
    }
    if e_pressao(tag) {
        return match u.as_str() {
            "bar" | "bara" | "barabs" => Ok(valor),
            "mbar" => Ok(valor / 1000.0),
            "pa" => Ok(valor / 100000.0),
            "kpa" => Ok(valor / 100.0),
            "mpa" => Ok(valor * 10.0),
            "psia" => Ok(valor * 0.0689475729),
            _ => Err(format!(
                "Conversão de pressão não suportada: {origem}; use unidade absoluta explícita"
            )),
        };
    }
    if normalizar_unidade(destino) == u || (destino == "%" && (u == "%" || u == "percent")) {
        Ok(valor)
    } else {
        Err(format!(
            "Unidade '{origem}' incompatível com a unidade canônica '{destino}' de {tag}"
        ))
    }
}

fn e_temperatura(tag: &str) -> bool {
    matches!(
        tag,
        "LP_TDISC"
            | "IC_TW_IN"
            | "HP_TDISC"
            | "AC_TAC_OUT"
            | "PSA_TDP"
            | "OIL_TT_RET"
            | TAG_T_HP_IN
    )
}

fn e_pressao(tag: &str) -> bool {
    matches!(tag, "LP_PSUC" | "IC_PINT" | "HP_PDISC" | "TK_PTK" | "OIL_PT_SUP")
}

fn unidade_canonica(tag: &str, definicoes: &HashMap<String, TagPI>) -> String {
    if tag == TAG_M_DOT_SECO {
        "kg/s".to_string()
    } else if tag == TAG_T_HP_IN {
        "°C".to_string()
    } else {
        definicoes
            .get(tag)
            .map(|d| d.unidade.clone())
            .unwrap_or_default()
    }
}

fn parse_numero(texto: &str) -> Option<f64> {
    let mut valor = texto.trim().replace(' ', "");
    if valor.contains(',') {
        if valor.contains('.') {
            if valor.rfind(',') > valor.rfind('.') {
                valor = valor.replace('.', "").replace(',', ".");
            } else {
                valor = valor.replace(',', "");
            }
        } else {
            valor = valor.replace(',', ".");
        }
    }
    valor.parse().ok()
}

fn parse_tempo(texto: &str) -> Option<(String, i64)> {
    let bruto = texto.trim();
    if let Ok(data) = DateTime::parse_from_rfc3339(bruto) {
        return Some((data.to_rfc3339(), data.timestamp_millis()));
    }
    for formato in [
        "%Y-%m-%d %H:%M:%S%.f",
        "%Y-%m-%dT%H:%M:%S%.f",
        "%Y-%m-%d %H:%M",
        "%d/%m/%Y %H:%M:%S%.f",
        "%d/%m/%Y %H:%M",
    ] {
        if let Ok(data) = NaiveDateTime::parse_from_str(bruto, formato) {
            return Some((
                data.format("%Y-%m-%dT%H:%M:%S%.f").to_string(),
                data.and_utc().timestamp_millis(),
            ));
        }
    }
    for formato in ["%Y-%m-%d", "%d/%m/%Y"] {
        if let Ok(data) = NaiveDate::parse_from_str(bruto, formato) {
            let data = data.and_hms_opt(0, 0, 0)?;
            return Some((
                data.format("%Y-%m-%dT%H:%M:%S").to_string(),
                data.and_utc().timestamp_millis(),
            ));
        }
    }
    None
}

fn normalizar_qualidade(texto: &str) -> String {
    let normalizada = normalizar(texto).to_lowercase();
    match normalizada.as_str() {
        "" => "NaoInformada".to_string(),
        "good" | "goodquality" | "ok" | "bom" => "Good".to_string(),
        "bad" | "badquality" | "ruim" => "Bad".to_string(),
        "substituted" | "substituido" | "substitutedvalue" => "Substituted".to_string(),
        _ => "Desconhecida".to_string(),
    }
}

fn qualidade_util(qualidade: &str) -> bool {
    !matches!(qualidade, "Bad" | "Substituted")
}

fn texto_alarme(status: &StatusAlarme) -> &'static str {
    match status {
        StatusAlarme::Normal => "Normal",
        StatusAlarme::AlertaLow => "Alerta (L)",
        StatusAlarme::AlertaHigh => "Alerta (H)",
        StatusAlarme::TripLL => "Trip (LL)",
        StatusAlarme::TripHH => "Trip (HH)",
    }
}

fn catalogo_por_sufixo(prefixo: &str) -> HashMap<String, TagPI> {
    obter_catalogo_tags_pi(prefixo)
        .into_iter()
        .map(|tag| (tag.sufixo.clone(), tag))
        .collect()
}

fn canonicalizar(
    bruto: &str,
    aliases: &HashMap<String, String>,
    suportadas: &HashSet<String>,
) -> Option<String> {
    let completo = normalizar(bruto);
    let sufixo = normalizar(bruto.rsplit(':').next().unwrap_or(bruto));
    if let Some(destino) = aliases.get(bruto).or_else(|| {
        aliases
            .iter()
            .find(|(origem, _)| normalizar(origem) == completo || normalizar(origem) == sufixo)
            .map(|(_, destino)| destino)
    }) {
        return canonicalizar_sem_aliases(destino, suportadas);
    }
    canonicalizar_sem_aliases(bruto, suportadas)
}

fn canonicalizar_sem_aliases(bruto: &str, suportadas: &HashSet<String>) -> Option<String> {
    let completo = normalizar(bruto);
    let sufixo = normalizar(bruto.rsplit(':').next().unwrap_or(bruto));
    if let Some(tag) = suportadas
        .iter()
        .find(|tag| normalizar(tag) == completo || normalizar(tag) == sufixo)
    {
        return Some(tag.clone());
    }
    alias_padrao(&sufixo).map(str::to_string)
}

fn alias_padrao(tag: &str) -> Option<&'static str> {
    match tag {
        "MDOTSECO" | "DTMDOTSECO" | "MDOTDRY" | "MDOT" | "AIRMASSFLOW"
        | "MASSFLOWDRY" | "FLOWDRY" | "LPMDOTSECO" => Some(TAG_M_DOT_SECO),
        "THPIN" | "TOUTINTERCOOLER" | "INTERCOOLEROUTLETTEMP" | "ICOUTLETTEMP"
        | "TEMPSAIDAINTERCOOLER" | "HPTSUC" | "HPSUCTIONTEMP" => Some(TAG_T_HP_IN),
        "PSUC" => Some("LP_PSUC"),
        "TDISCHLP" => Some("LP_TDISC"),
        "PDISCHLP" => Some("IC_PINT"),
        "DPINTERCOOLER" => Some("IC_DP"),
        "TDISCHHP" => Some("HP_TDISC"),
        "PDISCHHP" => Some("HP_PDISC"),
        "PDPREDE" => Some("PSA_TDP"),
        "DPFILTRO" => Some("FLT_DP"),
        _ => None,
    }
}

fn normalizar(texto: &str) -> String {
    texto
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

fn normalizar_unidade(texto: &str) -> String {
    texto
        .trim()
        .to_lowercase()
        .replace(' ', "")
        .replace("μ", "u")
}

fn lista_ou_vazio(lista: BTreeSet<String>) -> String {
    if lista.is_empty() {
        "nenhuma".to_string()
    } else {
        lista.into_iter().collect::<Vec<_>>().join(", ")
    }
}

fn ler_csv(texto: &str) -> Result<Vec<RegistroBruto>, String> {
    let primeira = texto.lines().find(|linha| !linha.trim().is_empty()).unwrap_or("");
    let delimitador = if primeira.matches(';').count() > primeira.matches(',').count() {
        b';'
    } else {
        b','
    };
    let mut leitor = csv::ReaderBuilder::new()
        .delimiter(delimitador)
        .flexible(true)
        .trim(csv::Trim::All)
        .from_reader(texto.as_bytes());
    let cabecalhos: Vec<String> = leitor
        .headers()
        .map_err(|e| format!("Cabeçalho CSV inválido: {e}"))?
        .iter()
        .map(str::to_string)
        .collect();
    let mut linhas = Vec::new();
    for registro in leitor.records() {
        let registro = registro.map_err(|e| format!("Linha CSV inválida: {e}"))?;
        let mut mapa = HashMap::new();
        for (indice, cabecalho) in cabecalhos.iter().enumerate() {
            mapa.insert(cabecalho.clone(), registro.get(indice).unwrap_or("").to_string());
        }
        linhas.push(mapa);
    }
    Ok(ler_tabelas(&cabecalhos, &linhas))
}

fn ler_json(texto: &str) -> Result<Vec<RegistroBruto>, String> {
    let valor: serde_json::Value =
        serde_json::from_str(texto).map_err(|e| format!("JSON inválido: {e}"))?;
    let registros = match &valor {
        serde_json::Value::Array(itens) => itens,
        serde_json::Value::Object(mapa) => ["registros", "records", "data", "dados"]
            .iter()
            .find_map(|chave| mapa.get(*chave).and_then(serde_json::Value::as_array))
            .ok_or_else(|| {
                "JSON deve ser um array ou conter 'registros', 'records', 'data' ou 'dados'."
                    .to_string()
            })?,
        _ => return Err("JSON deve conter uma lista de registros.".to_string()),
    };
    let mut linhas = Vec::new();
    let mut cabecalhos = BTreeSet::new();
    for registro in registros {
        let objeto = registro
            .as_object()
            .ok_or_else(|| "Cada registro JSON deve ser um objeto.".to_string())?;
        let mut mapa = HashMap::new();
        for (chave, valor) in objeto {
            cabecalhos.insert(chave.clone());
            let texto = match valor {
                serde_json::Value::Null => String::new(),
                serde_json::Value::String(texto) => texto.clone(),
                _ => valor.to_string(),
            };
            mapa.insert(chave.clone(), texto);
        }
        linhas.push(mapa);
    }
    Ok(ler_tabelas(&cabecalhos.into_iter().collect::<Vec<_>>(), &linhas))
}

fn ler_tabelas(
    cabecalhos: &[String],
    linhas: &[HashMap<String, String>],
) -> Vec<RegistroBruto> {
    let tempo = encontrar_coluna(cabecalhos, &["timestamp", "time", "datetime", "datahora", "date_time", "date", "data"]);
    let tag = encontrar_coluna(cabecalhos, &["tag", "tagname", "tag_name", "nome_tag", "variavel", "variable", "point", "name"]);
    let valor = encontrar_coluna(cabecalhos, &["valor", "value", "reading", "measurement", "medicao"]);
    let unidade = encontrar_coluna(cabecalhos, &["unidade", "unit", "uom", "eng_unit"]);
    let qualidade = encontrar_coluna(cabecalhos, &["qualidade", "quality", "status"]);
    let mut brutos = Vec::new();

    for linha in linhas {
        let timestamp = tempo
            .and_then(|coluna| linha.get(coluna))
            .cloned()
            .unwrap_or_default();
        if let (Some(coluna_tag), Some(coluna_valor)) = (tag, valor) {
            brutos.push(RegistroBruto {
                timestamp,
                tag: linha.get(coluna_tag).cloned().unwrap_or_default(),
                valor: linha.get(coluna_valor).cloned().unwrap_or_default(),
                unidade: unidade
                    .and_then(|coluna| linha.get(coluna))
                    .cloned()
                    .unwrap_or_default(),
                qualidade: qualidade
                    .and_then(|coluna| linha.get(coluna))
                    .cloned()
                    .unwrap_or_default(),
            });
            continue;
        }
        for (coluna, conteudo) in linha {
            if Some(coluna.as_str()) == tempo.map(String::as_str)
                || conteudo.trim().is_empty()
                || coluna_ignorada(coluna)
                || sufixo_metadado(coluna).is_some()
            {
                continue;
            }
            brutos.push(RegistroBruto {
                timestamp: timestamp.clone(),
                tag: coluna.clone(),
                valor: conteudo.clone(),
                unidade: valor_metadado(linha, coluna, &["_unit", "_unidade"]),
                qualidade: valor_metadado(linha, coluna, &["_quality", "_qualidade"]),
            });
        }
    }
    brutos
}

fn encontrar_coluna<'a>(cabecalhos: &'a [String], aliases: &[&str]) -> Option<&'a String> {
    cabecalhos.iter().find(|cabecalho| {
        let normalizado = normalizar(cabecalho).to_lowercase();
        aliases.iter().any(|alias| normalizado == normalizar(alias).to_lowercase())
    })
}

fn coluna_ignorada(coluna: &str) -> bool {
    matches!(
        normalizar(coluna).as_str(),
        "PASSO" | "SEVERIDADEFALHAPCT" | "FALHAAATIVA" | "FALHAATIVA"
    )
}

fn sufixo_metadado(coluna: &str) -> Option<&str> {
    let minusculo = coluna.trim().to_lowercase();
    ["_quality", "_qualidade", "_unit", "_unidade", "_alarm"]
        .into_iter()
        .find(|sufixo| minusculo.ends_with(sufixo))
}

fn valor_metadado(
    linha: &HashMap<String, String>,
    coluna: &str,
    sufixos: &[&str],
) -> String {
    for sufixo in sufixos {
        let esperado = format!("{coluna}{sufixo}").to_lowercase();
        if let Some(valor) = linha
            .iter()
            .find(|(chave, _)| chave.to_lowercase() == esperado)
            .map(|(_, valor)| valor)
        {
            return valor.clone();
        }
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn aliases() -> HashMap<String, String> {
        HashMap::from([
            ("Empresa.Flow".to_string(), TAG_M_DOT_SECO.to_string()),
            ("Empresa.Temp".to_string(), TAG_T_HP_IN.to_string()),
        ])
    }

    #[test]
    fn csv_longo_usa_aliases_unidades_e_qualidade() {
        let csv = "timestamp,tag,valor,unidade,qualidade\n\
                   2026-11-17T10:00:00Z,Empresa.Flow,720,kg/h,Good\n\
                   2026-11-17T10:00:00Z,Empresa.Temp,313.15,K,Good\n\
                   2026-11-17T10:01:00Z,Empresa.Flow,720,kg/h,Bad\n\
                   2026-11-17T10:01:00Z,Empresa.Temp,313.15,K,Good";
        let importacao = importar(csv, &aliases()).unwrap();
        assert_eq!(importacao.resumo.registros_validos, 4);
        let preparacao = importacao.preparar_ekf(60.0).unwrap();
        assert_eq!(preparacao.observacoes.len(), 1);
        assert!((preparacao.observacoes[0].m_dot_seco - 0.2).abs() < 1e-12);
        assert!((preparacao.observacoes[0].t_hp_in_k - 313.15).abs() < 1e-12);
    }

    #[test]
    fn csv_largo_aceita_ponto_e_virgula_e_decimal_comma() {
        let csv = "Timestamp;CMP01:DT_M_DOT_SECO;CMP01:IC_TAC_OUT\n\
                   17/11/2026 10:00:00;0,20;40,0\n\
                   17/11/2026 10:01:00;0,21;41,0";
        let importacao = importar(csv, &HashMap::new()).unwrap();
        let preparacao = importacao.preparar_ekf(0.0).unwrap();
        assert_eq!(preparacao.observacoes.len(), 2);
        assert_eq!(importacao.resumo.formato, "CSV");
    }

    #[test]
    fn json_aceita_formatos_longo_e_largo() {
        let longo = r#"[
            {"timestamp":"2026-11-17T10:00:00Z","tag":"MDOT_SECO","valor":0.2},
            {"timestamp":"2026-11-17T10:00:00Z","tag":"T_HP_IN","valor":40}
        ]"#;
        assert_eq!(importar(longo, &HashMap::new()).unwrap().preparar_ekf(0.0).unwrap().observacoes.len(), 1);
        let largo = r#"{"registros":[{"Timestamp":"2026-11-17T10:00:00Z","DT_M_DOT_SECO":0.2,"IC_TAC_OUT":40}]}"#;
        assert_eq!(importar(largo, &HashMap::new()).unwrap().preparar_ekf(0.0).unwrap().observacoes.len(), 1);
    }

    #[test]
    fn alinhamento_respeita_tolerancia_e_canais_ausentes() {
        let csv = "timestamp,tag,valor\n\
                   2026-11-17T10:00:00Z,MDOT_SECO,0.2\n\
                   2026-11-17T10:00:30Z,T_HP_IN,40";
        let importacao = importar(csv, &HashMap::new()).unwrap();
        assert_eq!(importacao.preparar_ekf(60.0).unwrap().observacoes.len(), 1);
        assert!(importacao.preparar_ekf(0.0).is_err());
        let sem_temperatura = importar("timestamp,tag,valor\n2026-11-17T10:00:00Z,MDOT_SECO,0.2", &HashMap::new()).unwrap();
        assert!(sem_temperatura.preparar_ekf(60.0).unwrap_err().contains(TAG_T_HP_IN));
    }

    #[test]
    fn snapshot_usa_somente_tags_do_classificador_e_valor_mais_recente() {
        let csv = "timestamp,tag,valor\n\
                   2026-11-17T10:00:00Z,CMP01:LP_TDISC,120\n\
                   2026-11-17T10:01:00Z,CMP01:LP_TDISC,130";
        let importacao = importar(csv, &HashMap::new()).unwrap();
        let snapshot = importacao.snapshot_mais_recente("TESTE");
        assert_eq!(snapshot.len(), 1);
        assert_eq!(snapshot["TESTE:LP_TDISC"].valor, 130.0);
        assert_eq!(snapshot["TESTE:LP_TDISC"].qualidade, QualidadeSinal::Unknown);
    }

    #[test]
    fn alias_invalido_e_registros_desconhecidos_sao_explicitados() {
        let aliases = HashMap::from([("X".to_string(), "NAO_EXISTE".to_string())]);
        assert!(importar("timestamp,tag,valor\n2026-11-17T10:00:00Z,X,1", &aliases).is_err());
        let csv = "timestamp,tag,valor\n2026-11-17T10:00:00Z,TAG_PROPRIA,1";
        assert!(importar(csv, &HashMap::new()).unwrap_err().contains("TAG_PROPRIA"));
    }
}
