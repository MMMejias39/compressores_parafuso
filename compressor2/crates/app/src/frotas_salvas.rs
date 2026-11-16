use sim_core::ComposicaoFrota;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn caminho_padrao() -> PathBuf {
    if let Some(caminho) = std::env::var_os("COMPRESSOR_FROTAS_PATH") {
        return PathBuf::from(caminho);
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .join("catalogo")
        .join("frotas_salvas.json")
}

pub fn carregar(caminho: &Path) -> Result<Vec<ComposicaoFrota>, String> {
    if !caminho.exists() {
        return Ok(Vec::new());
    }
    let conteudo = fs::read_to_string(caminho)
        .map_err(|erro| format!("Falha ao ler frotas salvas: {erro}"))?;
    serde_json::from_str(&conteudo)
        .map_err(|erro| format!("Falha ao interpretar frotas salvas: {erro}"))
}

pub fn salvar(caminho: &Path, frotas: &[ComposicaoFrota]) -> Result<(), String> {
    if let Some(diretorio) = caminho.parent() {
        fs::create_dir_all(diretorio)
            .map_err(|erro| format!("Falha ao criar diretório das frotas: {erro}"))?;
    }
    let conteudo = serde_json::to_string_pretty(frotas)
        .map_err(|erro| format!("Falha ao serializar frotas: {erro}"))?;
    let temporario = caminho.with_extension("json.tmp");
    fs::write(&temporario, conteudo)
        .map_err(|erro| format!("Falha ao gravar frotas salvas: {erro}"))?;
    fs::rename(&temporario, caminho)
        .map_err(|erro| format!("Falha ao concluir gravação das frotas: {erro}"))
}

pub fn novo_id(nome: &str) -> String {
    let mut slug = String::new();
    let mut separador = false;
    for caractere in nome.trim().chars() {
        if caractere.is_ascii_alphanumeric() {
            if separador && !slug.is_empty() {
                slug.push('-');
            }
            slug.push(caractere.to_ascii_lowercase());
            separador = false;
        } else {
            separador = true;
        }
    }
    if slug.is_empty() {
        slug.push_str("frota");
    }
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    format!("{slug}-{nanos}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim_core::{RequisitosHeader, UnidadeFrota};

    #[test]
    fn persistencia_recupera_composicao_editada() {
        let arquivo = std::env::temp_dir().join(format!(
            "compressor2-frotas-teste-{}-{}.json",
            std::process::id(),
            novo_id("persistencia")
        ));
        let composicao = ComposicaoFrota {
            id: "frota-industrial".to_string(),
            nome: "Frota industrial".to_string(),
            unidades: vec![UnidadeFrota {
                modelo_id: "atlas_zt75_vsd_10_4".to_string(),
                quantidade: 3,
                em_servico: Some(2),
                setpoint_bar: 8.5,
            }],
            requisitos: RequisitosHeader::default(),
            utilidades: sim_core::UtilidadesFrota::default(),
            layout: sim_core::LayoutFrota::default(),
        };
        salvar(&arquivo, std::slice::from_ref(&composicao)).unwrap();
        let mut recuperadas = carregar(&arquivo).unwrap();
        assert_eq!(recuperadas.len(), 1);
        assert_eq!(recuperadas[0].unidades[0].quantidade, 3);
        assert_eq!(recuperadas[0].layout.vasos.len(), 5);
        assert_eq!(recuperadas[0].layout.vasos[0].volume_m3, Some(2.0));
        assert_eq!(recuperadas[0].unidades[0].em_servico, Some(2));
        assert_eq!(recuperadas[0].utilidades.secadoras.quantidade, 1);
        recuperadas[0].layout.vasos[0].diametro_m = 1.35;
        recuperadas[0].utilidades.vasos_pulmao.volume_unitario_m3 = 3.0;
        recuperadas[0].unidades[0].setpoint_bar = 8.8;
        salvar(&arquivo, &recuperadas).unwrap();
        let editada = carregar(&arquivo).unwrap();
        assert_eq!(editada[0].unidades[0].setpoint_bar, 8.8);
        assert_eq!(editada[0].layout.vasos[0].diametro_m, 1.35);
        fs::remove_file(arquivo).unwrap();
    }
}
