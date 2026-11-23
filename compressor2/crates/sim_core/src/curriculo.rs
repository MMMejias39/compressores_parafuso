//! Currículo de aprendizagem compartilhado pelos aplicativos Rust e Python.
//!
//! Carrega `catalogo/curriculo.json` (trilhas T1/T2/T3) e expõe os módulos com
//! as referências de livro, aba/fase do app Rust e rotas da API. Não define
//! conteúdo novo: apenas descreve a oferta formativa já existente na coleção.

use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

/// Currículo completo: metadados e trilhas de aprendizagem.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Curriculo {
    pub versao: String,
    pub atualizado: String,
    pub idioma: String,
    pub nota: String,
    pub trilhas: Vec<Trilha>,
}

/// Trilha de aprendizagem (ex.: T1 — Operação & Manutenção).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trilha {
    pub id: String,
    pub nome: String,
    pub publico: String,
    pub carga_horas: u32,
    pub estado: String,
    pub pre_requisitos: Vec<String>,
    pub descricao: String,
    pub modulos: Vec<ModuloCurriculo>,
}

/// Módulo curricular com referências ao livro, aos aplicativos e ao curso.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuloCurriculo {
    pub id: String,
    pub titulo: String,
    pub resumo: String,
    pub livro: String,
    /// Aba do app Rust (`view-<aba>`), quando o módulo tem prática no app.
    pub app_rust_aba: Option<String>,
    /// Fase do projeto básico do app Rust (`requisitos`..`monitoramento`).
    pub app_rust_fase: Option<String>,
    /// Rotas da API Rust usadas na prática do módulo.
    pub app_rust_rotas: Vec<String>,
    pub app_python: String,
    /// Slides do curso dedicado, quando existem.
    pub curso: Option<String>,
    pub criterio: String,
}

/// Currículo embutido em tempo de compilação (parse único, resultado estático).
pub fn obter_curriculo() -> &'static Curriculo {
    static CURRICULO: OnceLock<Curriculo> = OnceLock::new();
    CURRICULO.get_or_init(|| {
        serde_json::from_str(include_str!("../../../../catalogo/curriculo.json"))
            .expect("Falha ao ler o catálogo de currículo: catalogo/curriculo.json")
    })
}

#[cfg(test)]
mod tests {
    use super::obter_curriculo;

    const ABAS_VALIDAS: [&str; 9] = [
        "frota", "layout", "dashboard", "pi", "diagnostico", "sistema", "treinamento", "trilha",
        "config",
    ];
    const FASES_VALIDAS: [&str; 6] = [
        "requisitos", "frota", "tratamento", "layout", "controle", "monitoramento",
    ];

    #[test]
    fn parse_ok_com_tres_trilhas_ids_unicos() {
        let curriculo = obter_curriculo();
        assert_eq!(curriculo.trilhas.len(), 3);
        let ids: Vec<&str> = curriculo.trilhas.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(ids, vec!["T1", "T2", "T3"]);
        assert!(!curriculo.versao.is_empty());
        assert_eq!(curriculo.idioma, "pt-BR");
    }

    #[test]
    fn contagem_de_modulos_por_trilha() {
        let curriculo = obter_curriculo();
        let t1 = curriculo.trilhas.iter().find(|t| t.id == "T1").unwrap();
        let t2 = curriculo.trilhas.iter().find(|t| t.id == "T2").unwrap();
        let t3 = curriculo.trilhas.iter().find(|t| t.id == "T3").unwrap();
        assert_eq!(t1.estado, "ativa");
        assert_eq!(t1.modulos.len(), 6);
        assert_eq!(t2.modulos.len(), 9);
        assert_eq!(t3.modulos.len(), 9);
    }

    #[test]
    fn campos_obrigatorios_e_ids_de_modulo_unicos() {
        let curriculo = obter_curriculo();
        for trilha in &curriculo.trilhas {
            let mut vistos = std::collections::HashSet::new();
            for modulo in &trilha.modulos {
                assert!(!modulo.id.is_empty(), "{}: módulo sem id", trilha.id);
                assert!(!modulo.titulo.is_empty(), "{}: módulo sem título", trilha.id);
                assert!(!modulo.livro.is_empty(), "{}: módulo sem livro", trilha.id);
                assert!(!modulo.criterio.is_empty(), "{}: módulo sem critério", trilha.id);
                assert!(vistos.insert(&modulo.id), "id de módulo repetido: {}", modulo.id);
            }
        }
    }

    #[test]
    fn pre_requisitos_referenciam_trilhas_existentes() {
        let curriculo = obter_curriculo();
        let ids: std::collections::HashSet<&str> =
            curriculo.trilhas.iter().map(|t| t.id.as_str()).collect();
        for trilha in &curriculo.trilhas {
            for pre in &trilha.pre_requisitos {
                assert!(ids.contains(pre.as_str()), "pré-requisito desconhecido: {pre}");
            }
        }
    }

    #[test]
    fn abas_e_fases_do_app_rust_sao_validas() {
        let curriculo = obter_curriculo();
        for trilha in &curriculo.trilhas {
            for modulo in &trilha.modulos {
                if let Some(aba) = &modulo.app_rust_aba {
                    assert!(
                        ABAS_VALIDAS.contains(&aba.as_str()),
                        "{} ({}): aba inválida: {aba}",
                        trilha.id,
                        modulo.id
                    );
                }
                if let Some(fase) = &modulo.app_rust_fase {
                    assert!(
                        FASES_VALIDAS.contains(&fase.as_str()),
                        "{} ({}): fase inválida: {fase}",
                        trilha.id,
                        modulo.id
                    );
                }
            }
        }
    }
}
