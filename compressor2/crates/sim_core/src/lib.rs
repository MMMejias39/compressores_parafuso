//! `sim_core` — Núcleo de simulação do Gêmeo Digital de Compressores de Parafuso.
//!
//! # Módulos
//! - [`constantes`] — constantes físicas e defaults
//! - [`nucleo`] — termodinâmica dos estágios e psicrometria
//! - [`subsistemas`] — intercooler, separador, PSA, vaso
//! - [`sistema`] — cascata completa (`simular`)
//! - [`exergia`] — cascata de exergia por componente (Grassmann, Eqs. 17.7–17.10)
//! - [`psa_ciclo`] — ciclagem das torres do secador PSA
//! - [`dinamica`] — dinâmica temporal e modos de controle
//! - [`mpc`] — controle preditivo baseado em modelo
//! - [`pso`] — otimização por enxame de partículas
//! - [`ekf`] — filtro de Kalman estendido
//! - [`pi_telemetry`] — telemetria PI System e tags industriais
//! - [`frota`] — supervisório de frota offshore e RUL
//! - [`treinamento`] — diagnóstico e arena de treinamento de falhas
//! - [`curriculo`] — currículo de aprendizagem compartilhado (trilhas T1/T2/T3)

pub mod constantes;
pub mod nucleo;
pub mod subsistemas;
pub mod sistema;
pub mod exergia;
pub mod psa_ciclo;
pub mod dinamica;
pub mod mpc;
pub mod pso;
pub mod ekf;
pub mod fadiga;
pub mod pi_telemetry;
pub mod pi_import;
pub mod frota;
pub mod modelos_comerciais;
pub mod treinamento;
pub mod trilha_didatica;
pub mod curriculo;
pub mod calib_lm;

// Re-exportações de conveniência
pub use sistema::{simular, Params, ResultadoSistema};
pub use exergia::{cascata_exergia, exergia_especifica, exergia_fluxo, CascataExergia};
pub use pso::otimizar as pso_otimizar;
pub use psa_ciclo::simular_ciclo_psa;
pub use dinamica::simular_transiente;
pub use mpc::simular_mpc;
pub use ekf::{executar_ekf_observacoes, simular_ekf, ResultadoEkfObservado};
pub use calib_lm::{calibrar_parametros_lm, ResultadoCalibLm};
pub use pi_telemetry::{extrair_snapshot_pi, exportar_csv, SnapshotTag, TagPI};
pub use pi_import::{importar as importar_pi, ImportacaoPi, ObservacaoEkf, PreparacaoEkf};
pub use frota::{criar_frota_padrao_offshore, criar_frota_com_capacidade, executar_ciclo_supervisorio_frota, MaquinaFrota, PainelMaquina};
pub use modelos_comerciais::{
    carregar_catalogo, carregar_catalogo_filtros, carregar_catalogo_secadoras,
    configurar_frota_comercial, configurar_frota_composicao, dimensoes_vaso_layout,
    exportar_layout_dxf, fator_correcao_filtro, layout_automatico, limites_layout,
    modelos_por_ids, posicoes_vasos, validar_composicao, validar_header, validar_layout,
    vasos_configurados, vasos_padrao, ComposicaoFrota, ComposicaoValidada,
    ConfiguracaoFiltragem, ConfiguracaoSecadoras, ConfiguracaoVasosPulmao,
    DimensionamentoFrota, DimensoesEnvelope, DistribuicaoUtilidade, FiltroComercial,
    LayoutFrota, ModeloComercial, PosicaoLayout, RequisitosHeader, ResultadoCompatibilidade,
    SecadoraComercial, TecnologiaSecagem, UnidadeFrota, UtilidadesFrota, VasoLayout,
};
pub use treinamento::{
    aplicar_falha, avaliar_resposta, classificar_falha, classificar_falha_detalhado,
    classificar_falha_snapshot, gerar_caso_cego, simular_laboratorio, CasoCego, ContribuicaoResiduo,
    HipoteseDiagnostico, MecanismoFalha, ResultadoLaboratorio,
};
pub use curriculo::{obter_curriculo, Curriculo, ModuloCurriculo, Trilha};

