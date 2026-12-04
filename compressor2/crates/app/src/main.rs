//! Servidor Web Axum para o Gêmeo Digital de Compressores Offshore (Rust 2.0).
//!
//! Interface Web fiel à identidade visual industrial, parâmetros normativos
//! (API 619, ISO 1217, ISO 8573-1, ASME VIII) e fluxos operacionais completos.

mod frotas_salvas;

use axum::{
    extract::{Path, Query, State},
    http::{Method, StatusCode},
    response::{Html, Json},
    routing::{get, post},
    Router,
};
use serde::Deserialize;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tower_http::{
    cors::{Any, CorsLayer},
    services::ServeDir,
};

use sim_core::{
    avaliar_resposta, classificar_falha, classificar_falha_snapshot, criar_frota_padrao_offshore,
    executar_ciclo_supervisorio_frota, executar_ekf_observacoes, extrair_snapshot_pi,
    gerar_caso_cego, importar_pi, pso_otimizar, simular, simular_ciclo_psa, simular_ekf,
    simular_laboratorio, simular_mpc, simular_transiente, trilha_didatica, CasoCego, MaquinaFrota,
    Params, ResultadoSistema,
};

#[derive(Clone)]
struct AppState {
    frota: Arc<Mutex<Vec<MaquinaFrota>>>,
    frotas_salvas: Arc<Mutex<Vec<sim_core::ComposicaoFrota>>>,
    caminho_frotas: Arc<PathBuf>,
}

#[tokio::main]
async fn main() {
    let frota = Arc::new(Mutex::new(criar_frota_padrao_offshore(4)));
    let caminho_frotas = Arc::new(frotas_salvas::caminho_padrao());
    let salvas = frotas_salvas::carregar(&caminho_frotas)
        .unwrap_or_else(|erro| panic!("Não foi possível carregar as frotas salvas: {erro}"));
    let state = AppState {
        frota,
        frotas_salvas: Arc::new(Mutex::new(salvas)),
        caminho_frotas,
    };

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST, Method::DELETE])
        .allow_headers(Any);

    let app = Router::new()
        .route("/", get(index_handler))
        .route(
            "/favicon.ico",
            get(|| async { axum::http::StatusCode::NO_CONTENT }),
        )
        .route("/api/health", get(health_handler))
        .route("/api/simular", post(simular_handler))
        .route("/api/frota", get(frota_handler))
        .route("/api/modelos-comerciais", get(modelos_comerciais_handler))
        .route("/api/frota/modelos", post(frota_modelos_handler))
        .route("/api/frota/composicao", post(frota_composicao_handler))
        .route("/api/layout/dxf", post(layout_dxf_handler))
        .route(
            "/api/frotas-salvas",
            get(frotas_salvas_listar_handler).post(frotas_salvas_salvar_handler),
        )
        .route(
            "/api/frotas-salvas/:id",
            get(frotas_salvas_obter_handler).delete(frotas_salvas_excluir_handler),
        )
        .route("/api/pi/snapshot", get(pi_snapshot_handler))
        .route(
            "/api/pi/importar/analisar",
            post(pi_importar_analisar_handler),
        )
        .route("/api/telemetria", post(telemetria_handler))
        .route(
            "/api/treinamento/catalogo",
            get(treinamento_catalogo_handler),
        )
        .route("/api/treinamento/caso", post(treinamento_caso_handler))
        .route(
            "/api/treinamento/avaliar",
            post(treinamento_avaliar_handler),
        )
        .route(
            "/api/diagnostico/classificar",
            post(diagnostico_classificar_handler),
        )
        .route(
            "/api/diagnostico/laboratorio",
            post(diagnostico_laboratorio_handler),
        )
        .route("/api/psa/simular", post(psa_simular_handler))
        .route("/api/dinamica/simular", post(dinamica_simular_handler))
        .route("/api/mpc/simular", post(mpc_simular_handler))
        .route("/api/pso/otimizar", post(pso_otimizar_handler))
        .route("/api/ekf/simular", post(ekf_simular_handler))
        .route("/api/trilha/modulos", get(trilha_modulos_handler))
        .route("/api/trilha/modulos/:id", get(trilha_modulo_handler))
        .route("/api/trilha/modulos/:id/slides", get(trilha_slides_handler))
        .route(
            "/api/trilha/modulos/:id/avaliar",
            post(trilha_avaliar_handler),
        )
        .route("/api/trilha/progresso", post(trilha_progresso_handler))
        .route("/api/curriculo", get(curriculo_handler))
        .nest_service(
            "/renders",
            ServeDir::new(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../figuras_blender/compressores"
            )),
        )
        .nest_service(
            "/vendor",
            ServeDir::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets")),
        )
        .nest_service(
            "/slides",
            ServeDir::new(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../aplicativo/assets/slides"
            )),
        )
        .layer(cors)
        .with_state(state);

    let porta = std::env::var("COMPRESSOR2_PORT").unwrap_or_else(|_| "8080".to_string());
    let addr = format!("0.0.0.0:{porta}");
    println!(
        "🚀 Digital Twin Compressores (Rust 2.0) rodando em http://{}",
        addr
    );
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn health_handler() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "ok",
        "service": "Digital Twin Compressor2 (Rust Axum)",
        "version": env!("CARGO_PKG_VERSION")
    }))
}

async fn simular_handler(Json(params): Json<Params>) -> Json<serde_json::Value> {
    let res = simular(&params);
    // Campo aditivo "exergia" (cascata de Grassmann, Eqs. 17.7-17.10) sem
    // quebrar consumidores existentes da resposta.
    let mut valor = serde_json::to_value(&res).unwrap_or(serde_json::Value::Null);
    if let serde_json::Value::Object(ref mut mapa) = valor {
        let cascata = sim_core::cascata_exergia(&res, &params);
        mapa.insert(
            "exergia".to_string(),
            serde_json::to_value(&cascata).unwrap_or(serde_json::Value::Null),
        );
    }
    Json(valor)
}

#[derive(Deserialize)]
struct FrotaQuery {
    n_compressores: Option<usize>,
    fad_unitario: Option<f64>,
}

async fn frota_handler(
    State(state): State<AppState>,
    Query(query): Query<FrotaQuery>,
) -> Json<serde_json::Value> {
    let mut frota = state.frota.lock().unwrap();
    if let Some(n) = query.n_compressores {
        let fad = query.fad_unitario.unwrap_or(10.0);
        let n_clamped = n.clamp(1, 16);
        if frota.len() != n_clamped
            || (frota.len() > 0 && (frota[0].params.fad_m3_min - fad).abs() > 1e-3)
        {
            *frota = sim_core::criar_frota_com_capacidade(n_clamped, fad);
        }
    }
    let total_unidades = frota.len();
    let painel = sim_core::executar_ciclo_supervisorio_frota(&mut frota, 1.0);
    Json(serde_json::json!({ "painel": painel, "total_unidades": total_unidades }))
}

async fn modelos_comerciais_handler() -> Json<serde_json::Value> {
    match sim_core::carregar_catalogo() {
        Ok(catalogo) => Json(serde_json::json!({
            "modelos": catalogo,
            "vasos_padrao": sim_core::vasos_padrao(),
            "utilidades_padrao": sim_core::UtilidadesFrota::default(),
            "secadoras": sim_core::carregar_catalogo_secadoras().unwrap_or_default(),
            "filtros": sim_core::carregar_catalogo_filtros().unwrap_or_default()
        })),
        Err(erro) => Json(serde_json::json!({ "modelos": [], "erro": erro })),
    }
}

#[derive(Deserialize)]
struct SelecaoHeaderRequest {
    ids: Vec<String>,
    #[serde(flatten)]
    requisitos: sim_core::RequisitosHeader,
}

async fn frota_modelos_handler(
    State(state): State<AppState>,
    Json(selecao): Json<SelecaoHeaderRequest>,
) -> Json<serde_json::Value> {
    let modelos = match sim_core::modelos_por_ids(&selecao.ids) {
        Ok(modelos) => modelos,
        Err(erro) => {
            return Json(serde_json::json!({
                "validacao": { "compativel": false, "erros": [erro], "avisos": [] }
            }))
        }
    };
    let validacao = sim_core::validar_header(&modelos, &selecao.requisitos);
    if !validacao.compativel {
        return Json(serde_json::json!({ "validacao": validacao }));
    }

    let mut frota = state.frota.lock().unwrap();
    *frota = sim_core::criar_frota_padrao_offshore(modelos.len());
    if let Err(erro) = sim_core::configurar_frota_comercial(&mut frota, &modelos) {
        return Json(serde_json::json!({
            "validacao": { "compativel": false, "erros": [erro], "avisos": [] }
        }));
    }
    let painel = sim_core::executar_ciclo_supervisorio_frota(&mut frota, 1.0);
    Json(serde_json::json!({ "validacao": validacao, "painel": painel }))
}

async fn frota_composicao_handler(
    State(state): State<AppState>,
    Json(composicao): Json<sim_core::ComposicaoFrota>,
) -> Json<serde_json::Value> {
    let validada = match sim_core::validar_composicao(&composicao) {
        Ok(validada) => validada,
        Err(erro) => {
            return Json(serde_json::json!({
                "validacao": { "compativel": false, "erros": [erro], "avisos": [] }
            }))
        }
    };
    if !validada.validacao.compativel {
        return Json(serde_json::json!({
            "validacao": validada.validacao,
            "dimensionamento": validada.dimensionamento
        }));
    }

    let mut frota = state.frota.lock().unwrap();
    *frota = sim_core::criar_frota_padrao_offshore(validada.total_unidades);
    if let Err(erro) = sim_core::configurar_frota_composicao(
        &mut frota,
        &validada.modelos,
        &validada.setpoints_bar,
        &validada.em_servico,
    ) {
        return Json(serde_json::json!({
            "validacao": { "compativel": false, "erros": [erro], "avisos": [] }
        }));
    }
    let painel = sim_core::executar_ciclo_supervisorio_frota(&mut frota, 1.0);
    Json(serde_json::json!({
        "validacao": validada.validacao,
        "painel": painel,
        "total_unidades": validada.total_unidades,
        "composicao": validada.composicao,
        "dimensionamento": validada.dimensionamento,
        "posicoes_layout": validada.posicoes_layout
    }))
}

async fn layout_dxf_handler(
    Json(composicao): Json<sim_core::ComposicaoFrota>,
) -> Json<serde_json::Value> {
    let validada = match sim_core::validar_composicao(&composicao) {
        Ok(validada) => validada,
        Err(erro) => {
            return Json(serde_json::json!({
                "validacao": { "compativel": false, "erros": [erro], "avisos": [] }
            }))
        }
    };
    if !validada.validacao.compativel {
        return Json(serde_json::json!({ "validacao": validada.validacao }));
    }
    match sim_core::exportar_layout_dxf(&validada.modelos, &validada.composicao.layout) {
        Ok(dxf) => {
            let (largura_m, altura_m) = sim_core::limites_layout(
                &validada.modelos,
                &validada.composicao.layout,
                &validada.posicoes_layout,
            );
            let posicoes_vasos = sim_core::posicoes_vasos(
                &validada.modelos,
                &validada.composicao.layout,
                &validada.posicoes_layout,
            );
            Json(serde_json::json!({
                "validacao": validada.validacao,
                "dxf": dxf,
                "unidades": "m",
                "posicoes": validada.posicoes_layout,
                "posicoes_vasos": posicoes_vasos,
                "largura_m": largura_m,
                "altura_m": altura_m
            }))
        }
        Err(erro) => Json(serde_json::json!({
            "validacao": { "compativel": false, "erros": [erro], "avisos": [] }
        })),
    }
}

async fn frotas_salvas_listar_handler(State(state): State<AppState>) -> Json<serde_json::Value> {
    let frotas = state.frotas_salvas.lock().unwrap().clone();
    Json(serde_json::json!({ "frotas": frotas }))
}

async fn frotas_salvas_obter_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Json<serde_json::Value> {
    let frotas = state.frotas_salvas.lock().unwrap();
    match frotas.iter().find(|frota| frota.id == id) {
        Some(frota) => Json(serde_json::json!({ "frota": frota })),
        None => Json(serde_json::json!({ "erro": "Frota salva não encontrada." })),
    }
}

async fn frotas_salvas_salvar_handler(
    State(state): State<AppState>,
    Json(composicao): Json<sim_core::ComposicaoFrota>,
) -> Json<serde_json::Value> {
    let validada = match sim_core::validar_composicao(&composicao) {
        Ok(validada) => validada,
        Err(erro) => {
            return Json(serde_json::json!({
                "salva": false,
                "validacao": { "compativel": false, "erros": [erro], "avisos": [] }
            }))
        }
    };
    if !validada.validacao.compativel {
        return Json(serde_json::json!({
            "salva": false,
            "validacao": validada.validacao
        }));
    }
    let mut composicao = validada.composicao.clone();

    let mut frotas = state.frotas_salvas.lock().unwrap();
    if composicao.id.is_empty() {
        composicao.id = frotas_salvas::novo_id(&composicao.nome);
    } else if !frotas.iter().any(|frota| frota.id == composicao.id) {
        return Json(serde_json::json!({
            "salva": false,
            "erro": "A frota original não foi encontrada; use Salvar como nova."
        }));
    }

    let mut candidatas = frotas.clone();
    if let Some(existente) = candidatas
        .iter_mut()
        .find(|frota| frota.id == composicao.id)
    {
        *existente = composicao.clone();
    } else {
        candidatas.push(composicao.clone());
    }
    if let Err(erro) = frotas_salvas::salvar(&state.caminho_frotas, &candidatas) {
        return Json(serde_json::json!({ "salva": false, "erro": erro }));
    }
    *frotas = candidatas;
    Json(serde_json::json!({
        "salva": true,
        "frota": composicao,
        "dimensionamento": validada.dimensionamento,
        "validacao": validada.validacao
    }))
}

async fn frotas_salvas_excluir_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Json<serde_json::Value> {
    let mut frotas = state.frotas_salvas.lock().unwrap();
    let mut candidatas = frotas.clone();
    let tamanho_antes = candidatas.len();
    candidatas.retain(|frota| frota.id != id);
    if candidatas.len() == tamanho_antes {
        return Json(
            serde_json::json!({ "excluida": false, "erro": "Frota salva não encontrada." }),
        );
    }
    if let Err(erro) = frotas_salvas::salvar(&state.caminho_frotas, &candidatas) {
        return Json(serde_json::json!({ "excluida": false, "erro": erro }));
    }
    *frotas = candidatas;
    Json(serde_json::json!({ "excluida": true, "id": id }))
}

#[derive(Deserialize)]
struct SnapshotQuery {
    prefixo: Option<String>,
}

async fn pi_snapshot_handler(Query(query): Query<SnapshotQuery>) -> Json<serde_json::Value> {
    let prefixo = query.prefixo.unwrap_or_else(|| "CMP01".to_string());
    let params = Params::default();
    let res = simular(&params);
    let snap = extrair_snapshot_pi(&res, &params, &prefixo, true, Some(42));
    Json(serde_json::json!({ "snapshot": snap }))
}

#[derive(Deserialize)]
struct TelemetriaReq {
    params: Option<Params>,
    prefixo: Option<String>,
    seed: Option<u64>,
}

async fn telemetria_handler(Json(req): Json<TelemetriaReq>) -> Json<serde_json::Value> {
    let prefixo = req.prefixo.unwrap_or_else(|| "CMP01".to_string());
    let params = req.params.unwrap_or_default();
    let res = simular(&params);
    let seed = req.seed.unwrap_or(42);
    let snap = extrair_snapshot_pi(&res, &params, &prefixo, true, Some(seed));
    Json(serde_json::json!({ "snapshot": snap }))
}

async fn treinamento_catalogo_handler() -> Json<serde_json::Value> {
    let catalogo = sim_core::treinamento::catalogo_falhas();
    Json(serde_json::json!({ "catalogo": catalogo }))
}

#[derive(Deserialize)]
struct CasoReq {
    nivel: Option<String>,
    seed: Option<u64>,
}

async fn treinamento_caso_handler(Json(req): Json<CasoReq>) -> Json<CasoCego> {
    let nivel = req.nivel.unwrap_or_else(|| "Intermediario".to_string());
    let seed = req.seed.unwrap_or_else(|| rand::random());
    let caso = gerar_caso_cego(&nivel, seed);
    Json(caso)
}

#[derive(Deserialize)]
struct AvaliarReq {
    caso: CasoCego,
    mecanismo_id: String,
    severidade: f64,
    subsistema: String,
}

async fn treinamento_avaliar_handler(
    Json(req): Json<AvaliarReq>,
) -> Json<sim_core::treinamento::AvaliacaoResposta> {
    let aval = avaliar_resposta(
        &req.caso,
        &req.mecanismo_id,
        req.severidade,
        &req.subsistema,
    );
    Json(aval)
}

#[derive(Deserialize)]
struct DiagnosticoReq {
    params_base: Option<Params>,
    resultado_observado: ResultadoSistema,
}

async fn diagnostico_classificar_handler(
    Json(req): Json<DiagnosticoReq>,
) -> Json<serde_json::Value> {
    let base = req.params_base.unwrap_or_default();
    let ranking = classificar_falha(&base, &req.resultado_observado);
    Json(serde_json::json!({ "ranking": ranking }))
}

#[derive(Deserialize)]
struct LaboratorioReq {
    params_base: Option<Params>,
    mecanismo_id: String,
    severidade: f64,
}

async fn diagnostico_laboratorio_handler(
    Json(req): Json<LaboratorioReq>,
) -> Json<serde_json::Value> {
    let base = req.params_base.unwrap_or_default();
    match simular_laboratorio(&base, &req.mecanismo_id, req.severidade) {
        Ok(resultado) => Json(serde_json::to_value(resultado).unwrap()),
        Err(erro) => Json(serde_json::json!({ "erro": erro, "hipoteses": [] })),
    }
}

#[derive(Deserialize)]
struct PsaReq {
    horizonte_min: Option<f64>,
    m_dot_ar: Option<f64>,
    n_vasos: Option<usize>,
    capacidade_trabalho: Option<f64>,
    massa_leito_kg: Option<f64>,
    t_ads_min: Option<f64>,
    t_regen_min: Option<f64>,
    t_resfriamento_min: Option<f64>,
}

async fn psa_simular_handler(
    Json(req): Json<PsaReq>,
) -> Json<sim_core::psa_ciclo::ResultadoPsaCiclo> {
    let res = simular_ciclo_psa(
        req.horizonte_min.unwrap_or(180.0),
        req.m_dot_ar.unwrap_or(0.20),
        req.t_ads_min.unwrap_or(60.0),
        req.t_regen_min.unwrap_or(45.0),
        req.t_resfriamento_min.unwrap_or(10.0),
        req.n_vasos.unwrap_or(2),
        1.5,
        1.0e5,
        8.0e5,
        0.15,
        30.0,
        80.0,
        15.0,
        req.capacidade_trabalho.unwrap_or(0.10),
        req.massa_leito_kg.unwrap_or(200.0),
        0.1,
    );
    Json(res)
}

#[derive(Deserialize)]
struct DinamicaReq {
    horizonte_min: Option<f64>,
    dt_s: Option<f64>,
    modo: Option<String>,
    dem_base: Option<f64>,
    dp_db_bar: Option<f64>,
    v_vaso: Option<f64>,
}

async fn dinamica_simular_handler(
    Json(req): Json<DinamicaReq>,
) -> Json<sim_core::dinamica::ResultadoTransiente> {
    let modo = req.modo.unwrap_or_else(|| "VSD".to_string());
    let dp_db = req.dp_db_bar.unwrap_or(0.5) * 1e5;
    let horiz = req.horizonte_min.unwrap_or(30.0).clamp(1.0, 300.0);
    let dt = req.dt_s.unwrap_or(0.5).clamp(0.05, 5.0);
    let v_vaso = req.v_vaso.unwrap_or(2.0).max(0.1);

    let res = simular_transiente(
        horiz,
        0.20,
        50_000.0,
        v_vaso,
        303.15,
        8.0e5,
        6.0e5,
        req.dem_base.unwrap_or(0.15),
        (horiz * 60.0 * 0.3, horiz * 60.0 * 0.6),
        1.35,
        &modo,
        dp_db,
        0.25,
        0.95,
        0.30,
        5.0,
        dt,
    );
    Json(res)
}

#[derive(Deserialize)]
struct MpcReq {
    horizonte_min: Option<f64>,
    dem_base: Option<f64>,
}

async fn mpc_simular_handler(Json(req): Json<MpcReq>) -> Json<sim_core::mpc::ResultadoMpc> {
    let res = simular_mpc(
        req.horizonte_min.unwrap_or(30.0),
        1.0,
        10,
        0.20,
        2.0,
        303.15,
        8.0e5,
        req.dem_base.unwrap_or(0.15),
        (10.0 * 60.0, 20.0 * 60.0),
        1.3,
        0.1,
        0.30,
        50_000.0,
        0.95,
    );
    Json(res)
}

#[derive(Deserialize)]
struct PsoReq {
    n_particulas: Option<usize>,
    n_iter: Option<usize>,
}

async fn pso_otimizar_handler(Json(req): Json<PsoReq>) -> Json<sim_core::pso::ResultadoPso> {
    let res = pso_otimizar(
        |x| {
            let mut p = Params::default();
            p.pi_total = x[0];
            let r = simular(&p);
            r.kpis.spc
        },
        &[6.0],
        &[10.0],
        req.n_particulas.unwrap_or(20),
        req.n_iter.unwrap_or(30),
        0.9,
        0.4,
        2.0,
        2.0,
        42,
    );
    Json(res)
}

#[derive(Deserialize)]
struct PiImportacaoReq {
    conteudo: String,
    #[serde(default)]
    aliases: HashMap<String, String>,
    params_base: Option<Params>,
    tolerancia_alinhamento_s: Option<f64>,
    sigma_m_dot: Option<f64>,
    sigma_t_hp_k: Option<f64>,
}

async fn pi_importar_analisar_handler(
    Json(req): Json<PiImportacaoReq>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let importacao = importar_pi(&req.conteudo, &req.aliases).map_err(|erro| {
        (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "erro": erro })),
        )
    })?;
    let tolerancia = req.tolerancia_alinhamento_s.unwrap_or(60.0);
    let preparacao = importacao.preparar_ekf(tolerancia).map_err(|erro| {
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(serde_json::json!({
                "erro": erro,
                "resumo": &importacao.resumo,
                "pre_visualizacao": importacao.registros.iter().take(50).collect::<Vec<_>>()
            })),
        )
    })?;
    let observacoes: Vec<[f64; 2]> = preparacao
        .observacoes
        .iter()
        .map(|obs| [obs.m_dot_seco, obs.t_hp_in_k])
        .collect();
    let params_base = req.params_base.unwrap_or_default();
    let resultado = executar_ekf_observacoes(
        &params_base,
        &observacoes,
        req.sigma_m_dot.unwrap_or(1e-4),
        req.sigma_t_hp_k.unwrap_or(1.0),
        [1e-8, 1e-8],
        [params_base.folga_rel, params_base.r_f_equiv],
        [1e-6, 1e-6],
    )
    .map_err(|erro| {
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(serde_json::json!({ "erro": erro, "resumo": &importacao.resumo })),
        )
    })?;

    let n_amostras = resultado.x_hat.len();
    let ultimo = *resultado.x_hat.last().ok_or_else(|| {
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(serde_json::json!({ "erro": "O EKF não produziu estimativas." })),
        )
    })?;
    let desvios = *resultado.std.last().unwrap();
    let nis_ultimo = *resultado.nis.last().unwrap();
    let nis_medio = resultado.nis.iter().sum::<f64>() / n_amostras as f64;
    let nis_limite = 5.991464547;
    let inicio = n_amostras.saturating_sub(500);
    let alinhamento_max = preparacao
        .observacoes
        .iter()
        .map(|obs| obs.delta_alinhamento_s)
        .fold(0.0_f64, f64::max);

    let snapshot = importacao.snapshot_mais_recente("IMPORTADO");
    let mut avisos = importacao.resumo.avisos.clone();
    avisos.extend(preparacao.avisos.clone());
    if inicio > 0 {
        avisos.push(format!(
            "O histórico retornado foi limitado aos últimos 500 pontos de {n_amostras}; todas as amostras foram processadas."
        ));
    }
    let diagnostico = if snapshot.is_empty() {
        avisos.push(
            "Diagnóstico multimecanismo indisponível: nenhuma tag importada pertence ao catálogo do classificador."
                .to_string(),
        );
        serde_json::json!({
            "disponivel": false,
            "motivo": "Nenhuma tag compatível com o classificador; o resultado EKF continua válido.",
            "hipoteses": []
        })
    } else {
        let mut tags: Vec<_> = snapshot.keys().cloned().collect();
        tags.sort();
        let ranking = classificar_falha_snapshot(&params_base, &snapshot);
        let discriminativo = ranking
            .iter()
            .any(|hipotese| (hipotese.custo_j - ranking[0].custo_j).abs() > 1e-12);
        if discriminativo {
            serde_json::json!({
                "disponivel": true,
                "tags_utilizadas": tags,
                "hipoteses": ranking.iter().take(5).collect::<Vec<_>>()
            })
        } else {
            avisos.push(
                "As tags compatíveis não discriminam as hipóteses; acrescente outros canais medidos."
                    .to_string(),
            );
            serde_json::json!({
                "disponivel": false,
                "motivo": "Diagnóstico não discriminatório: todas as hipóteses têm o mesmo custo com os canais disponíveis.",
                "hipoteses": []
            })
        }
    };

    Ok(Json(serde_json::json!({
        "status": "analisado",
        "resumo": &importacao.resumo,
        "pre_visualizacao": importacao.registros.iter().take(50).collect::<Vec<_>>(),
        "ekf": {
            "n_amostras": n_amostras,
            "folga_rel_estimada": ultimo[0],
            "r_f_estimado": ultimo[1],
            "std_folga_rel": desvios[0],
            "std_r_f": desvios[1],
            "nis_ultimo": nis_ultimo,
            "nis_medio": nis_medio,
            "nis_limite_95_df2": nis_limite,
            "consistencia_95": if nis_medio <= nis_limite { "Dentro do limite de consistência" } else { "Acima do limite: revisar modelo, sensores e covariâncias" },
            "alinhamento_max_s": alinhamento_max,
            "medicoes_sem_par": preparacao.medicoes_sem_par,
            "historico": {
                "pontos_totais": n_amostras,
                "pontos_retornados": n_amostras - inicio,
                "timestamps": preparacao.observacoes[inicio..].iter().map(|obs| &obs.timestamp).collect::<Vec<_>>(),
                "x_hat": &resultado.x_hat[inicio..],
                "std": &resultado.std[inicio..],
                "nis": &resultado.nis[inicio..],
                "z": &resultado.z[inicio..]
            }
        },
        "diagnostico": diagnostico,
        "avisos": avisos
    })))
}

#[derive(Deserialize)]
struct EkfReq {
    n_passos: Option<usize>,
}

async fn ekf_simular_handler(Json(req): Json<EkfReq>) -> Json<sim_core::ekf::ResultadoEkf> {
    let n = req.n_passos.unwrap_or(50);
    let folga_true: Vec<f64> = (0..n)
        .map(|i| 0.002 + 0.007 * (i as f64 / (n - 1) as f64))
        .collect();
    let rf_true = vec![0.0; n];
    let params = Params::default();
    let res = simular_ekf(
        &params,
        &folga_true,
        &rf_true,
        1e-4,
        0.05,
        [1e-7, 1e-10],
        [0.002, 0.0],
        [1e-6, 1e-10],
        42,
    );
    Json(res)
}

#[derive(Deserialize)]
struct TrilhaQuery {
    topico: Option<String>,
}

async fn trilha_modulos_handler(Query(query): Query<TrilhaQuery>) -> Json<serde_json::Value> {
    let mods = trilha_didatica::listar_modulos(query.topico.as_deref());
    Json(serde_json::json!({ "modulos": mods }))
}

async fn trilha_modulo_handler(
    Path(id): Path<String>,
) -> Result<Json<trilha_didatica::ModuloDidatico>, (StatusCode, Json<serde_json::Value>)> {
    match trilha_didatica::obter_modulo(&id) {
        Some(m) => Ok(Json(m.clone())),
        None => Err((
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "erro": format!("Módulo '{}' não encontrado.", id) })),
        )),
    }
}

fn slides_root() -> PathBuf {
    PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../aplicativo/assets/slides"
    ))
}

async fn trilha_slides_handler(
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let modulo = trilha_didatica::obter_modulo(&id).ok_or_else(|| {
        (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "erro": format!("Módulo '{}' não encontrado.", id) })),
        )
    })?;
    let dir = slides_root().join(&id);
    let mut arquivos: Vec<String> = std::fs::read_dir(&dir)
        .map_err(|erro| {
            (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({
                    "erro": format!("Slides não encontrados para '{}': {}", id, erro)
                })),
            )
        })?
        .filter_map(|entrada| entrada.ok())
        .filter_map(|entrada| entrada.file_name().into_string().ok())
        .filter(|nome| nome.ends_with(".png"))
        .collect();
    arquivos.sort();
    if arquivos.is_empty() {
        return Err((
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "erro": format!("Nenhum slide para '{}'.", id) })),
        ));
    }
    let slides: Vec<serde_json::Value> = arquivos
        .iter()
        .enumerate()
        .map(|(indice, nome)| {
            let base = nome.trim_end_matches(".png");
            let audio_rel = format!("audio/{}/{}.mp3", id, base);
            let audio_url = if slides_root().join(&audio_rel).is_file() {
                Some(format!("/slides/{}", audio_rel))
            } else {
                None
            };
            serde_json::json!({
                "pagina": indice + 1,
                "arquivo": nome,
                "url": format!("/slides/{}/{}", id, nome),
                "audio_url": audio_url
            })
        })
        .collect();
    Ok(Json(serde_json::json!({
        "modulo_id": id,
        "titulo": modulo.titulo,
        "total": slides.len(),
        "slides": slides
    })))
}

#[derive(Deserialize)]
struct TrilhaAvaliarReq {
    respostas: std::collections::HashMap<usize, usize>,
}

async fn trilha_avaliar_handler(
    Path(id): Path<String>,
    Json(req): Json<TrilhaAvaliarReq>,
) -> Result<Json<trilha_didatica::AvaliacaoQuiz>, (StatusCode, Json<serde_json::Value>)> {
    match trilha_didatica::avaliar_respostas(&id, &req.respostas) {
        Ok(aval) => Ok(Json(aval)),
        Err(e) => Err((
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "erro": e.to_string() })),
        )),
    }
}

#[derive(Deserialize)]
struct TrilhaProgressoReq {
    respostas_por_modulo:
        std::collections::HashMap<String, std::collections::HashMap<usize, usize>>,
}

async fn trilha_progresso_handler(
    Json(req): Json<TrilhaProgressoReq>,
) -> Json<trilha_didatica::ProgressoTrilha> {
    Json(trilha_didatica::progresso_geral(&req.respostas_por_modulo))
}

async fn curriculo_handler() -> Json<sim_core::curriculo::Curriculo> {
    Json(sim_core::curriculo::obter_curriculo().clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum_test::TestServer;
    use std::collections::HashMap;

    fn app() -> Router {
        let frota = Arc::new(Mutex::new(criar_frota_padrao_offshore(4)));
        let state = AppState {
            frota,
            frotas_salvas: Arc::new(Mutex::new(Vec::new())),
            caminho_frotas: Arc::new(PathBuf::from(".tools/frotas-teste.json")),
        };
        Router::new()
            .route("/api/health", get(health_handler))
            .route(
                "/api/pi/importar/analisar",
                post(pi_importar_analisar_handler),
            )
            .route("/api/frota", get(frota_handler))
            .route("/api/frota/composicao", post(frota_composicao_handler))
            .route(
                "/api/diagnostico/laboratorio",
                post(diagnostico_laboratorio_handler),
            )
            .route("/api/trilha/modulos", get(trilha_modulos_handler))
            .route("/api/trilha/modulos/:id", get(trilha_modulo_handler))
            .route("/api/trilha/modulos/:id/slides", get(trilha_slides_handler))
            .route(
                "/api/trilha/modulos/:id/avaliar",
                post(trilha_avaliar_handler),
            )
            .route("/api/trilha/progresso", post(trilha_progresso_handler))
            .route("/api/curriculo", get(curriculo_handler))
            .nest_service(
                "/renders",
                ServeDir::new(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/../../../figuras_blender/compressores"
                )),
            )
            .nest_service(
                "/vendor",
                ServeDir::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets")),
            )
            .nest_service(
                "/slides",
                ServeDir::new(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/../../../aplicativo/assets/slides"
                )),
            )
            .with_state(state)
    }

    #[tokio::test]
    async fn test_health_usa_versao_do_manifesto() {
        let server = TestServer::new(app()).unwrap();
        let res = server.get("/api/health").await;
        res.assert_status_ok();
        let json = res.json::<serde_json::Value>();
        assert_eq!(json["status"], "ok");
        assert_eq!(json["version"], env!("CARGO_PKG_VERSION"));
        assert_eq!(
            env!("CARGO_PKG_VERSION"),
            include_str!("../../../../VERSION").trim()
        );
    }

    #[tokio::test]
    async fn test_artefatos_blender_sao_servidos_pelo_aplicativo() {
        let server = TestServer::new(app()).unwrap();
        for caminho in [
            "/renders/compressor_zt75_vsd.png",
            "/renders/conjunto_compressor_acessorios.png",
            "/renders/acessorios.png",
            "/renders/compressor_estudio.glb",
            "/renders/compressor_estudio.blend",
            "/vendor/model-viewer.min.js",
            "/vendor/layout-realista.js",
            "/renders/modelos/atlas.glb",
            "/renders/modelos/kaeser.glb",
            "/renders/modelos/ingersoll.glb",
            "/renders/modelos/gardner.glb",
            "/renders/modelos/vaso_pulmao.glb",
            "/renders/modelos/torre_psa.glb",
            "/renders/modelos/filtro.glb",
            "/renders/modelos/secadora_refrigeracao.glb",
            "/renders/modelos/secadora_tambor.glb",
            "/renders/modelos/denair.glb",
            "/renders/modelos/kaishan.glb",
            "/renders/modelos/hanbell.glb",
            "/renders/modelos/elgi.glb",
            "/renders/modelos/hitachi.glb",
            "/renders/modelos/compair.glb",
            "/renders/modelos/boge.glb",
            "/renders/modelos/schulz.glb",
        ] {
            let res = server.get(caminho).await;
            res.assert_status_ok();
            assert!(!res.as_bytes().is_empty(), "arquivo vazio: {caminho}");
        }
        let res = server.get("/renders/nao-existe.png").await;
        res.assert_status_not_found();
    }

    #[tokio::test]
    async fn test_importacao_pi_csv_calcula_ekf_com_dados_do_arquivo() {
        let server = TestServer::new(app()).unwrap();
        let base = simular(&Params::default());
        let conteudo = format!(
            "timestamp,tag,valor\n2026-11-17T10:00:00Z,DT_M_DOT_SECO,{}\n2026-11-17T10:00:00Z,IC_TAC_OUT,{}",
            base.nos[0].m_dot, base.nos[3].t_c
        );
        let res = server
            .post("/api/pi/importar/analisar")
            .json(&serde_json::json!({ "conteudo": conteudo }))
            .await;
        res.assert_status_ok();
        let json = res.json::<serde_json::Value>();
        assert_eq!(json["status"], "analisado");
        assert_eq!(json["resumo"]["registros_validos"], 2);
        assert_eq!(json["ekf"]["n_amostras"], 1);
        assert_eq!(json["diagnostico"]["disponivel"], false);
        let z = json["ekf"]["historico"]["z"][0].as_array().unwrap();
        assert!((z[0].as_f64().unwrap() - base.nos[0].m_dot).abs() < 1e-12);
        assert!((z[1].as_f64().unwrap() - (base.nos[3].t_c + 273.15)).abs() < 1e-9);
        assert!(!json.to_string().contains("Operação Segura"));
    }

    #[tokio::test]
    async fn test_importacao_pi_json_mapeia_aliases_e_diagnostica() {
        let server = TestServer::new(app()).unwrap();
        let base = simular(&Params::default());
        let conteudo = serde_json::json!([
            {"timestamp":"2026-11-17T10:00:00Z","tag":"Planta.Flow","valor":base.nos[0].m_dot},
            {"timestamp":"2026-11-17T10:00:00Z","tag":"Planta.Temp","valor":base.nos[3].t_c},
            {"timestamp":"2026-11-17T10:00:00Z","tag":"CMP01:LP_TDISC","valor":base.nos[2].t_c},
            {"timestamp":"2026-11-17T10:00:00Z","tag":"CMP01:LP_PSUC","valor":base.nos[1].p_bar}
        ]);
        let res = server
            .post("/api/pi/importar/analisar")
            .json(&serde_json::json!({
                "conteudo": conteudo.to_string(),
                "aliases": {"Planta.Flow":"DT_M_DOT_SECO", "Planta.Temp":"IC_TAC_OUT"}
            }))
            .await;
        res.assert_status_ok();
        let json = res.json::<serde_json::Value>();
        assert_eq!(json["resumo"]["registros_validos"], 4);
        assert_eq!(json["diagnostico"]["disponivel"], true);
        assert!(!json["diagnostico"]["hipoteses"]
            .as_array()
            .unwrap()
            .is_empty());
        assert_eq!(
            json["diagnostico"]["tags_utilizadas"][0],
            "IMPORTADO:LP_PSUC"
        );
    }

    #[tokio::test]
    async fn test_importacao_pi_marca_diagnostico_nao_discriminatorio() {
        let server = TestServer::new(app()).unwrap();
        let base = simular(&Params::default());
        let conteudo = serde_json::json!([
            {"timestamp":"2026-11-17T10:00:00Z","tag":"DT_M_DOT_SECO","valor":base.nos[0].m_dot},
            {"timestamp":"2026-11-17T10:00:00Z","tag":"IC_TAC_OUT","valor":base.nos[3].t_c},
            {"timestamp":"2026-11-17T10:00:00Z","tag":"ELE_VL","valor":4160.0}
        ]);
        let res = server
            .post("/api/pi/importar/analisar")
            .json(&serde_json::json!({ "conteudo": conteudo.to_string() }))
            .await;
        res.assert_status_ok();
        let json = res.json::<serde_json::Value>();
        assert_eq!(json["diagnostico"]["disponivel"], false);
        assert!(json["diagnostico"]["motivo"]
            .as_str()
            .unwrap()
            .contains("não discriminatório"));
    }

    #[tokio::test]
    async fn test_importacao_pi_rejeita_canal_ausente() {
        let server = TestServer::new(app()).unwrap();
        let res = server
            .post("/api/pi/importar/analisar")
            .json(&serde_json::json!({
                "conteudo": "timestamp,tag,valor\n2026-11-17T10:00:00Z,DT_M_DOT_SECO,0.2"
            }))
            .await;
        assert_eq!(res.status_code(), StatusCode::UNPROCESSABLE_ENTITY);
        let json = res.json::<serde_json::Value>();
        assert!(json["erro"].as_str().unwrap().contains("IC_TAC_OUT"));
        assert_eq!(json["resumo"]["registros_validos"], 1);
    }

    #[tokio::test]
    async fn test_frota_composicao_quantidades() {
        let server = TestServer::new(app()).unwrap();
        let res = server
            .post("/api/frota/composicao")
            .json(&serde_json::json!({
                "id": "",
                "nome": "Frota API 2+1",
                "unidades": [
                    { "modelo_id": "atlas_zt75_vsd_10_4", "quantidade": 2, "setpoint_bar": 8.4 },
                    { "modelo_id": "gardner_ultima_u75", "quantidade": 1, "setpoint_bar": 8.6 }
                ],
                "setpoint_bar": 8.6,
                "demanda_m3_min": 20.0,
                "qualidade_requerida": "ISO 8573-1 Classe 0",
                "controlador_comum": true,
                "retencao_individual": true,
                "isolamento_individual": true,
                "protecao_individual": true
            }))
            .await;
        res.assert_status_ok();
        let json = res.json::<serde_json::Value>();
        assert_eq!(json["total_unidades"], 3);
        assert_eq!(json["painel"].as_array().unwrap().len(), 3);
        assert_eq!(json["dimensionamento"]["filosofia_operacao"], "3 de 3");
        assert_eq!(json["dimensionamento"]["unidades_em_servico"], 3);
        assert!((json["validacao"]["fad_total_m3_min"].as_f64().unwrap() - 35.9).abs() < 1e-9);

        let consulta = server.get("/api/frota").await;
        consulta.assert_status_ok();
        let monitoramento = consulta.json::<serde_json::Value>();
        assert_eq!(monitoramento["total_unidades"], 3);
        assert_eq!(monitoramento["painel"].as_array().unwrap().len(), 3);
    }

    #[tokio::test]
    async fn test_laboratorio_api_usa_falha_e_severidade() {
        let server = TestServer::new(app()).unwrap();
        let executar = |severidade: f64| {
            server
                .post("/api/diagnostico/laboratorio")
                .json(&serde_json::json!({
                    "mecanismo_id": "filtro_admissao",
                    "severidade": severidade
                }))
        };
        let leve = executar(0.25).await.json::<serde_json::Value>();
        let severa = executar(0.75).await.json::<serde_json::Value>();
        assert!(leve.get("erro").is_none());
        assert_eq!(leve["mecanismo"]["id"], "filtro_admissao");
        assert!(severa["kpi_falha"].as_f64().unwrap() > leve["kpi_falha"].as_f64().unwrap());
        assert!(!leve["hipoteses"].as_array().unwrap().is_empty());
        assert!(
            leve["hipoteses"][0]["contribuicoes"]
                .as_array()
                .unwrap()
                .len()
                >= 8
        );
    }

    #[tokio::test]
    async fn test_laboratorio_api_rejeita_mecanismo_desconhecido() {
        let server = TestServer::new(app()).unwrap();
        let res = server
            .post("/api/diagnostico/laboratorio")
            .json(&serde_json::json!({
                "mecanismo_id": "nao_existe",
                "severidade": 0.5
            }))
            .await;
        res.assert_status_ok();
        let json = res.json::<serde_json::Value>();
        assert!(json["erro"].as_str().unwrap().contains("nao_existe"));
        assert!(json["hipoteses"].as_array().unwrap().is_empty());
    }

    #[tokio::test]
    async fn test_trilha_get_modulos_retorna_cinco() {
        let server = TestServer::new(app()).unwrap();
        let res = server.get("/api/trilha/modulos").await;
        res.assert_status_ok();
        let json = res.json::<serde_json::Value>();
        let modulos = json["modulos"].as_array().expect("modulos deve ser array");
        assert_eq!(modulos.len(), 5);
    }

    #[tokio::test]
    async fn test_trilha_get_modulos_filtra_topico() {
        let server = TestServer::new(app()).unwrap();
        let res = server
            .get("/api/trilha/modulos")
            .add_query_param("topico", "anatomia")
            .await;
        res.assert_status_ok();
        let json = res.json::<serde_json::Value>();
        let modulos = json["modulos"].as_array().unwrap();
        assert_eq!(modulos.len(), 2);
        assert!(modulos.iter().all(|m| m["topico"] == "anatomia"));
    }

    #[tokio::test]
    async fn test_trilha_get_modulo_existente() {
        let server = TestServer::new(app()).unwrap();
        let res = server.get("/api/trilha/modulos/anatomia_rotores").await;
        res.assert_status_ok();
        let m = res.json::<trilha_didatica::ModuloDidatico>();
        assert_eq!(m.id, "anatomia_rotores");
        assert_eq!(m.quiz.len(), 2);
    }

    #[tokio::test]
    async fn test_trilha_slides_modulo_existente() {
        let server = TestServer::new(app()).unwrap();
        let res = server
            .get("/api/trilha/modulos/anatomia_rotores/slides")
            .await;
        res.assert_status_ok();
        let json = res.json::<serde_json::Value>();
        assert!(json["total"].as_u64().unwrap() > 0);
        assert_eq!(json["modulo_id"], "anatomia_rotores");
        let url = json["slides"][0]["url"].as_str().unwrap();
        assert!(url.starts_with("/slides/anatomia_rotores/"));
        assert!(url.ends_with(".png"));
        let audio = json["slides"][0]["audio_url"].as_str().unwrap();
        assert!(audio.starts_with("/slides/audio/anatomia_rotores/"));
        assert!(audio.ends_with(".mp3"));
    }

    #[tokio::test]
    async fn test_trilha_slides_modulo_inexistente() {
        let server = TestServer::new(app()).unwrap();
        let res = server.get("/api/trilha/modulos/nao_existe/slides").await;
        res.assert_status_not_found();
    }

    #[tokio::test]
    async fn test_slide_estatico_e_servido() {
        let server = TestServer::new(app()).unwrap();
        let res = server.get("/slides/anatomia_rotores/slide-007.png").await;
        res.assert_status_ok();
        assert!(res.headers().get("content-type").is_some());
    }

    #[tokio::test]
    async fn test_retrato_luma_estatico() {
        let server = TestServer::new(app()).unwrap();
        let res = server.get("/slides/narradora/luma_frente.png").await;
        res.assert_status_ok();
        let ct = res.headers().get("content-type").unwrap().to_str().unwrap();
        assert!(ct.starts_with("image/"));
    }

    #[tokio::test]
    async fn test_visemas_estaticos_cobrem_cinco_modulos() {
        let server = TestServer::new(app()).unwrap();
        let res = server.get("/slides/visemas.json").await;
        res.assert_status_ok();
        let json = res.json::<serde_json::Value>();
        assert_eq!(json.as_object().unwrap().len(), 5);
        assert!(
            json["anatomia_rotores"]["slide-007"]
                .as_array()
                .unwrap()
                .len()
                > 10
        );
    }

    #[tokio::test]
    async fn test_audio_narracao_estatico() {
        let server = TestServer::new(app()).unwrap();
        let res = server
            .get("/slides/audio/anatomia_rotores/slide-007.mp3")
            .await;
        res.assert_status_ok();
        assert!(res.headers().get("content-type").is_some());
    }

    #[tokio::test]
    async fn test_narracao_estatica_cobre_cinco_modulos() {
        let server = TestServer::new(app()).unwrap();
        let res = server.get("/slides/narracao.json").await;
        res.assert_status_ok();
        let json = res.json::<serde_json::Value>();
        let mapa = json.as_object().unwrap();
        assert_eq!(mapa.len(), 5);
        let total: usize = mapa
            .values()
            .map(|lista| lista.as_array().map(|a| a.len()).unwrap_or(0))
            .sum();
        assert_eq!(total, 54);
    }

    #[tokio::test]
    async fn test_trilha_get_modulo_inexistente() {
        let server = TestServer::new(app()).unwrap();
        let res = server.get("/api/trilha/modulos/nao_existe").await;
        res.assert_status_not_found();
    }

    #[tokio::test]
    async fn test_trilha_avaliar_respostas() {
        let server = TestServer::new(app()).unwrap();
        let mut respostas = HashMap::new();
        respostas.insert(0, 1);
        respostas.insert(1, 1);
        let res = server
            .post("/api/trilha/modulos/anatomia_rotores/avaliar")
            .json(&serde_json::json!({ "respostas": respostas }))
            .await;
        res.assert_status_ok();
        let aval = res.json::<trilha_didatica::AvaliacaoQuiz>();
        assert_eq!(aval.acertos, 2);
        assert!(aval.aprovado);
    }

    #[tokio::test]
    async fn test_trilha_avaliar_modulo_inexistente() {
        let server = TestServer::new(app()).unwrap();
        let res = server
            .post("/api/trilha/modulos/inexistente/avaliar")
            .json(&serde_json::json!({ "respostas": {} }))
            .await;
        res.assert_status_not_found();
    }

    #[tokio::test]
    async fn test_trilha_progresso() {
        let server = TestServer::new(app()).unwrap();
        let res = server
            .post("/api/trilha/progresso")
            .json(&serde_json::json!({ "respostas_por_modulo": {} }))
            .await;
        res.assert_status_ok();
        let prog = res.json::<trilha_didatica::ProgressoTrilha>();
        assert_eq!(prog.total_modulos, 5);
        assert_eq!(prog.concluidos, 0);
    }

    #[tokio::test]
    async fn test_curriculo_retorna_tres_trilhas() {
        let server = TestServer::new(app()).unwrap();
        let res = server.get("/api/curriculo").await;
        res.assert_status_ok();
        let json = res.json::<serde_json::Value>();
        assert_eq!(json["trilhas"].as_array().unwrap().len(), 3);
        assert_eq!(json["trilhas"][0]["id"], "T1");
        assert_eq!(json["trilhas"][2]["modulos"].as_array().unwrap().len(), 9);
    }
}

async fn index_handler() -> Html<&'static str> {
    Html(
        r#"<!DOCTYPE html>
<html lang="pt-BR">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Gêmeo Digital & Treinamento PI — Compressor Offshore (Rust 2.0)</title>
    <script src="https://cdn.tailwindcss.com"></script>
    <script src="https://cdn.jsdelivr.net/npm/chart.js"></script>
    <script type="module" src="/vendor/model-viewer.min.js"></script>
    <script src="/vendor/layout-realista.js"></script>
    <style>
        :root {
            --bg-body: #0b1329;
            --bg-card: #1e293b;
            --border-color: #334155;
            --text-main: #f8fafc;
            --text-muted: #94a3b8;
            --bg-sidebar: #0f172a;
            --bg-input: #0f172a;
            --chart-grid: #334155;
        }

        /* --- TEMA CLARO (WCAG AA compliant) --- */
        html.theme-light {
            --bg-body: #f8fafc;
            --bg-card: #ffffff;
            --border-color: #94a3b8;
            --text-main: #0f172a;
            --text-muted: #334155;
            --bg-sidebar: #ffffff;
            --bg-input: #ffffff;
            --chart-grid: #e2e8f0;
        }

        html.theme-light body {
            background-color: #f8fafc;
            color: #0f172a;
        }

        html.theme-light aside {
            background-color: #ffffff !important;
            border-color: #cbd5e1 !important;
        }

        html.theme-light .card {
            background-color: #ffffff !important;
            border-color: #cbd5e1 !important;
            box-shadow: 0 1px 3px 0 rgba(0, 0, 0, 0.06);
        }

        html.theme-light details.card {
            background-color: #ffffff !important;
            border: 1.5px solid #cbd5e1 !important;
            box-shadow: 0 2px 4px rgba(0, 0, 0, 0.05) !important;
        }

        html.theme-light summary {
            color: #0f172a !important;
            background-color: #f1f5f9 !important;
            padding: 8px 12px !important;
            border-radius: 6px !important;
            font-weight: 700 !important;
        }

        html.theme-light label {
            color: #1e293b !important;
            font-weight: 600 !important;
        }

        html.theme-light .text-white {
            color: #0f172a !important;
        }

        html.theme-light .text-slate-200 {
            color: #0f172a !important;
            font-weight: 700 !important;
        }

        html.theme-light .text-slate-300 {
            color: #1e293b !important;
            font-weight: 600 !important;
        }

        html.theme-light .text-slate-400 {
            color: #334155 !important;
            font-weight: 600 !important;
        }

        html.theme-light .text-slate-500 {
            color: #475569 !important;
        }

        /* Cores semânticas ajustadas para fundo claro (Ratio > 5.5:1) */
        html.theme-light .text-blue-400 { color: #1d4ed8 !important; }
        html.theme-light .text-emerald-400 { color: #166534 !important; }
        html.theme-light .text-amber-400, html.theme-light .text-yellow-400 { color: #92400e !important; }
        html.theme-light .text-indigo-300 { color: #3730a3 !important; }
        html.theme-light .text-purple-300,
        html.theme-light .text-purple-200 { color: #6b21a8 !important; }
        html.theme-light .text-cyan-300 { color: #155e75 !important; }
        html.theme-light .text-blue-300 { color: #1e40af !important; }
        html.theme-light .text-emerald-300 { color: #166534 !important; }
        html.theme-light .text-amber-300 { color: #92400e !important; }
        html.theme-light .text-red-300 { color: #991b1b !important; }
        html.theme-light .text-emerald-200 { color: #166534 !important; }
        html.theme-light .text-cyan-200 { color: #155e75 !important; }
        html.theme-light .text-violet-200 { color: #5b21b6 !important; }
        html.theme-light .text-sky-400 { color: #075985 !important; }
        html.theme-light .text-blue-500 { color: #1d4ed8 !important; }
        html.theme-light button.bg-cyan-700,
        html.theme-light button.bg-cyan-700 *,
        html.theme-light button.bg-cyan-600,
        html.theme-light button.bg-cyan-600 *,
        html.theme-light button.bg-indigo-700,
        html.theme-light button.bg-indigo-700 *,
        html.theme-light button.bg-indigo-600,
        html.theme-light button.bg-indigo-600 *,
        html.theme-light button.bg-violet-800,
        html.theme-light button.bg-violet-800 *,
        html.theme-light button.bg-violet-700,
        html.theme-light button.bg-violet-700 *,
        html.theme-light button.bg-red-800,
        html.theme-light button.bg-red-800 *,
        html.theme-light button.bg-red-700,
        html.theme-light button.bg-red-700 *,
        html.theme-light button.bg-emerald-700,
        html.theme-light button.bg-emerald-700 * { color: #ffffff !important; }
        html.theme-light .text-purple-400 { color: #7e22ce !important; }
        html.theme-light .text-red-400 { color: #b91c1c !important; }
        html.theme-light .text-cyan-400 { color: #0e7490 !important; }

        html.theme-light .bg-slate-950,
        html.theme-light .bg-slate-900,
        html.theme-light .bg-slate-900\/80,
        html.theme-light .bg-slate-900\/90,
        html.theme-light .bg-slate-800,
        html.theme-light .bg-slate-800\/80,
        html.theme-light .bg-slate-800\/60,
        html.theme-light .bg-slate-800\/90 {
            background-color: #f1f5f9 !important;
            border-color: #cbd5e1 !important;
        }

        html.theme-light button.bg-emerald-700,
        html.theme-light button.bg-emerald-700 * {
            color: #ffffff !important;
        }

        html.theme-light input[type="text"],
        html.theme-light input[type="number"],
        html.theme-light select,
        html.theme-light textarea {
            background-color: #ffffff !important;
            color: #0f172a !important;
            border: 1.5px solid #94a3b8 !important;
            font-weight: 700 !important;
        }

        html.theme-light border-slate-800,
        html.theme-light border-slate-700 {
            border-color: #cbd5e1 !important;
        }

        html.theme-light .kpi-card {
            background: #ffffff !important;
            border: 1px solid #cbd5e1 !important;
            border-left: 4px solid #2563eb !important;
            box-shadow: 0 1px 3px 0 rgba(0, 0, 0, 0.05);
        }

        html.theme-light .kpi-label {
            color: #334155 !important;
            font-weight: 700;
        }

        html.theme-light .kpi-value {
            color: #0f172a !important;
            font-weight: 800;
        }

        html.theme-light .fleet-card {
            background: #ffffff !important;
            box-shadow: 0 1px 3px 0 rgba(0, 0, 0, 0.05);
        }

        /* Botões com fundo escuro preservam texto branco no tema claro */
        #btn-toggle-treino,
        #btn-toggle-treino *,
        html.theme-light button.bg-purple-700,
        html.theme-light button.bg-purple-700 *,
        html.theme-light button.bg-purple-600,
        html.theme-light button.bg-purple-600 *,
        html.theme-light button.bg-blue-600,
        html.theme-light button.bg-blue-600 *,
        html.theme-light button.bg-slate-700,
        html.theme-light button.bg-slate-700 *,
        html.theme-light button.bg-emerald-600,
        html.theme-light button.bg-emerald-600 *,
        html.theme-light button.bg-red-600,
        html.theme-light button.bg-red-600 *,
        html.theme-light .tab-btn.active,
        html.theme-light .tab-btn.active *,
        html.theme-light .theme-btn.active,
        html.theme-light .theme-btn.active *,
        html.theme-light .subtab-btn.active,
        html.theme-light .subtab-btn.active * {
            color: #ffffff !important;
            background-color: #2563eb !important;
        }

        /* Sidebar específica no tema claro */
        html.theme-light aside {
            background-color: #ffffff !important;
            border-right: 1.5px solid #cbd5e1 !important;
        }
        html.theme-light aside .text-slate-400 { color: #334155 !important; }
        html.theme-light aside .text-slate-500 { color: #475569 !important; }
        html.theme-light aside select { background-color: #ffffff !important; color: #0f172a !important; border-color: #94a3b8 !important; }

        /* Contraste aprimorado no tema escuro */
        aside .text-slate-400 { color: #94a3b8 !important; }
        aside .text-slate-500 { color: #cbd5e1 !important; }
        .text-[10px].bg-orange-600 { background-color: #c2410c !important; color: #ffffff !important; }

        body { background-color: var(--bg-body); color: var(--text-main); font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif; transition: background-color 0.2s, color 0.2s; }
        .mono { font-family: 'JetBrains Mono', 'Fira Code', 'Courier New', monospace; font-size: 0.9em; }
        .card { background-color: var(--bg-card); border: 1px solid var(--border-color); border-radius: 0.75rem; transition: background-color 0.2s, border-color 0.2s; }
        aside { background-color: var(--bg-sidebar); border-color: var(--border-color); }
        .tab-btn.active { background-color: #2563eb; color: #ffffff; font-weight: 600; border-bottom: 2px solid #60a5fa; }
        .subtab-btn.active { background-color: #2563eb; color: #ffffff !important; font-weight: 600; }
        
        /* Badges de Alarme ISA 18.2 */
        .badge-normal  { background:#064e3b; color:#a7f3d0; padding:2px 8px; border-radius:9999px; font-size:0.75rem; font-weight:600; border:1px solid #059669; }
        .badge-alerta  { background:#78350f; color:#fde68a; padding:2px 8px; border-radius:9999px; font-size:0.75rem; font-weight:600; border:1px solid #d97706; }
        .badge-trip    { background:#7f1d1d; color:#fecaca; padding:2px 8px; border-radius:9999px; font-size:0.75rem; font-weight:600; border:1px solid #dc2626; }
        .badge-rust    { background:#9a3412 !important; color:#ffffff !important; }

        /* KPI Card */
        .kpi-card { background: var(--bg-card); border-left: 4px solid #3b82f6; border-radius: 8px; padding: 14px 18px; border-top: 1px solid var(--border-color); border-right: 1px solid var(--border-color); border-bottom: 1px solid var(--border-color); }
        .kpi-label { font-size: 0.75rem; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em; font-weight: 600; }
        .kpi-value { font-size: 1.75rem; font-weight: 700; color: var(--text-main); line-height: 1.1; margin-top: 4px; }
        .kpi-delta { font-size: 0.78rem; margin-top: 4px; }

        /* Fleet Cards */
        .fleet-card { border-radius:10px; padding:16px 20px; border:2px solid var(--border-color); background:var(--bg-card); transition: transform 0.15s; }
        .fleet-card:hover { transform: translateY(-2px); }
        .fleet-card-ok { border-color:#059669; }
        .fleet-card-warn { border-color:#d97706; }
        .fleet-card-crit { border-color:#dc2626; }

        .fase-header { background:linear-gradient(90deg,#1e3a8a,#2563eb); color:white; padding:8px 16px; border-radius:6px; font-weight:700; font-size:0.95rem; margin:14px 0 8px 0; }
        .progress-bar-outer { background:var(--border-color); border-radius:6px; height:12px; overflow:hidden; }
        .progress-bar-inner { height:100%; border-radius:6px; transition:width 0.3s; }
        
        .theme-btn.active { background-color: #2563eb; color: #ffffff; }

        :root { --canvas-bg: #020617; --canvas-text: #f8fafc; }
        html.theme-light { --canvas-bg: #e2e8f0; --canvas-text: #1e293b; }
        html.theme-soft-light {
            --bg-body: #e9e7e0;
            --bg-card: #f3f1ea;
            --border-color: #b9b8ae;
            --text-main: #303633;
            --text-muted: #59635d;
            --bg-sidebar: #dfded6;
            --bg-input: #f6f4ed;
            --chart-grid: #c9c8bd;
            --canvas-bg: #d9ddd7;
            --canvas-text: #303633;
        }
        html.theme-soft-light body { background-color: #e9e7e0; color: #303633; }
        html.theme-soft-light aside,
        html.theme-soft-light .card,
        html.theme-soft-light .kpi-card,
        html.theme-soft-light .fleet-card,
        html.theme-soft-light details.card {
            background-color: #f3f1ea !important;
            border-color: #b9b8ae !important;
            box-shadow: 0 1px 3px rgba(48, 54, 51, 0.05);
        }
        html.theme-soft-light aside { background-color: #dfded6 !important; }
        html.theme-soft-light .bg-slate-950,
        html.theme-soft-light .bg-slate-900,
        html.theme-soft-light .bg-slate-900\/50,
        html.theme-soft-light .bg-slate-900\/60,
        html.theme-soft-light .bg-slate-900\/70,
        html.theme-soft-light .bg-slate-900\/80,
        html.theme-soft-light .bg-slate-900\/90,
        html.theme-soft-light .bg-slate-800,
        html.theme-soft-light .bg-slate-800\/60,
        html.theme-soft-light .bg-slate-800\/80,
        html.theme-soft-light .bg-slate-800\/90 {
            background-color: #e5e4dc !important;
            border-color: #b9b8ae !important;
        }
        html.theme-soft-light input[type="text"],
        html.theme-soft-light input[type="number"],
        html.theme-soft-light select,
        html.theme-soft-light textarea {
            background-color: #f6f4ed !important;
            color: #303633 !important;
            border-color: #a9aa9f !important;
        }
        html.theme-soft-light .text-white,
        html.theme-soft-light .text-slate-200,
        html.theme-soft-light .text-slate-300 { color: #303633 !important; }
        html.theme-soft-light .text-slate-400,
        html.theme-soft-light .text-slate-500 { color: #59635d !important; }
        html.theme-soft-light summary { background-color: #e5e4dc !important; color: #303633 !important; }
        html.theme-light #subview-pi-import .text-cyan-300,
        html.theme-soft-light #subview-pi-import .text-cyan-300 { color: #155e75 !important; }
        html.theme-light #subview-pi-import .text-emerald-200,
        html.theme-soft-light #subview-pi-import .text-emerald-200 { color: #166534 !important; }
        html.theme-light #subview-pi-import .text-amber-200,
        html.theme-light #subview-pi-import .text-amber-300,
        html.theme-soft-light #subview-pi-import .text-amber-200,
        html.theme-soft-light #subview-pi-import .text-amber-300 { color: #78350f !important; }
        html.theme-light #subview-pi-import .text-red-200,
        html.theme-soft-light #subview-pi-import .text-red-200 { color: #991b1b !important; }
        html.theme-soft-light .tab-btn.active,
        html.theme-soft-light .theme-btn.active,
        html.theme-soft-light .subtab-btn.active { background-color: #4f665f !important; color: #ffffff !important; }

        html.theme-soft-dark {
            --bg-body: #252c2d;
            --bg-card: #313a3b;
            --border-color: #535e5d;
            --text-main: #dce3df;
            --text-muted: #aeb9b3;
            --bg-sidebar: #282f30;
            --bg-input: #293233;
            --chart-grid: #4b5755;
            --canvas-bg: #222a2b;
            --canvas-text: #dce3df;
        }
        html.theme-soft-dark aside,
        html.theme-soft-dark .card,
        html.theme-soft-dark .kpi-card,
        html.theme-soft-dark .fleet-card,
        html.theme-soft-dark details.card { background-color: #313a3b !important; border-color: #535e5d !important; }
        html.theme-soft-dark aside { background-color: #282f30 !important; }
        html.theme-soft-dark .bg-slate-950,
        html.theme-soft-dark .bg-slate-900,
        html.theme-soft-dark .bg-slate-900\/50,
        html.theme-soft-dark .bg-slate-900\/60,
        html.theme-soft-dark .bg-slate-900\/70,
        html.theme-soft-dark .bg-slate-900\/80,
        html.theme-soft-dark .bg-slate-900\/90,
        html.theme-soft-dark .bg-slate-800,
        html.theme-soft-dark .bg-slate-800\/60,
        html.theme-soft-dark .bg-slate-800\/80,
        html.theme-soft-dark .bg-slate-800\/90 { background-color: #293233 !important; border-color: #535e5d !important; }
        html.theme-soft-dark input[type="text"],
        html.theme-soft-dark input[type="number"],
        html.theme-soft-dark select,
        html.theme-soft-dark textarea { background-color: #293233 !important; color: #dce3df !important; border-color: #65716e !important; }
        html.theme-soft-dark .text-white,
        html.theme-soft-dark .text-slate-200 { color: #dce3df !important; }
        html.theme-soft-dark .text-slate-300 { color: #d5ddd8 !important; }
        html.theme-soft-dark .text-slate-400,
        html.theme-soft-dark .text-slate-500 { color: #aeb9b3 !important; }
        html.theme-soft-dark .text-slate-600 { color: #9aa8a2 !important; }
        html.theme-soft-dark .text-purple-400 { color: #d8b4fe !important; }
        html.theme-soft-dark .text-red-400 { color: #fca5a5 !important; }
        html.theme-soft-dark .text-violet-400 { color: #c4b5fd !important; }
        html.theme-soft-dark .text-blue-500 { color: #93c5fd !important; }
        html.theme-soft-dark button.bg-emerald-600 { background-color: #047857 !important; }
        html.theme-soft-dark button.bg-emerald-700,
        html.theme-soft-dark button.bg-emerald-700 *,
        html.theme-soft-dark button.bg-emerald-600,
        html.theme-soft-dark button.bg-emerald-600 *,
        html.theme-soft-dark button.bg-red-700,
        html.theme-soft-dark button.bg-red-700 *,
        html.theme-soft-dark button.bg-red-800,
        html.theme-soft-dark button.bg-red-800 *,
        html.theme-soft-dark button.bg-cyan-700,
        html.theme-soft-dark button.bg-cyan-700 *,
        html.theme-soft-dark button.bg-indigo-700,
        html.theme-soft-dark button.bg-indigo-700 *,
        html.theme-soft-dark button.bg-violet-800,
        html.theme-soft-dark button.bg-violet-800 * { color: #ffffff !important; }
        html.theme-soft-dark button.bg-blue-600,
        html.theme-soft-dark button.bg-blue-600 *,
        html.theme-soft-dark button.bg-emerald-600,
        html.theme-soft-dark button.bg-emerald-600 *,
        html.theme-soft-dark button.bg-purple-600,
        html.theme-soft-dark button.bg-purple-600 *,
        html.theme-soft-dark button.bg-red-600,
        html.theme-soft-dark button.bg-red-600 *,
        html.theme-soft-dark button.bg-cyan-700,
        html.theme-soft-dark button.bg-cyan-700 * { color: #ffffff !important; }
        html.theme-soft-dark .tab-btn.active,
        html.theme-soft-dark .theme-btn.active,
        html.theme-soft-dark .subtab-btn.active { background-color: #4f665f !important; color: #ffffff !important; }

        /* --- Acessibilidade e layout responsivo --- */
        html body .fase-projeto.bg-cyan-900\/60 { color: #ffffff !important; }
        html.theme-light .bg-cyan-950 { background-color: #e0f2fe !important; border-color: #0e7490 !important; }
        html.theme-light .bg-cyan-950\/50 { background-color: #ecfeff !important; border-color: #67e8f9 !important; }
        html.theme-light .bg-emerald-950\/30,
        html.theme-light .bg-emerald-950\/50,
        html.theme-light .bg-emerald-950\/60 { background-color: #ecfdf5 !important; border-color: #6ee7b7 !important; }
        html.theme-light .bg-violet-950\/50 { background-color: #f5f3ff !important; border-color: #c4b5fd !important; }
        html.theme-light .bg-red-950\/50,
        html.theme-light .bg-red-950\/60,
        html.theme-light .bg-red-950\/80 { background-color: #fef2f2 !important; border-color: #fca5a5 !important; }
        html.theme-light .bg-amber-950\/30 { background-color: #fffbeb !important; border-color: #fcd34d !important; }
        html.theme-light .text-cyan-100 { color: #155e75 !important; }
        html.theme-light .text-violet-300 { color: #5b21b6 !important; }
        html.theme-light .text-violet-400 { color: #5b21b6 !important; }
        html.theme-light .text-red-200 { color: #991b1b !important; }
        html.theme-light .text-amber-200 { color: #92400e !important; }
        .skip-link {
            position: absolute; left: -9999px; top: 0; z-index: 200;
            background: #2563eb; color: #fff; padding: 10px 16px;
            border-radius: 0 0 8px 0; font-weight: 700; text-decoration: none;
        }
        .skip-link:focus { left: 0; }
        :focus-visible { outline: 2px solid #2563eb; outline-offset: 2px; }
        html.theme-soft-dark :focus-visible { outline-color: #93c5fd; }

        /* Sidebar vira gaveta abaixo de 1280 px (xl) */
        @media (max-width: 1279px) {
            #sidebar {
                position: fixed; top: 0; bottom: 0; left: 0; z-index: 60;
                width: 20rem; max-height: 100vh;
                transform: translateX(-100%);
                transition: transform 0.2s ease;
                box-shadow: 8px 0 24px rgba(0, 0, 0, 0.25);
            }
            body.sidebar-open #sidebar { transform: translateX(0); }
            body.sidebar-open { overflow: hidden; }
            main { padding: 1rem !important; }
        }
    </style>
</head>
<body class="flex min-h-screen">
    <a href='#conteudo' class="skip-link">Pular para o conteúdo</a>
    <div id="sidebar-backdrop" class="hidden fixed inset-0 bg-black/50 z-50 xl:hidden" onclick="toggleSidebar(false)"></div>

    <!-- SIDEBAR OPERACIONAL -->
    <aside id="sidebar" class="w-80 bg-slate-900 border-r border-slate-800 p-5 flex flex-col justify-between shrink-0 overflow-y-auto max-h-screen relative" aria-label="Controles do ativo e ponto de operação">
        <button id="sidebar-close" onclick="toggleSidebar(false)" class="xl:hidden absolute top-2 right-2 text-slate-400 hover:text-white text-lg leading-none p-2" aria-label="Fechar menu lateral">✕</button>
        <div class="space-y-6">
            <div>
                <div class="flex items-center gap-2 mb-1">
                    <span class="text-2xl">🌀</span>
                    <span class="font-bold text-lg text-white">Digital Twin 2.0</span>
                    <span class="badge-rust text-[10px] font-mono px-1.5 py-0.5 rounded font-bold">RUST</span>
                </div>
                <div class="text-xs text-slate-400">FPSO Compression Fleet · API 619</div>
            </div>

            <!-- Seletor de Ativo Principal -->
            <div class="bg-slate-800/80 p-3 rounded-lg border border-slate-700">
                <label class="text-xs font-semibold text-slate-400 uppercase tracking-wider block mb-1">🔧 Ativo Selecionado</label>
                <select id="sel-ativo" onchange="selecionarAtivo()" aria-label="Ativo selecionado" class="w-full bg-slate-900 border border-slate-700 rounded px-2.5 py-1.5 text-sm font-medium text-white focus:outline-none focus:border-blue-500">
                    <option value="CMP-01">CMP-01A (Principal)</option>
                    <option value="CMP-02">CMP-01B (Principal)</option>
                    <option value="CMP-03">CMP-01C (Standby Ativo)</option>
                    <option value="CMP-04">CMP-01D (Reserva Fria)</option>
                </select>
                <div class="mt-2 flex justify-between items-center text-xs font-mono">
                    <span class="text-slate-400">Health Index:</span>
                    <span id="side-hi" class="text-emerald-400 font-bold">98.0%</span>
                </div>
            </div>

            <!-- Botão Modo Treinamento -->
            <button onclick="toggleModoTreinamento()" id="btn-toggle-treino" class="w-full bg-purple-700 hover:bg-purple-600 text-white text-xs font-bold py-2.5 px-4 rounded-lg flex items-center justify-center gap-2 transition shadow">
                <span>🎓</span> <span id="lbl-btn-treino">Entrar no Modo Treinamento</span>
            </button>

            <!-- Ponto de Operação Offshore -->
            <div class="space-y-3 pt-2 border-t border-slate-800 text-xs">
                <div class="font-bold text-slate-300 uppercase tracking-wider flex justify-between items-center">
                    <span>⚙️ Ponto de Operação</span>
                </div>

                <!-- Setpoint de Pressão da Rede -->
                <div class="bg-slate-800/60 p-2 rounded border border-blue-900/60">
                    <div class="flex justify-between text-slate-300 font-semibold mb-1">
                        <span>🎯 Pressão de Setpoint (P_set):</span>
                        <span id="v-pset" class="text-blue-400 font-mono font-bold">8.1 bar</span>
                    </div>
                    <input type="range" id="sl-pset" min="4.0" max="12.0" value="8.1" step="0.1" oninput="atualizarPSet()" class="w-full accent-blue-500">
                    <div class="flex justify-between text-[10px] text-slate-500 font-mono mt-0.5">
                        <span>Razão π: <b id="v-pi-calc" class="text-slate-300">8.00</b></span>
                        <span>P_amb: <b id="v-pamb-txt" class="text-slate-300">1.013 bar</b></span>
                    </div>
                </div>

                <div>
                    <div class="flex justify-between text-slate-400 mb-1">
                        <span>Frequência VSD f_vsd:</span>
                        <span id="v-fvsd" class="text-white font-mono">60.0 Hz</span>
                    </div>
                    <input type="range" id="sl-fvsd" min="25" max="70" value="60" step="1" oninput="atualizarParams()" class="w-full accent-blue-500">
                </div>

                <div>
                    <div class="flex justify-between text-slate-400 mb-1">
                        <span>Demanda da Planta:</span>
                        <span id="v-dem" class="text-white font-mono">8.0 m³/min</span>
                    </div>
                    <input type="range" id="sl-dem" min="1" max="20" value="8" step="0.5" oninput="atualizarParams()" class="w-full accent-blue-500">
                </div>

                <div>
                    <div class="flex justify-between text-slate-400 mb-1">
                        <span>Pressão Atmosférica P_amb:</span>
                        <span id="v-pamb" class="text-blue-400 font-mono font-bold">1013 mbar</span>
                    </div>
                    <input type="range" id="sl-pamb" min="920" max="1080" value="1013" step="1" oninput="atualizarPSet()" class="w-full accent-blue-500">
                </div>

                <div>
                    <div class="flex justify-between text-slate-400 mb-1">
                        <span>Temp. Ambiente T_amb:</span>
                        <span id="v-tamb" class="text-white font-mono">30.0 °C</span>
                    </div>
                    <input type="range" id="sl-tamb" min="5" max="45" value="30" step="0.5" oninput="atualizarParams()" class="w-full accent-blue-500">
                </div>

                <div>
                    <div class="flex justify-between text-slate-400 mb-1">
                        <span>Umidade Relativa UR:</span>
                        <span id="v-ur" class="text-white font-mono">80 %</span>
                    </div>
                    <input type="range" id="sl-ur" min="20" max="100" value="80" step="5" oninput="atualizarParams()" class="w-full accent-blue-500">
                </div>

                <div>
                    <div class="flex justify-between text-slate-400 mb-1">
                        <span>Temp. Água Resfr. T_w:</span>
                        <span id="v-tagua" class="text-white font-mono">25.0 °C</span>
                    </div>
                    <input type="range" id="sl-tagua" min="10" max="40" value="25" step="0.5" oninput="atualizarParams()" class="w-full accent-blue-500">
                </div>
            </div>

            <!-- Estados Ocultos -->
            <div class="space-y-3 pt-2 border-t border-slate-800 text-xs">
                <div class="font-bold text-slate-300 uppercase tracking-wider">🔬 Estados Ocultos (Degradação)</div>
                
                <div>
                    <div class="flex justify-between text-slate-400 mb-1">
                        <span>Folga Relativa LP δ/L:</span>
                        <span id="v-folga" class="text-amber-400 font-mono">0.0020</span>
                    </div>
                    <input type="range" id="sl-folga" min="0.001" max="0.025" value="0.002" step="0.0005" oninput="atualizarParams()" class="w-full accent-amber-500">
                </div>

                <div>
                    <div class="flex justify-between text-slate-400 mb-1">
                        <span>Fouling Intercooler R_f:</span>
                        <span id="v-rf" class="text-amber-400 font-mono">0.0000</span>
                    </div>
                    <input type="range" id="sl-rf" min="0" max="0.002" value="0" step="0.0001" oninput="atualizarParams()" class="w-full accent-amber-500">
                </div>

                <div>
                    <div class="flex justify-between text-slate-400 mb-1">
                        <span>Perda Filtro Admissão ζ:</span>
                        <span id="v-zeta" class="text-amber-400 font-mono">2.5</span>
                    </div>
                    <input type="range" id="sl-zeta" min="1.0" max="15.0" value="2.5" step="0.5" oninput="atualizarParams()" class="w-full accent-amber-500">
                </div>
            </div>
        </div>

        <div class="pt-4 border-t border-slate-800 text-[11px] text-slate-500 flex justify-between items-center">
            <span>● Axum Port <span id="porta-api">8080</span></span>
            <span>API 619 / ISO 1217</span>
        </div>
    </aside>

    <!-- CONTEÚDO PRINCIPAL -->
    <main id="conteudo" class="flex-1 min-w-0 p-6 overflow-y-auto max-h-screen">
        
        <!-- BANNER DE MODO TREINAMENTO -->
        <div id="banner-treinamento" class="hidden bg-purple-900/90 border border-purple-600 text-purple-100 p-3 rounded-lg mb-6 flex justify-between items-center shadow">
            <div class="flex items-center gap-3">
                <span class="text-xl">🎓</span>
                <span class="font-bold text-sm">MODO TREINAMENTO OPERACIONAL ATIVO — Dados Sintéticos para Avaliação Cega</span>
            </div>
            <button onclick="toggleModoTreinamento()" class="text-xs bg-purple-700 hover:bg-purple-600 font-bold px-3 py-1.5 rounded transition">Sair do Modo Treinamento</button>
        </div>

        <!-- HEADER DA PÁGINA -->
        <header class="flex flex-col gap-4 mb-5 pb-4 border-b border-slate-800 xl:flex-row xl:items-start xl:justify-between">
            <div class="flex items-start gap-3 min-w-0">
                <button id="btn-menu" onclick="toggleSidebar()" class="xl:hidden mt-0.5 shrink-0 bg-slate-800/90 border border-slate-700 rounded-lg px-3 py-2 text-slate-200 hover:text-white transition" aria-controls="sidebar" aria-expanded="false" aria-label="Abrir menu lateral">☰</button>
                <div class="min-w-0">
                    <h1 class="text-xl xl:text-2xl font-bold tracking-tight">Gêmeo Digital de Sistemas de Compressão Offshore</h1>
                    <p class="text-[11px] xl:text-xs text-slate-400 mt-1 leading-relaxed">Simulação Física Gray-Box · Telemetria OSIsoft PI · Diagnóstico Preditivo · <b>API 619 · ISO 1217 · ISO 8573-1 · ASME VIII</b></p>
                </div>
            </div>
            <div class="flex flex-wrap items-center gap-2 xl:flex-col xl:items-end text-xs font-mono">
                <div class="flex items-center gap-2">
                    <button onclick="alternarPainelAula()" id="btn-aula" class="bg-slate-800/90 rounded-lg px-2.5 py-1.5 border border-slate-700 text-slate-200 hover:text-white hover:border-slate-500 transition font-bold" aria-label="Abrir Modo Aula">🎓 <span class="hidden sm:inline">Modo Aula</span></button>
                    <label class="sr-only" for="sel-tema">Tema da interface</label>
                    <select id="sel-tema" onchange="setTheme(this.value)" class="bg-slate-800/90 border border-slate-700 rounded-lg px-2 py-1.5 text-slate-200 font-semibold">
                        <option value="light">☀️ Claro</option>
                        <option value="dark">🌙 Escuro</option>
                        <option value="soft-light">🏜️ Areia</option>
                        <option value="soft-dark">🪨 Grafite</option>
                        <option value="auto">💻 Auto</option>
                    </select>
                </div>
                <div class="text-right">
                    <div class="text-emerald-400 font-bold flex items-center justify-end gap-1.5">
                        <span class="w-2 h-2 rounded-full bg-emerald-400 animate-pulse"></span> Sistema Operacional
                    </div>
                    <div class="text-slate-400 mt-0.5" id="clock-display">26/08/2026 23:30:00</div>
                </div>
            </div>
        </header>

        <!-- NAVEGAÇÃO DE ABAS -->
        <nav aria-label="Navegação principal" class="flex flex-wrap gap-1.5 mb-4 border-b border-slate-800 pb-3 text-xs">
            <button onclick="setTab('frota')" id="tab-frota" class="tab-btn px-2.5 xl:px-3 py-2 rounded-lg font-medium text-slate-400 hover:text-white transition whitespace-nowrap" title="Supervisório de Frota" aria-label="Supervisório de Frota">🚢 Frota</button>
            <button onclick="setTab('layout')" id="tab-layout" class="tab-btn px-2.5 xl:px-3 py-2 rounded-lg font-medium text-slate-400 hover:text-white transition whitespace-nowrap" title="Layout 2D/3D" aria-label="Layout 2D/3D">📐 Layout</button>
            <button onclick="setTab('dashboard')" id="tab-dashboard" class="tab-btn active px-2.5 xl:px-3 py-2 rounded-lg font-medium text-slate-400 hover:text-white transition whitespace-nowrap" title="Dashboard do Ativo" aria-label="Dashboard do Ativo">📊 Dashboard</button>
            <button onclick="setTab('pi')" id="tab-pi" class="tab-btn px-2.5 xl:px-3 py-2 rounded-lg font-medium text-slate-400 hover:text-white transition whitespace-nowrap" title="Telemetria PI & Dados" aria-label="Telemetria PI e Dados">📡 Telemetria</button>
            <button onclick="setTab('diagnostico')" id="tab-diagnostico" class="tab-btn px-2.5 xl:px-3 py-2 rounded-lg font-medium text-slate-400 hover:text-white transition whitespace-nowrap" title="Diagnóstico & IA" aria-label="Diagnóstico e IA">🔬 Diagnóstico</button>
            <button onclick="setTab('sistema')" id="tab-sistema" class="tab-btn px-2.5 xl:px-3 py-2 rounded-lg font-medium text-slate-400 hover:text-white transition whitespace-nowrap" title="Sistema & Dinâmica" aria-label="Sistema e Dinâmica">🛠️ Sistema</button>
            <button onclick="setTab('treinamento')" id="tab-treinamento" class="tab-btn px-2.5 xl:px-3 py-2 rounded-lg font-medium text-slate-400 hover:text-white transition whitespace-nowrap" title="Arena de Treinamento" aria-label="Arena de Treinamento">🎯 Arena</button>
            <button onclick="setTab('trilha')" id="tab-trilha" class="tab-btn px-2.5 xl:px-3 py-2 rounded-lg font-medium text-slate-400 hover:text-white transition whitespace-nowrap" title="Trilha Didática" aria-label="Trilha Didática">📚 Trilha</button>
            <button onclick="setTab('config')" id="tab-config" class="tab-btn px-2.5 xl:px-3 py-2 rounded-lg font-medium text-slate-400 hover:text-white transition whitespace-nowrap" title="Configurações & Trens" aria-label="Configurações e Trens">⚙️ Config.</button>
        </nav>
        <div id="faixa-projeto" class="card mb-5 px-3 py-2.5">
            <div class="flex flex-wrap items-center gap-2 gap-y-2 text-[11px] xl:text-xs">
                <span class="text-slate-400 font-bold mr-1">PROJETO BÁSICO</span>
                <button id="fase-requisitos" onclick="irParaFase('requisitos')" title="Requisitos e consumos" class="fase-projeto bg-cyan-900/60 text-cyan-200 px-2.5 py-1.5 rounded whitespace-nowrap">1. Requisitos</button>
                <span class="text-slate-400" aria-hidden="true">→</span>
                <button id="fase-frota" onclick="irParaFase('frota')" title="Frota e filosofia" class="fase-projeto bg-slate-800 text-slate-300 px-2.5 py-1.5 rounded whitespace-nowrap">2. Frota</button>
                <span class="text-slate-400" aria-hidden="true">→</span>
                <button id="fase-tratamento" onclick="irParaFase('tratamento')" title="Secagem, filtros e vasos" class="fase-projeto bg-slate-800 text-slate-300 px-2.5 py-1.5 rounded whitespace-nowrap">3. Tratamento</button>
                <span class="text-slate-400" aria-hidden="true">→</span>
                <button id="fase-layout" onclick="irParaFase('layout')" title="Layout e renderização" class="fase-projeto bg-slate-800 text-slate-300 px-2.5 py-1.5 rounded whitespace-nowrap">4. Layout</button>
                <span class="text-slate-400" aria-hidden="true">→</span>
                <button id="fase-controle" onclick="irParaFase('controle')" title="Controle e dinâmica" class="fase-projeto bg-slate-800 text-slate-300 px-2.5 py-1.5 rounded whitespace-nowrap">5. Controle</button>
                <span class="text-slate-400" aria-hidden="true">→</span>
                <button id="fase-monitoramento" onclick="irParaFase('monitoramento')" title="Condição e diagnóstico" class="fase-projeto bg-slate-800 text-slate-300 px-2.5 py-1.5 rounded whitespace-nowrap">6. Condição</button>
                <button onclick="setTab('trilha')" class="ml-auto text-indigo-300 underline px-1.5 py-1.5 whitespace-nowrap">Base teórica da Enciclopédia</button>
            </div>
        </div>

        <!-- ============================================================== -->
        <!-- ABA 1: SUPERVISÓRIO DE FROTA -->
        <!-- ============================================================== -->
        <section id="view-frota" class="hidden space-y-6">
            <div class="flex justify-between items-center">
                <div>
                    <h2 class="text-lg font-bold text-white">Supervisório de Frota Offshore (Seção 26.6)</h2>
                    <p class="text-xs text-slate-400">Monitoramento consolidado dos compressores do FPSO com priorização automática de urgência.</p>
                </div>
                <button onclick="carregarFrota()" class="bg-blue-600 hover:bg-blue-500 text-xs px-3.5 py-2 rounded-lg font-bold text-white transition flex items-center gap-1.5">
                    <span>🔄</span> Executar Ciclo de Varredura (t_k)
                </button>
            </div>

            <div id="projeto-requisitos" class="card p-4 space-y-4 scroll-mt-6">
                <div>
                    <h3 class="font-bold text-sm text-slate-200">1. Requisitos do sistema e consumos previstos</h3>
                    <p class="text-xs text-slate-400">Defina a necessidade antes de consultar a carteira. A vazão de projeto considera pico, perdas, margem e purga; FAD e Nm³/h somente são equivalentes quando as condições de referência coincidem, o que deve ser confirmado na fonte do modelo.</p>
                </div>
                <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-3">
                    <label class="text-xs text-slate-400 lg:col-span-2">Nome da frota
                        <input id="frota-nome" value="Frota industrial 2+1" class="mt-1 w-full bg-slate-900 border border-slate-700 rounded p-2 text-slate-200">
                    </label>
                    <label class="text-xs text-slate-400">Setpoint do header [bar(g)]
                        <input id="setpoint-header" type="number" value="8.6" min="1" max="16" step="0.1" oninput="atualizarRequisitosProjeto()" class="mt-1 w-full bg-slate-900 border border-slate-700 rounded p-2 text-slate-200">
                    </label>
                    <label class="text-xs text-slate-400">Unidade das demandas
                        <select id="demanda-unidade" onchange="alterarUnidadeDemanda(this.value)" class="mt-1 w-full bg-slate-900 border border-slate-700 rounded p-2 text-slate-200">
                            <option value="m3_min">m³/min</option>
                            <option value="nm3_h">Nm³/h (conversão ÷60)</option>
                        </select>
                    </label>
                    <label class="text-xs text-slate-400">Qualidade do ar na geração
                        <select id="qualidade-header" onchange="atualizarRequisitosProjeto()" class="mt-1 w-full bg-slate-900 border border-slate-700 rounded p-2 text-slate-200">
                            <option>ISO 8573-1 Classe 0</option>
                            <option>Ar industrial com tratamento downstream</option>
                        </select>
                    </label>
                    <label class="text-xs text-slate-400">PDP requerido [°C]
                        <input id="pdp-requerido" type="number" value="-40" min="-100" max="20" step="1" oninput="atualizarRequisitosProjeto()" class="mt-1 w-full bg-slate-900 border border-slate-700 rounded p-2 text-slate-200">
                    </label>
                    <label class="text-xs text-slate-400">Demanda da rede
                        <input id="demanda-header" type="number" value="20" min="0.01" max="12000" step="0.5" oninput="atualizarRequisitosProjeto()" class="mt-1 w-full bg-slate-900 border border-slate-700 rounded p-2 text-slate-200">
                    </label>
                    <label class="text-xs text-slate-400">Pico de consumo (opcional)
                        <input id="demanda-pico-header" type="number" min="0.01" max="12000" step="0.5" placeholder="igual à demanda" oninput="atualizarRequisitosProjeto()" class="mt-1 w-full bg-slate-900 border border-slate-700 rounded p-2 text-slate-200">
                    </label>
                    <label class="text-xs text-slate-400">Perdas da rede [%]
                        <input id="perdas-rede" type="number" value="0" min="0" max="94.9" step="0.5" oninput="atualizarRequisitosProjeto()" class="mt-1 w-full bg-slate-900 border border-slate-700 rounded p-2 text-slate-200">
                    </label>
                    <label class="text-xs text-slate-400">Margem de capacidade [%]
                        <input id="margem-capacidade" type="number" value="0" min="0" max="200" step="1" oninput="atualizarRequisitosProjeto()" class="mt-1 w-full bg-slate-900 border border-slate-700 rounded p-2 text-slate-200">
                    </label>
                    <label class="text-xs text-slate-400">Autonomia de reserva [s]
                        <input id="autonomia-reserva" type="number" value="0" min="0" max="3600" step="5" oninput="atualizarRequisitosProjeto()" class="mt-1 w-full bg-slate-900 border border-slate-700 rounded p-2 text-slate-200">
                    </label>
                    <label class="text-xs text-slate-400">Pressão mínima na reserva [bar(g)]
                        <input id="pressao-minima-rede" type="number" value="7" min="0.1" max="15.9" step="0.1" oninput="atualizarRequisitosProjeto()" class="mt-1 w-full bg-slate-900 border border-slate-700 rounded p-2 text-slate-200">
                    </label>
                </div>
                <div class="flex flex-wrap items-center gap-3">
                    <button onclick="aplicarRequisitosProjeto()" class="bg-cyan-700 hover:bg-cyan-600 text-xs px-3 py-2 rounded font-bold text-white">Aplicar requisitos e filtrar carteira</button>
                    <div id="requisitos-resumo" class="text-xs text-slate-300"></div>
                </div>
                <div id="projeto-frota" class="border-t border-slate-700 pt-4 scroll-mt-6">
                    <h3 class="font-bold text-sm text-slate-200">2. Seleção da frota e filosofia de operação</h3>
                    <p class="text-xs text-slate-400">A lista preserva modelos já escolhidos, mas novas opções seguem pressão, qualidade, fabricante e vazão unitária desejada.</p>
                </div>
                <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-5 gap-2 items-end">
                    <label class="text-xs text-slate-400 lg:col-span-2">Buscar fabricante ou modelo
                        <input id="catalogo-busca" placeholder="ex.: Kaeser FSG" oninput="renderizarCatalogoFiltrado()" class="mt-1 w-full bg-slate-900 border border-slate-700 rounded p-2 text-slate-200">
                    </label>
                    <label class="text-xs text-slate-400">Fabricante
                        <select id="catalogo-fabricante" onchange="renderizarCatalogoFiltrado()" class="mt-1 w-full bg-slate-900 border border-slate-700 rounded p-2 text-slate-200"></select>
                    </label>
                    <label class="text-xs text-slate-400">Vazão unitária mínima [m³/min]
                        <input id="catalogo-vazao-minima" type="number" min="0" max="3000" step="0.1" placeholder="qualquer" oninput="renderizarCatalogoFiltrado()" class="mt-1 w-full bg-slate-900 border border-slate-700 rounded p-2 text-slate-200">
                    </label>
                    <label class="text-xs text-slate-300 flex items-center gap-2 pb-2"><input id="catalogo-compativeis" type="checkbox" checked onchange="renderizarCatalogoFiltrado()"> Somente pressão/qualidade compatíveis</label>
                </div>
                <div id="catalogo-resultados" class="text-[11px] text-slate-400"></div>
                <div class="max-h-72 overflow-auto border border-slate-700 rounded">
                    <table class="w-full text-left text-xs">
                        <thead class="sticky top-0 bg-slate-800 text-slate-300"><tr><th class="p-2">Modelo</th><th>FAD [m³/min]</th><th>FAD referência [Nm³/h]</th><th>Pressão [bar]</th><th>Potência [kW]</th><th>Fontes</th><th></th></tr></thead>
                        <tbody id="catalogo-opcoes" class="divide-y divide-slate-800"></tbody>
                    </table>
                </div>
                <div class="grid grid-cols-1 lg:grid-cols-4 gap-3 items-end">
                    <label class="text-xs text-slate-400">Filosofia de operação
                        <select id="filosofia-operacao" onchange="aplicarFilosofiaSelecionada()" class="mt-1 w-full bg-slate-900 border border-slate-700 rounded p-2 text-slate-200"></select>
                    </label>
                    <div class="lg:col-span-3 bg-slate-900/70 border border-slate-700 rounded p-2.5 text-xs text-slate-300" id="dimensionamento-composicao"></div>
                </div>
                <div class="space-y-2">
                    <div class="grid grid-cols-12 gap-2 text-[11px] font-bold text-slate-400 px-1">
                        <span class="col-span-5">Modelo comercial</span><span class="col-span-2">Instalados</span><span class="col-span-2">Em serviço</span><span class="col-span-2">Setpoint [bar]</span><span></span>
                    </div>
                    <div id="editor-unidades" class="space-y-2"></div>
                    <button onclick="adicionarUnidadeEditor()" class="bg-slate-700 hover:bg-slate-600 text-xs px-3 py-2 rounded font-bold text-white">+ Adicionar modelo</button>
                </div>
                <div class="grid grid-cols-2 md:grid-cols-4 gap-2 text-xs text-slate-300">
                    <label><input id="controle-header" type="checkbox" checked> Controle comum</label>
                    <label><input id="retencao-header" type="checkbox" checked> Retenção individual</label>
                    <label><input id="isolamento-header" type="checkbox" checked> Isolamento individual</label>
                    <label><input id="protecao-header" type="checkbox" checked> Proteções individuais</label>
                </div>
                <div id="projeto-tratamento" class="border-t border-slate-700 pt-4 scroll-mt-6">
                    <h3 class="font-bold text-sm text-slate-200">3. Tratamento de ar, filtragem e armazenamento</h3>
                    <p class="text-xs text-slate-400">As opções comerciais são filtradas pelo PDP e pela pressão. “Por trem” exige uma linha por compressor instalado, inclusive a reserva.</p>
                </div>
                <div class="grid grid-cols-1 xl:grid-cols-3 gap-3">
                    <div class="bg-slate-900/60 border border-slate-700 rounded-lg p-3 space-y-3">
                        <div>
                            <h4 class="text-xs font-bold text-cyan-200">Secadoras de ar</h4>
                            <p class="text-[11px] text-slate-400">PSA gera duas torres por secadora; tambor e refrigeração geram um pacote. Purga PSA é premissa editável até confirmação do OEM.</p>
                        </div>
                        <div class="grid grid-cols-1 md:grid-cols-2 gap-2">
                            <label class="text-xs text-slate-400">Tecnologia
                                <select id="secadoras-tecnologia" onchange="atualizarModelosSecadoras()" class="mt-1 w-full bg-slate-900 border border-slate-700 rounded p-2 text-slate-200">
                                    <option value="psa">PSA / adsorção em duas torres</option>
                                    <option value="tambor_rotativo">Tambor rotativo</option>
                                    <option value="refrigeracao">Refrigeração</option>
                                </select>
                            </label>
                            <label class="text-xs text-slate-400">Modelo comercial
                                <select id="secadoras-modelo" onchange="selecionarSecadoraComercial(this.value)" class="mt-1 w-full bg-slate-900 border border-slate-700 rounded p-2 text-slate-200"></select>
                            </label>
                            <label class="text-xs text-slate-400">Quantidade
                                <input id="secadoras-quantidade" type="number" value="1" min="1" max="16" step="1" oninput="atualizarConfiguracaoUtilidades()" class="mt-1 w-full bg-slate-900 border border-slate-700 rounded p-2 text-slate-200">
                            </label>
                            <label class="text-xs text-slate-400">Capacidade unitária [m³/min]
                                <input id="secadoras-capacidade" type="number" value="25" min="0.01" max="500" step="0.1" oninput="atualizarConfiguracaoUtilidades()" class="mt-1 w-full bg-slate-900 border border-slate-700 rounded p-2 text-slate-200">
                            </label>
                            <label id="secadoras-pdp-grupo" class="text-xs text-slate-400">PDP [°C]
                                <input id="secadoras-pdp" type="number" value="-40" min="-100" max="20" step="1" oninput="atualizarConfiguracaoUtilidades()" class="mt-1 w-full bg-slate-900 border border-slate-700 rounded p-2 text-slate-200">
                            </label>
                            <label id="secadoras-purga-grupo" class="text-xs text-slate-400">Purga PSA [%]
                                <input id="secadoras-purga" type="number" value="0" min="0" max="94.9" step="0.5" oninput="atualizarRequisitosProjeto()" class="mt-1 w-full bg-slate-900 border border-slate-700 rounded p-2 text-slate-200">
                            </label>
                            <label class="text-xs text-slate-400 md:col-span-2">Distribuição
                                <select id="secadoras-distribuicao" onchange="atualizarConfiguracaoUtilidades()" class="mt-1 w-full bg-slate-900 border border-slate-700 rounded p-2 text-slate-200">
                                    <option value="comum">Comum a todos os trens</option>
                                    <option value="por_trem">Uma por trem</option>
                                </select>
                            </label>
                        </div>
                        <div id="resumo-secadoras" class="text-[11px] text-slate-300"></div>
                        <div id="fontes-secadora" class="text-[11px] text-slate-400"></div>
                    </div>
                    <div class="bg-slate-900/60 border border-slate-700 rounded-lg p-3 space-y-3">
                        <div>
                            <h4 class="text-xs font-bold text-emerald-200">Filtragem</h4>
                            <p class="text-[11px] text-slate-400">UD+ combina duas etapas coalescentes. A capacidade é corrigida pela pressão conforme a tabela do fabricante; reservar espaço para troca de elementos no detalhamento.</p>
                        </div>
                        <div class="grid grid-cols-1 md:grid-cols-2 gap-2">
                            <label class="text-xs text-slate-400 md:col-span-2">Modelo do filtro
                                <select id="filtros-modelo" onchange="atualizarConfiguracaoUtilidades()" class="mt-1 w-full bg-slate-900 border border-slate-700 rounded p-2 text-slate-200"></select>
                            </label>
                            <label class="text-xs text-slate-400">Linhas de filtragem
                                <input id="filtros-quantidade" type="number" value="1" min="1" max="16" step="1" oninput="atualizarConfiguracaoUtilidades()" class="mt-1 w-full bg-slate-900 border border-slate-700 rounded p-2 text-slate-200">
                            </label>
                            <label class="text-xs text-slate-400">Distribuição
                                <select id="filtros-distribuicao" onchange="atualizarConfiguracaoUtilidades()" class="mt-1 w-full bg-slate-900 border border-slate-700 rounded p-2 text-slate-200">
                                    <option value="comum">Comum a todos os trens</option>
                                    <option value="por_trem">Uma por trem</option>
                                </select>
                            </label>
                        </div>
                        <div class="grid grid-cols-1 gap-1 text-xs text-slate-300">
                            <label><input id="filtros-pre" type="checkbox" checked onchange="atualizarConfiguracaoUtilidades()"> Pré-filtro coalescente</label>
                            <label><input id="filtros-pos" type="checkbox" checked onchange="atualizarConfiguracaoUtilidades()"> Filtro final de partículas</label>
                            <label><input id="filtros-carbono" type="checkbox" onchange="atualizarConfiguracaoUtilidades()"> Carvão ativado para vapor de óleo</label>
                        </div>
                        <div id="resumo-filtros" class="text-[11px] text-slate-300"></div>
                        <div id="fontes-filtros" class="text-[11px] text-slate-400"></div>
                    </div>
                    <div class="bg-slate-900/60 border border-slate-700 rounded-lg p-3 space-y-3">
                        <div>
                            <h4 class="text-xs font-bold text-violet-200">Vasos pulmão</h4>
                            <p class="text-[11px] text-slate-400">Com autonomia e faixa de pressão, a estimativa usa balanço isotérmico sem margem adicional. O projeto do vaso e a verificação normativa permanecem separados.</p>
                        </div>
                        <div class="grid grid-cols-1 md:grid-cols-3 gap-2">
                            <label class="text-xs text-slate-400">Quantidade
                                <input id="vasos-quantidade" type="number" value="1" min="1" max="16" step="1" oninput="atualizarConfiguracaoUtilidades()" class="mt-1 w-full bg-slate-900 border border-slate-700 rounded p-2 text-slate-200">
                            </label>
                            <label class="text-xs text-slate-400">Volume unitário [m³]
                                <input id="vasos-volume" type="number" value="2" min="0.01" max="1000" step="0.1" oninput="atualizarConfiguracaoUtilidades()" class="mt-1 w-full bg-slate-900 border border-slate-700 rounded p-2 text-slate-200">
                            </label>
                            <label class="text-xs text-slate-400">Distribuição
                                <select id="vasos-distribuicao" onchange="atualizarConfiguracaoUtilidades()" class="mt-1 w-full bg-slate-900 border border-slate-700 rounded p-2 text-slate-200">
                                    <option value="comum">Comum a todos os trens</option>
                                    <option value="por_trem">Um por trem</option>
                                </select>
                            </label>
                        </div>
                        <div id="resumo-vasos" class="text-[11px] text-slate-300"></div>
                        <button id="btn-volume-reserva" onclick="usarVolumeReservaEstimado()" class="bg-violet-800 hover:bg-violet-700 text-[11px] px-2 py-1.5 rounded text-white">Usar volume estimado para a autonomia</button>
                    </div>
                </div>
                <div class="flex flex-wrap gap-2">
                    <button onclick="aplicarComposicao()" class="bg-blue-600 hover:bg-blue-500 text-xs px-3 py-2 rounded font-bold text-white">Validar e aplicar à simulação</button>
                    <button onclick="salvarComposicao(false)" class="bg-emerald-700 hover:bg-emerald-600 text-xs px-3 py-2 rounded font-bold text-white">Salvar frota</button>
                    <button onclick="salvarComposicao(true)" class="bg-slate-700 hover:bg-slate-600 text-xs px-3 py-2 rounded font-bold text-white">Salvar como nova</button>
                    <button onclick="novaComposicao()" class="bg-slate-700 hover:bg-slate-600 text-xs px-3 py-2 rounded font-bold text-white">Nova composição</button>
                    <button onclick="setTab('pi')" class="bg-cyan-700 hover:bg-cyan-600 text-xs px-3 py-2 rounded font-bold text-white">Ir para dados dos sensores</button>
                </div>
                <div class="flex flex-wrap items-end gap-2 border-t border-slate-700 pt-3">
                    <label class="text-xs text-slate-400 flex-1 min-w-64">Frotas salvas
                        <select id="frotas-salvas-select" class="mt-1 w-full bg-slate-900 border border-slate-700 rounded p-2 text-slate-200"></select>
                    </label>
                    <button onclick="carregarComposicaoSelecionada()" class="bg-indigo-700 hover:bg-indigo-600 text-xs px-3 py-2 rounded font-bold text-white">Carregar para editar</button>
                    <button onclick="excluirComposicaoSelecionada()" class="bg-red-800 hover:bg-red-700 text-xs px-3 py-2 rounded font-bold text-white">Excluir salva</button>
                </div>
                <div id="validacao-header" class="text-xs space-y-1"></div>
                <div id="dimensionamento-validado" class="text-xs"></div>
                <div id="fontes-header" class="text-[11px] text-slate-400"></div>
                <div class="bg-slate-900/70 border border-slate-700 rounded-lg p-3">
                    <div class="flex justify-between items-center mb-3">
                        <h4 class="text-xs font-bold text-slate-200">Composição gráfica em paralelo</h4>
                        <span id="resumo-composicao" class="text-xs text-cyan-300 font-mono"></span>
                    </div>
                    <div class="overflow-x-auto pb-2">
                        <div id="composicao-grafica" class="min-w-max mx-auto"></div>
                    </div>
                </div>
            </div>

            <!-- Resumo Rápido -->
            <div class="grid grid-cols-2 md:grid-cols-4 gap-4 text-xs font-medium">
                <div class="card p-3 flex justify-between items-center"><span class="text-slate-400">Total de Ativos:</span><span id="cnt-total" class="font-bold text-white text-sm">4 Compressores</span></div>
                <div class="card p-3 flex justify-between items-center"><span class="text-slate-400">Condição Normal:</span><span id="cnt-ok" class="font-bold text-emerald-400 text-sm">2 Ativos</span></div>
                <div class="card p-3 flex justify-between items-center"><span class="text-slate-400">Alerta / Atenção:</span><span id="cnt-warn" class="font-bold text-amber-400 text-sm">1 Ativo</span></div>
                <div class="card p-3 flex justify-between items-center"><span class="text-slate-400">Crítico / Urgente:</span><span id="cnt-crit" class="font-bold text-red-400 text-sm">1 Ativo</span></div>
            </div>

            <!-- Cards de Máquinas -->
            <div class="grid grid-cols-1 md:grid-cols-2 gap-4" id="frota-grid"></div>

            <!-- Gráficos de Frota -->
            <div class="grid grid-cols-1 md:grid-cols-2 gap-6 pt-4 border-t border-slate-800">
                <div class="card p-5">
                    <h3 class="font-bold text-sm text-slate-200 mb-3">Health Index por Ativo da Frota (Eq. 26.4)</h3>
                    <canvas id="chart-frota-hi" height="170"></canvas>
                </div>
                <div class="card p-5">
                    <h3 class="font-bold text-sm text-slate-200 mb-3">Prognóstico RUL com Incerteza 95% (Eq. 19.10)</h3>
                    <canvas id="chart-frota-rul" height="170"></canvas>
                </div>
            </div>
        </section>

        <!-- ============================================================== -->
        <!-- ABA: LAYOUT DE ALOCAÇÃO 2D/3D -->
        <!-- ============================================================== -->
        <section id="view-layout" class="hidden space-y-6">
            <div class="flex flex-wrap justify-between items-center gap-3">
                <div>
                    <h2 class="text-lg font-bold text-white">Layout de alocação da frota</h2>
                    <p class="text-xs text-slate-400">Envelopes dimensionais em metros, afastamentos editáveis, planta e visualização 3D. As ilustrações paramétricas usam detalhes visuais genéricos e cores ilustrativas; não são réplicas OEM nem modelos de fabricação.</p>
                </div>
                <div class="flex flex-wrap gap-2">
                    <button id="btn-renderizar-modelo" onclick="renderizarModeloCompleto()" class="bg-cyan-700 hover:bg-cyan-600 text-xs px-3 py-2 rounded font-bold text-white">Renderizar modelo completo (PNG)</button>
                    <button onclick="aplicarArranjoAutomatico()" class="bg-indigo-700 hover:bg-indigo-600 text-xs px-3 py-2 rounded font-bold text-white">Arranjo automático</button>
                    <button onclick="exportarLayoutDxf()" class="bg-emerald-700 hover:bg-emerald-600 text-xs px-3 py-2 rounded font-bold text-white">Exportar DXF para CAD</button>
                </div>
            </div>
            <div class="card p-4 grid grid-cols-1 md:grid-cols-4 gap-3">
                <label class="text-xs text-slate-400">Afastamento ao redor [m]
                    <input id="layout-afastamento" type="number" value="0.8" min="0" max="5" step="0.1" oninput="atualizarParametrosLayout()" class="mt-1 w-full bg-slate-900 border border-slate-700 rounded p-2 text-slate-200">
                </label>
                <label class="text-xs text-slate-400">Corredor entre fileiras [m]
                    <input id="layout-corredor" type="number" value="1.5" min="0" max="10" step="0.1" oninput="atualizarParametrosLayout()" class="mt-1 w-full bg-slate-900 border border-slate-700 rounded p-2 text-slate-200">
                </label>
                <div class="md:col-span-2 text-xs text-slate-400 flex items-end">
                    <p>Afastamentos são premissas editáveis de estudo. Confirmar ventilação, extração de componentes, acesso de manutenção, tubulações, carga do piso e normas no manual da variante instalada.</p>
                </div>
            </div>
            <div id="layout-alertas" class="text-xs space-y-1"></div>
            <div id="layout-render-status" class="text-xs" aria-live="polite"></div>
            <div class="grid grid-cols-1 2xl:grid-cols-2 gap-5">
                <div class="card p-4">
                    <div class="flex justify-between items-center mb-2">
                        <h3 class="text-sm font-bold text-slate-200">Planta de alocação</h3>
                        <span class="text-[11px] text-slate-400">Clique para selecionar · arraste para reposicionar</span>
                    </div>
                    <canvas id="layout-planta" tabindex="0" aria-label="Planta editável; use as setas para mover o equipamento selecionado" class="w-full h-[520px] bg-slate-950 border border-slate-700 rounded cursor-move focus:outline-none focus:ring-2 focus:ring-cyan-500"></canvas>
                    <div class="mt-3 flex flex-wrap items-center gap-x-4 gap-y-2 text-[11px] text-slate-300">
                        <label>Passo do ajuste
                            <select id="layout-passo" class="ml-1 bg-slate-900 border border-slate-700 rounded p-1.5 text-slate-200">
                                <option value="0.01">0,01 m</option>
                                <option value="0.05" selected>0,05 m</option>
                                <option value="0.10">0,10 m</option>
                                <option value="0.25">0,25 m</option>
                                <option value="0.50">0,50 m</option>
                            </select>
                        </label>
                        <label class="flex items-center gap-1.5"><input id="layout-encaixe" type="checkbox" checked> Encaixar arrasto no passo</label>
                        <span class="text-slate-400">Setas movem o selecionado · Shift + seta = 10 passos</span>
                    </div>
                    <div id="layout-selecao" class="mt-3"></div>
                </div>
                <div class="card p-4">
                    <div class="flex flex-wrap justify-between items-center gap-2 mb-2">
                        <div>
                            <h3 class="text-sm font-bold text-slate-200">Visualização 3D dos equipamentos</h3>
                            <span class="text-[11px] text-slate-400">Arraste para girar · roda do mouse para zoom</span>
                        </div>
                        <div class="flex gap-1 text-[11px]" role="group" aria-label="Modo de visualização 3D">
                            <button id="btn-3d-esquematico" onclick="setModoVisualizacao3d('esquematico')" class="bg-cyan-700 text-white px-3 py-1.5 rounded">Esquemático</button>
                            <button id="btn-3d-realista" onclick="setModoVisualizacao3d('realista')" class="bg-slate-700 text-white px-3 py-1.5 rounded">Realista</button>
                        </div>
                    </div>
                    <canvas id="layout-3d" class="w-full h-[520px] bg-slate-950 border border-slate-700 rounded cursor-grab"></canvas>
                    <model-viewer id="layout-modelo-realista" class="hidden" camera-controls shadow-intensity="1" alt="Cena 3D realista da frota e acessórios configurados" style="width:100%;height:520px;background-color:var(--canvas-bg);border-radius:0.5rem"></model-viewer>
                    <div id="layout-realista-status" class="mt-2 text-[11px] text-slate-400" aria-live="polite">Modo esquemático: envelopes e rotas editáveis da composição atual.</div>
                    <div id="layout-realista-controles" class="hidden mt-2 flex flex-wrap gap-2 text-[11px]">
                        <a id="layout-download-glb" href="/renders/compressor_estudio.glb" download="layout_frota_realista.glb" class="bg-cyan-700 hover:bg-cyan-600 px-2.5 py-1.5 rounded font-bold text-white">Baixar GLB da cena</a>
                        <a href="/renders/compressor_estudio.blend" download class="bg-slate-700 hover:bg-slate-600 px-2.5 py-1.5 rounded font-bold text-white">Cena Blender de referência</a>
                        <a href="/renders/conjunto_compressor_acessorios.png" target="_blank" rel="noopener" class="bg-slate-700 hover:bg-slate-600 px-2.5 py-1.5 rounded font-bold text-white">PNG do conjunto</a>
                        <a href="/renders/compressor_zt75_vsd.png" target="_blank" rel="noopener" class="bg-slate-700 hover:bg-slate-600 px-2.5 py-1.5 rounded font-bold text-white">PNG do compressor</a>
                        <a href="/renders/acessorios.png" target="_blank" rel="noopener" class="bg-slate-700 hover:bg-slate-600 px-2.5 py-1.5 rounded font-bold text-white">PNG dos acessórios</a>
                    </div>
                </div>
            </div>
            <div class="card p-3 flex flex-wrap gap-x-5 gap-y-2 text-[11px] text-slate-300">
                <span><b class="text-cyan-300">—</b> Ar úmido → secadoras PSA → ar seco → vasos, comuns ou por trem</span>
                <span><b class="text-sky-400">—</b> Água: alimentação</span>
                <span><b class="text-blue-500">- -</b> Água: retorno</span>
                <span><b class="text-amber-400">□</b> Lubrificação local do pacote</span>
                <span><b class="text-violet-400">○</b> Vasos e torres</span>
                <span class="text-slate-400">Rotas esquemáticas; não são isométricos de tubulação. Detalhes e cores dos equipamentos são ilustrativos, sem localizar portas ou bocais do OEM.</span>
            </div>
            <div class="grid grid-cols-1 lg:grid-cols-3 gap-4 text-xs">
                <div id="layout-area" class="card p-4 text-slate-300"></div>
                <div class="card p-4 lg:col-span-2 overflow-x-auto">
                    <table class="w-full text-left">
                        <thead class="text-slate-400 border-b border-slate-700"><tr><th class="py-2">Unidade</th><th>Modelo</th><th>C × L × A [m]</th><th>Massa [kg]</th><th>Potência [kW]</th><th>Fonte</th></tr></thead>
                        <tbody id="layout-dimensoes" class="divide-y divide-slate-800"></tbody>
                    </table>
                </div>
            </div>
            <div class="card p-4 overflow-x-auto">
                <h3 class="text-sm font-bold text-slate-200 mb-1">Vasos, tratamento de ar, posicionamento e dimensões</h3>
                <p class="text-[11px] text-slate-400 mb-3">Envelopes editáveis de vasos, secadoras e filtros. Quantidades e modelos são definidos na fase de tratamento; dimensões de vasos são premissas preliminares, não desenhos ASME. Nos filtros, acrescentar o espaço de troca de elementos no detalhamento.</p>
                <table class="w-full text-left text-xs">
                    <thead class="text-slate-400 border-b border-slate-700"><tr><th class="py-2">Tag</th><th>Equipamento</th><th>C/Ø [m]</th><th>L [m]</th><th>Altura [m]</th><th>Volume [m³]</th><th>X [m]</th><th>Y [m]</th></tr></thead>
                    <tbody id="layout-vasos-dimensoes" class="divide-y divide-slate-800"></tbody>
                </table>
            </div>
        </section>

        <!-- ============================================================== -->
        <!-- ABA 2: DASHBOARD DO ATIVO -->
        <!-- ============================================================== -->
        <section id="view-dashboard" class="space-y-6">
            <div class="flex justify-between items-center">
                <div>
                    <h2 id="dash-ativo-nome" class="text-base font-bold text-white">📊 Dashboard — CMP-01A (Principal)</h2>
                    <p class="text-xs text-slate-400">Pontos A a G (Tabela 18.1) · Telemetria PI em tempo real · Balanço exergético (Eq. 17.3)</p>
                </div>
                <button onclick="carregarDashboard()" class="bg-blue-600 hover:bg-blue-500 text-xs px-3.5 py-1.5 rounded-lg font-bold text-white transition flex items-center gap-1.5 shadow">🔄 Atualizar Simulação</button>
            </div>
            
            <!-- Faixa de Alarme -->
            <div id="faixa-alarme-dash" class="hidden bg-red-950/80 border border-red-700 text-red-200 p-2.5 rounded-lg text-xs font-bold flex items-center gap-2">
                <span>⚠️</span> <span id="faixa-alarme-txt">Tags em alarme</span>
            </div>

            <!-- Nível 1: 3 KPIs Grandes -->
            <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4">
                <div class="kpi-card">
                    <div class="kpi-label">⚡ Potência Elétrica Total</div>
                    <div class="kpi-value" id="kpi-pot">-- <span class="text-sm font-normal text-slate-400">kW</span></div>
                    <div class="kpi-delta text-emerald-400">ISO 1217 — Equação 11.11</div>
                </div>
                <div class="kpi-card" style="border-left-color:#059669;">
                    <div class="kpi-label">📊 Consumo Específico (SPC)</div>
                    <div class="kpi-value" id="kpi-spc">-- <span class="text-sm font-normal text-slate-400">kW·m⁻³·min</span></div>
                    <div class="kpi-delta text-emerald-400">Norma ISO 1217 — Eq. 11.11</div>
                </div>
                <div class="kpi-card" style="border-left-color:#d97706;">
                    <div class="kpi-label" style="text-transform:none">🎯 Eficiência Global η</div>
                    <div class="kpi-value" id="kpi-eta">-- <span class="text-sm font-normal text-slate-400">%</span></div>
                    <div class="kpi-delta text-blue-400">W_isotérmico / W_real — Eq. 5.13</div>
                </div>
            </div>

            <!-- Nível 2: 4 KPIs Secundários -->
            <div class="grid grid-cols-2 lg:grid-cols-4 gap-4">
                <div class="card p-3.5">
                    <div class="text-[11px] text-slate-400 uppercase font-semibold">🔥 Exergia Destruída İ</div>
                    <div class="text-lg font-bold text-white mt-0.5" id="kpi-exerg">-- kW</div>
                    <div class="text-[10px] text-slate-400">Irreversibilidade (Eq. 17.3)</div>
                </div>
                <div class="card p-3.5">
                    <div class="text-[11px] text-slate-400 uppercase font-semibold">🌿 Emissão de CO₂</div>
                    <div class="text-lg font-bold text-white mt-0.5" id="kpi-co2">-- kg/h</div>
                    <div class="text-[10px] text-slate-400">Fator 0.40 kg/kWh (Eq. 17.5)</div>
                </div>
                <div class="card p-3.5">
                    <div class="text-[11px] text-slate-400 uppercase font-semibold" title="Ponto de orvalho na rede, após o secador (nó G)">💧 PDP da Rede (Pós-Secador)</div>
                    <div class="text-lg font-bold text-white mt-0.5" id="kpi-pdp">-- °C</div>
                    <div class="text-[10px] text-emerald-400" id="kpi-pdp-delta">vs Classe 2 (-40°C)</div>
                </div>
                <div class="card p-3.5">
                    <div class="text-[11px] text-slate-400 uppercase font-semibold">🚨 Alarmes ISA 18.2</div>
                    <div class="text-lg font-bold text-white mt-0.5" id="kpi-alarmes-cnt">0 Ativos</div>
                    <div class="text-[10px] text-emerald-400" id="kpi-alarmes-status">✅ Todos normais</div>
                </div>
            </div>

            <!-- Perfis Termodinâmicos e Tabela de Nós -->
            <div class="grid grid-cols-1 md:grid-cols-12 gap-6">
                <div class="card p-5 md:col-span-7">
                    <h3 class="font-bold text-sm text-slate-200 mb-3">Perfis Termodinâmicos ao Longo do Trem (Pontos A – I)</h3>
                    <canvas id="chart-nos" height="200"></canvas>
                </div>
                <div class="card p-5 md:col-span-5 flex flex-col justify-between">
                    <div>
                        <h3 class="font-bold text-sm text-slate-200 mb-3">Status dos Nós de Processo</h3>
                        <div class="overflow-x-auto text-xs font-mono">
                            <table class="w-full text-left">
                                <thead class="text-slate-400 border-b border-slate-700">
                                    <tr><th class="pb-1.5">Ponto</th><th class="pb-1.5">P [bar]</th><th class="pb-1.5">T [°C]</th><th class="pb-1.5">PDP [°C]</th></tr>
                                </thead>
                                <tbody id="tbody-nos" class="divide-y divide-slate-800"></tbody>
                            </table>
                        </div>
                    </div>
                    <div class="bg-slate-900/80 p-3 rounded text-xs font-mono space-y-1.5 mt-4 border border-slate-800">
                        <div class="flex justify-between"><span class="text-slate-400">P_amb (Atmosfera):</span><span id="val-pamb-res" class="text-blue-400 font-bold">1.013 bar</span></div>
                        <div class="flex justify-between"><span class="text-slate-400">ΔP_filtro (Depressão):</span><span id="val-dpfiltro-res" class="text-amber-400 font-bold">-- mbar</span></div>
                        <div class="flex justify-between"><span class="text-slate-400">T_carcaça LP:</span><span id="val-tcarcaca" class="text-amber-400 font-bold">-- °C</span></div>
                        <div class="flex justify-between"><span class="text-slate-400">Folga Residual δ:</span><span id="val-folga-res" class="text-blue-400 font-bold">-- µm</span></div>
                        <div class="flex justify-between"><span class="text-slate-400">HI Dessecante:</span><span id="val-hides" class="text-emerald-400 font-bold">--</span></div>
                    </div>
                </div>
            </div>

            <!-- Grassmann — exergia por componente (Eqs. 17.7-17.10) -->
            <div class="grid grid-cols-1 md:grid-cols-12 gap-6">
                <div class="card p-5 md:col-span-7">
                    <h3 class="font-bold text-sm text-slate-200 mb-3">⚡ Grassmann — exergia por componente (Eq. 17.9)</h3>
                    <canvas id="chart-exergia" height="220"></canvas>
                </div>
                <div class="md:col-span-5 grid grid-cols-1 gap-4">
                    <div class="card p-3.5">
                        <div class="text-[11px] text-slate-400 uppercase font-semibold">🎯 η_ex (Eq. 17.4)</div>
                        <div class="text-lg font-bold text-white mt-0.5" id="kpi-eta-ex">-- %</div>
                        <div class="text-[10px] text-slate-400">Ė_G / Ẇ_el — Eq. 17.10</div>
                    </div>
                    <div class="card p-3.5">
                        <div class="text-[11px] text-slate-400 uppercase font-semibold">⚡ İ_total (Eq. 17.10)</div>
                        <div class="text-lg font-bold text-white mt-0.5" id="kpi-i-total">-- kW</div>
                        <div class="text-[10px] text-slate-400">Ẇ_el − Ė_G — Subseção 17.6</div>
                    </div>
                </div>
            </div>

            <!-- Tags PI Agrupadas por Expanders -->
            <div class="space-y-3">
                <h3 class="font-bold text-sm text-slate-200">🏷️ Telemetria Industrial — Tags PI por Subsistema (OSIsoft PI System)</h3>
                <div id="pi-expanders-container" class="space-y-2"></div>
        </section>

        <!-- ============================================================== -->
        <!-- ABA 3: TELEMETRIA PI & DADOS -->
        <!-- ============================================================== -->
        <section id="view-pi" class="hidden space-y-6">
            <div class="flex justify-between items-center">
                <div>
                    <h2 class="text-lg font-bold text-white">📡 Conector OSIsoft PI System & Gestão de Dados de Telemetria</h2>
                    <p class="text-xs text-slate-400">Importação e exportação de séries temporais, simulação de ruído calibrado e matriz normativa de variáveis (Tabela 18.1).</p>
                </div>
            </div>

            <!-- NAVEGAÇÃO DE SUB-ABAS PI -->
            <div class="flex gap-2 border-b border-slate-800 pb-2 text-xs">
                <button onclick="setSubTabPi('export')" id="subtab-pi-export" class="subtab-btn active px-3 py-1.5 rounded font-medium text-slate-400 hover:text-white transition">📤 Gerador & Exportador PI</button>
                <button onclick="setSubTabPi('import')" id="subtab-pi-import" class="subtab-btn px-3 py-1.5 rounded font-medium text-slate-400 hover:text-white transition">📥 Subir Dados PI (Importação)</button>
                <button onclick="setSubTabPi('catalogo')" id="subtab-pi-catalogo" class="subtab-btn px-3 py-1.5 rounded font-medium text-slate-400 hover:text-white transition">📑 Catálogo de Variáveis (Tabela 18.1)</button>
            </div>

            <!-- SUB-ABA 1: EXPORTADOR PI -->
            <div id="subview-pi-export" class="space-y-4">
                <div class="card p-5">
                    <div class="flex flex-wrap justify-between items-center gap-4 mb-4">
                        <div>
                            <h3 class="font-bold text-sm text-white">Gerador de Série Temporal Multivariável com Ruído Gaussiano</h3>
                            <p class="text-xs text-slate-400">Gera snapshots industriais realistas calibrados (σ ≈ 0.5%) com carimbo de data/hora ISO 8601 e alarmes ISA 18.2.</p>
                        </div>
                        <div class="flex items-center gap-3">
                            <div class="flex items-center gap-2 text-xs">
                                <label class="text-slate-400">Snapshots:</label>
                                <select id="pi-num-snapshots" class="bg-slate-900 border border-slate-700 rounded px-2.5 py-1 text-white">
                                    <option value="20">20 registros</option>
                                    <option value="60" selected>60 registros (1 hora)</option>
                                    <option value="180">180 registros (3 horas)</option>
                                    <option value="500">500 registros</option>
                                </select>
                            </div>
                            <button onclick="gerarExportarPiCsv()" class="bg-blue-600 hover:bg-blue-500 text-xs px-4 py-2 rounded-lg font-bold text-white transition flex items-center gap-1.5 shadow">
                                <span>⚡</span> Gerar Dados PI
                            </button>
                            <button onclick="downloadPiCsv()" id="btn-dl-csv" disabled class="bg-emerald-700 hover:bg-emerald-600 disabled:opacity-50 disabled:cursor-not-allowed text-xs px-4 py-2 rounded-lg font-bold text-white transition flex items-center gap-1.5 shadow">
                                <span>📥</span> Baixar CSV (PI DataLink)
                            </button>
                        </div>
                    </div>

                    <!-- Tabela de Pré-visualização -->
                    <div class="overflow-x-auto text-xs font-mono max-h-96 rounded border border-slate-800">
                        <table class="w-full text-left">
                            <thead class="bg-slate-900 text-slate-400 border-b border-slate-800 sticky top-0">
                                <tr>
                                    <th class="p-2">Timestamp</th>
                                    <th class="p-2">Tag PI</th>
                                    <th class="p-2">Descrição</th>
                                    <th class="p-2">Ponto</th>
                                    <th class="p-2">Valor</th>
                                    <th class="p-2">Unidade</th>
                                    <th class="p-2">Qualidade</th>
                                    <th class="p-2">Status ISA 18.2</th>
                                </tr>
                            </thead>
                            <tbody id="tbody-pi-preview" class="divide-y divide-slate-800/60 bg-slate-900/30">
                                <tr><td colspan="8" class="p-4 text-center text-slate-400 font-medium">Clique em "Gerar Dados PI" para visualizar a telemetria sintética multivariável.</td></tr>
                            </tbody>
                        </table>
                    </div>
                </div>
            </div>

            <!-- SUB-ABA 2: IMPORTADOR PI (SUBIR DADOS) -->
            <div id="subview-pi-import" class="hidden space-y-4">
                <div class="card p-5">
                    <h3 class="font-bold text-sm text-white mb-1">Importação offline de telemetria (CSV / JSON)</h3>
                    <p class="text-xs text-slate-400 mb-4">Processamento na instância local do aplicativo, sem conexão, credenciais ou SDK do OSIsoft PI. Aceita arquivos longos e largos de qualquer instalação; aliases adaptam os nomes das tags e o EKF só usa observações efetivamente importadas.</p>

                    <div class="grid grid-cols-1 xl:grid-cols-2 gap-6">
                        <div class="space-y-3">
                            <label class="text-xs text-slate-300 font-semibold block">1. Selecionar arquivo do computador (.csv, .json, .txt)</label>
                            <input type="file" id="input-pi-file" accept=".csv,.json,.txt" onchange="lerArquivoPi(event)" class="w-full text-xs text-slate-400 file:mr-4 file:py-2 file:px-4 file:rounded file:border-0 file:text-xs file:font-semibold file:bg-blue-600 file:text-white hover:file:bg-blue-500 cursor-pointer bg-slate-900 p-2 rounded border border-slate-700">

                            <label class="text-xs text-slate-300 font-semibold block pt-2">Ou cole o conteúdo CSV / JSON:</label>
                            <textarea id="txt-pi-import" rows="8" placeholder="timestamp,tag,valor,unidade,qualidade&#10;2026-11-17T10:00:00Z,Empresa.Flow,0.20,kg/s,Good&#10;2026-11-17T10:00:00Z,Empresa.Temp,35.0,°C,Good" class="w-full bg-slate-900 border border-slate-700 rounded p-2.5 text-xs font-mono text-white"></textarea>

                            <details class="bg-slate-900/60 border border-slate-800 rounded p-3">
                                <summary class="text-xs font-bold text-slate-300 cursor-pointer">Mapeamento e incertezas</summary>
                                <div class="space-y-3 mt-3">
                                    <label class="text-xs text-slate-400 block">Aliases em JSON, de tag original para canal canônico:
                                        <textarea id="txt-pi-aliases" rows="4" class="mt-1 w-full bg-slate-950 border border-slate-700 rounded p-2 text-xs font-mono text-white">{}</textarea>
                                    </label>
                                    <p class="text-[11px] text-slate-500">Ex.: {"Empresa.Flow":"DT_M_DOT_SECO","Empresa.Temp":"IC_TAC_OUT"}. A ausência dos canais obrigatórios interrompe a análise, sem substituição fictícia.</p>
                                    <div class="grid grid-cols-1 md:grid-cols-3 gap-2">
                                        <label class="text-xs text-slate-400">Alinhamento [s]
                                            <input id="pi-tolerancia-alinhamento" type="number" value="60" min="0" max="3600" step="1" class="mt-1 w-full bg-slate-950 border border-slate-700 rounded p-2 text-xs text-white">
                                        </label>
                                        <label class="text-xs text-slate-400">σ vazão [kg/s]
                                            <input id="pi-sigma-m-dot" type="number" value="0.0001" min="0.0000001" step="0.0001" class="mt-1 w-full bg-slate-950 border border-slate-700 rounded p-2 text-xs text-white">
                                        </label>
                                        <label class="text-xs text-slate-400">σ temperatura [K]
                                            <input id="pi-sigma-temperatura" type="number" value="1.0" min="0.000001" step="0.1" class="mt-1 w-full bg-slate-950 border border-slate-700 rounded p-2 text-xs text-white">
                                        </label>
                                    </div>
                                </div>
                            </details>

                            <div class="flex gap-2">
                                <button id="btn-analisar-pi" onclick="processarDadosPiImportados()" class="flex-1 bg-emerald-600 hover:bg-emerald-500 disabled:opacity-50 text-xs px-4 py-2.5 rounded-lg font-bold text-white transition flex items-center justify-center gap-1.5 shadow">
                                    <span>🔍</span> Analisar dados locais
                                </button>
                                <button onclick="inserirExemploPi()" class="bg-slate-700 hover:bg-slate-600 text-xs px-3 py-2.5 rounded-lg font-bold text-white transition flex items-center justify-center gap-1 shadow">
                                    <span>📋</span> Exemplo offline
                                </button>
                            </div>
                            <p class="text-[11px] text-slate-500">Canais EKF: <code>DT_M_DOT_SECO</code> [kg/s] e <code>IC_TAC_OUT</code> [°C]. O diagnóstico multimecanismo é calculado apenas se houver outras tags compatíveis com o classificador.</p>
                        </div>

                        <div class="bg-slate-900/80 p-4 rounded-lg border border-slate-800">
                            <h4 class="font-bold text-xs text-slate-200 uppercase mb-2">📋 Resultado calculado</h4>
                            <div id="import-res-status" class="text-xs text-slate-400 space-y-2">
                                <div class="p-3 bg-slate-800/60 rounded border border-slate-700">
                                    Nenhum arquivo analisado. CSV com vírgula ou ponto e vírgula e JSON são aceitos; timestamps sem fuso são usados apenas para ordenação e alinhamento temporal.
                                </div>
                            </div>
                        </div>
                    </div>
                    <div id="import-preview-container" class="hidden mt-5">
                        <h4 class="font-bold text-xs text-slate-200 mb-2">Prévia normalizada — primeiros 10 registros</h4>
                        <div id="import-preview" class="overflow-x-auto text-xs"></div>
                    </div>
                </div>
            </div>

            <!-- SUB-ABA 3: CATÁLOGO DE VARIÁVEIS (TABELA 18.1) -->
            <div id="subview-pi-catalogo" class="hidden space-y-4">
                <div class="card p-5">
                    <div class="flex justify-between items-center mb-4">
                        <div>
                            <h3 class="font-bold text-sm text-white">Catálogo & Formatação de Variáveis Industriais (Tabela 18.1)</h3>
                            <p class="text-xs text-slate-400">Mapeamento completo das 26+ variáveis instrumentadas de telemetria, faixas normativas e alarmes ISA 18.2.</p>
                        </div>
                        <input type="text" id="filtro-tags-pi" placeholder="🔍 Filtrar por tag ou ponto..." oninput="filtrarCatalogoTags()" class="bg-slate-900 border border-slate-700 rounded px-3 py-1.5 text-xs text-white w-64">
                    </div>

                    <div class="overflow-x-auto text-xs font-mono max-h-96 rounded border border-slate-800">
                        <table class="w-full text-left">
                            <thead class="bg-slate-900 text-slate-400 border-b border-slate-800 sticky top-0">
                                <tr>
                                    <th class="p-2">Tag PI</th>
                                    <th class="p-2">Descrição Técnica</th>
                                    <th class="p-2">Ponto</th>
                                    <th class="p-2">Tipo</th>
                                    <th class="p-2">Faixa [Min, Max]</th>
                                    <th class="p-2">Limiares ISA 18.2 [LL / L / H / HH]</th>
                                    <th class="p-2">Fundamentação</th>
                                </tr>
                            </thead>
                            <tbody id="tbody-catalogo-tags" class="divide-y divide-slate-800/60 bg-slate-900/30"></tbody>
                        </table>
                    </div>
                </div>
            </div>
        </section>

        <!-- ============================================================== -->
        <!-- ABA 3: DIAGNÓSTICO & IA -->
        <!-- ============================================================== -->
        <section id="view-diagnostico" class="hidden space-y-6">
            <div class="flex gap-2 border-b border-slate-800 pb-2 text-xs font-bold">
                <button onclick="setSubTabDiag('lab')" id="subtab-diag-lab" class="subtab-btn active px-3 py-1.5 rounded transition">🚨 Laboratório de Falhas & Classificador m̂_falha</button>
                <button onclick="setSubTabDiag('motores')" id="subtab-diag-motores" class="subtab-btn px-3 py-1.5 rounded text-slate-400 hover:text-white transition">🧠 Motores de IA (EKF · VAE · PIML · MPC · PSO)</button>
            </div>

            <!-- SUB-ABA 1: LABORATÓRIO -->
            <div id="subview-diag-lab" class="space-y-6">
                <div class="card p-5">
                    <h3 class="font-bold text-sm text-white mb-2">Injeção Controlada de Falha Operacional</h3>
                    <p class="text-xs text-slate-400 mb-4">Selecione um dos oito mecanismos atualmente simuláveis no núcleo Rust e injete severidade percentual para comparar o desvio de telemetria.</p>
                    <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                        <div>
                            <label class="text-xs text-slate-400 block mb-1">Mecanismo de Falha a Injetar</label>
                            <select id="sel-lab-mec" onchange="atualizarLabFalha()" class="w-full bg-slate-900 border border-slate-700 rounded px-3 py-2 text-xs text-white"></select>
                        </div>
                        <div>
                            <div class="flex justify-between text-xs text-slate-400 mb-1">
                                <span>Severidade da Falha Injetada:</span>
                                <span id="v-lab-sev" class="text-amber-400 font-mono">75%</span>
                            </div>
                            <input type="range" id="sl-lab-sev" min="0" max="100" value="75" step="5" oninput="atualizarLabFalha()" class="w-full accent-amber-500">
                        </div>
                    </div>
                </div>

                <!-- Classificador Automático -->
                <div class="card p-5">
                    <div class="flex justify-between items-center mb-4">
                        <div>
                            <h3 class="font-bold text-sm text-white">🤖 Diagnóstico Automático via Gêmeo Digital (Classificador m̂_falha)</h3>
                            <p class="text-xs text-slate-400">Busca por resíduo mínimo normalizado ponderado sobre todas as hipóteses m ∈ M (Eq. 29.2).</p>
                        </div>
                        <button onclick="executarClassificador()" class="bg-blue-600 hover:bg-blue-500 text-xs px-3 py-1.5 rounded font-bold text-white">Reavaliar Resíduos</button>
                    </div>

                    <div class="grid grid-cols-1 sm:grid-cols-3 gap-4 text-xs mb-4">
                        <div class="bg-slate-900 p-3 rounded"><span class="text-slate-400 block">Hipótese de Menor Resíduo:</span><span id="diag-top-nome" class="font-bold text-blue-400 text-sm">--</span></div>
                        <div class="bg-slate-900 p-3 rounded"><span class="text-slate-400 block">Peso Relativo (não calibrado):</span><span id="diag-top-prob" class="font-bold text-emerald-400 text-sm">--</span></div>
                        <div class="bg-slate-900 p-3 rounded"><span class="text-slate-400 block">Auditoria do Cenário:</span><span id="diag-top-status" class="font-bold text-slate-300 text-sm">--</span></div>
                    </div>

                    <div class="grid grid-cols-2 md:grid-cols-4 gap-3 text-xs mb-4">
                        <div class="bg-slate-900 p-3 rounded"><span class="text-slate-400 block">KPI do Mecanismo</span><span id="lab-kpi-nome" class="font-bold text-slate-200">--</span></div>
                        <div class="bg-slate-900 p-3 rounded"><span class="text-slate-400 block">Referência</span><span id="lab-kpi-base" class="font-mono text-slate-200">--</span></div>
                        <div class="bg-slate-900 p-3 rounded"><span class="text-slate-400 block">Com Falha</span><span id="lab-kpi-falha" class="font-mono text-amber-400">--</span></div>
                        <div class="bg-slate-900 p-3 rounded"><span class="text-slate-400 block">Variação</span><span id="lab-kpi-delta" class="font-mono text-slate-200">--</span></div>
                    </div>
                    <p id="lab-erro" class="hidden text-xs text-red-400 mb-3"></p>
                    <p class="text-xs text-slate-400 mb-4">As hipóteses usam severidade máxima. O peso relativo deriva do resíduo e não é probabilidade calibrada; uma divergência entre diagnóstico e cenário injetado é um resultado de auditoria, não uma confirmação automática.</p>

                    <div class="grid grid-cols-1 md:grid-cols-2 gap-6">
                        <div>
                            <h4 class="text-xs font-bold text-slate-300 mb-2">Hipóteses Diagnosticadas</h4>
                            <div id="diag-ranking-bars" class="space-y-2"></div>
                        </div>
                        <div>
                            <h4 class="text-xs font-bold text-slate-300 mb-2">Contribuição das Tags para J(m) da Hipótese Líder</h4>
                            <canvas id="chart-residuo" height="180"></canvas>
                        </div>
                    </div>
                </div>
            </div>

            <!-- SUB-ABA 2: MOTORES DE IA -->
            <div id="subview-diag-motores" class="hidden space-y-6">
                <div class="grid grid-cols-1 md:grid-cols-2 gap-6">
                    <div class="card p-5">
                        <div class="flex justify-between items-center mb-3">
                            <h4 class="font-bold text-sm text-white">1. EKF — Estimação de Folga LP (δ) & Auditoria NIS</h4>
                            <button onclick="rodarEkf()" class="text-xs bg-slate-700 hover:bg-slate-600 px-2 py-1 rounded">Rodar EKF</button>
                        </div>
                        <canvas id="chart-ekf" height="170"></canvas>
                    </div>

                    <div class="card p-5">
                        <div class="flex justify-between items-center mb-3">
                            <h4 class="font-bold text-sm text-white">2. PSO — Otimização Global de Setpoint (Eq. 24.3)</h4>
                            <button onclick="rodarPso()" class="text-xs bg-blue-600 hover:bg-blue-500 px-2.5 py-1 rounded text-white font-bold">Otimizar π*</button>
                        </div>
                        <div id="pso-res-box" class="text-xs font-mono text-emerald-400 mb-2">Clique em 'Otimizar π*' para executar o enxame.</div>
                        <canvas id="chart-pso" height="150"></canvas>
                    </div>
                </div>
            </div>
        </section>

        <!-- ============================================================== -->
        <!-- ABA 4: SISTEMA & DINÂMICA -->
        <!-- ============================================================== -->
        <section id="view-sistema" class="hidden space-y-6">
            <div class="flex gap-2 border-b border-slate-800 pb-2 text-xs font-bold">
                <button onclick="setSubTabSis('din')" id="subtab-sis-din" class="subtab-btn active px-3 py-1.5 rounded transition">📈 Dinâmica Temporal (VSD vs Carga/Alívio)</button>
                <button onclick="setSubTabSis('psa')" id="subtab-sis-psa" class="subtab-btn px-3 py-1.5 rounded text-slate-400 hover:text-white transition">🌀 Secagem PSA (Gantt & Ciclagem)</button>
                <button onclick="setSubTabSis('mpc')" id="subtab-sis-mpc" class="subtab-btn px-3 py-1.5 rounded text-slate-400 hover:text-white transition">🎯 Controle MPC Antecipativo</button>
            </div>

            <div id="subview-sis-din" class="space-y-4">
                <div class="card p-5">
                    <div class="flex flex-wrap justify-between items-center gap-4 mb-3">
                        <div>
                            <h3 class="font-bold text-sm text-white">📈 Visão Transiente de Vasos de Pressão & Trens de Compressão</h3>
                            <p class="text-xs text-slate-400">Evolução temporal contínua da pressão no vaso P_vaso(t), sucção P_in(t) e descarga P_out(t) frente a perturbações de demanda, monitorando conformidade com a PMTA (ASME VIII) e P_mín.</p>
                        </div>
                        <div class="flex flex-wrap items-center gap-2">
                            <div class="flex items-center gap-1.5 bg-slate-900 px-2 py-1 rounded border border-slate-700 text-xs">
                                <label class="text-slate-400">Tempo Total (T_sim):</label>
                                <select id="din-sel-tsim" onchange="rodarDinamicaAtual()" class="bg-transparent text-white font-bold font-mono">
                                    <option value="10.0">10 min</option>
                                    <option value="30.0" selected>30 min (Padrão)</option>
                                    <option value="60.0">60 min (1h)</option>
                                    <option value="120.0">120 min (2h)</option>
                                </select>
                            </div>
                            <div class="flex items-center gap-1.5 bg-slate-900 px-2 py-1 rounded border border-slate-700 text-xs">
                                <label class="text-slate-400">Passo (Δt):</label>
                                <select id="din-sel-dt" onchange="rodarDinamicaAtual()" class="bg-transparent text-white font-bold font-mono">
                                    <option value="0.1">0.1 s (10 Hz)</option>
                                    <option value="0.5" selected>0.5 s (2 Hz)</option>
                                    <option value="1.0">1.0 s (1 Hz)</option>
                                    <option value="2.0">2.0 s</option>
                                </select>
                            </div>
                            <div class="flex items-center gap-1.5 bg-slate-900 px-2 py-1 rounded border border-slate-700 text-xs">
                                <label class="text-slate-400">Volume Vaso:</label>
                                <select id="din-sel-vvaso" onchange="rodarDinamicaAtual()" class="bg-transparent text-white font-bold font-mono">
                                    <option value="1.0">1.0 m³</option>
                                    <option value="2.0" selected>2.0 m³ (Padrão)</option>
                                    <option value="5.0">5.0 m³</option>
                                    <option value="10.0">10.0 m³</option>
                                </select>
                            </div>
                            <button onclick="rodarDinamica('VSD')" id="btn-din-vsd" class="bg-blue-600 hover:bg-blue-500 text-xs px-3 py-1.5 rounded font-bold text-white shadow">Modo VSD</button>
                            <button onclick="rodarDinamica('CARGA_ALIVIO')" id="btn-din-ca" class="bg-slate-700 hover:bg-slate-600 text-xs px-3 py-1.5 rounded font-bold text-white shadow">Carga / Alívio</button>
                        </div>
                    </div>

                    <!-- Indicador do Método Numérico -->
                    <div class="flex justify-between items-center bg-slate-900/80 px-3 py-2 rounded border border-slate-800 text-[11px] font-mono">
                        <span class="text-slate-300"><b>Resolvedor Numérico:</b> Balanço Diferencial Contínuo dP/dt = (RT/V)·(ṁ_in - ṁ_out) [Euler Explícito Acoplado]</span>
                        <span id="din-integracao-info" class="text-blue-400 font-bold">N = 3.600 passos de integração | Δt = 0.5s | T = 30.0 min</span>
                    </div>

                    <!-- Métricas Transientes de Integridade ASME VIII -->
                    <div class="grid grid-cols-2 md:grid-cols-5 gap-3 text-xs mb-4">
                        <div class="bg-slate-900 p-3 rounded border border-slate-800">
                            <span class="text-slate-400 block text-[10px] uppercase font-bold">🛡️ Integridade ASME VIII</span>
                            <span id="din-kpi-asme" class="text-emerald-400 font-bold text-sm">✅ DENTRO DOS LIMITES</span>
                        </div>
                        <div class="bg-slate-900 p-3 rounded border border-slate-800">
                            <span class="text-slate-400 block text-[10px] uppercase font-bold">🔴 PMTA Máxima Admissível</span>
                            <span id="din-kpi-pmta" class="text-red-400 font-bold text-sm">10.0 bar abs</span>
                        </div>
                        <div class="bg-slate-900 p-3 rounded border border-slate-800">
                            <span class="text-slate-400 block text-[10px] uppercase font-bold">🟠 P_mín Crítica de Rede</span>
                            <span id="din-kpi-pmin" class="text-amber-400 font-bold text-sm">6.0 bar abs</span>
                        </div>
                        <div class="bg-slate-900 p-3 rounded border border-slate-800">
                            <span class="text-slate-400 block text-[10px] uppercase font-bold">⏱️ Máxima Taxa dP/dt</span>
                            <span id="din-kpi-dpdt" class="text-blue-400 font-bold text-sm">-- bar/min</span>
                        </div>
                        <div class="bg-slate-900 p-3 rounded border border-slate-800">
                            <span class="text-slate-400 block text-[10px] uppercase font-bold">⚡ Energia no Período</span>
                            <span id="din-kpi-energia" class="text-white font-bold text-sm">-- kWh</span>
                        </div>
                    </div>

                    <!-- Gráfico 1: Pressões de Vaso, Descarga e Sucção -->
                    <div class="mb-4">
                        <h4 class="text-xs font-bold text-slate-300 mb-1.5">1. Perfil Temporal de Pressões: Vaso Pulmão P_vaso(t), Descarga Compressor P_out(t) e Sucção P_in(t)</h4>
                        <canvas id="chart-dinamica" height="170"></canvas>
                    </div>

                    <!-- Gráfico 2: Balanço de Vazões de Massa e Modulação do Acionamento -->
                    <div>
                        <h4 class="text-xs font-bold text-slate-300 mb-1.5">2. Balanço Dinâmico de Vazão Mássica: ṁ_comp(t) vs ṁ_demanda(t) e Potência Elétrica [kW]</h4>
                        <canvas id="chart-dinamica-vazao" height="150"></canvas>
                    </div>
                </div>
            </div>

            <div id="subview-sis-psa" class="hidden space-y-4">
                <div class="card p-5">
                    <h3 class="font-bold text-sm text-white mb-2">Cronograma de Rodízio das Torres PSA (Gantt)</h3>
                    <canvas id="chart-psa-gantt" height="120"></canvas>
                </div>
                <div class="grid grid-cols-1 md:grid-cols-2 gap-6">
                    <div class="card p-5">
                        <h4 class="font-bold text-xs text-slate-300 mb-2">Evolução da Capacidade Adsortiva (Eq. 15.1)</h4>
                        <canvas id="chart-psa-cap" height="160"></canvas>
                    </div>
                    <div class="card p-5">
                        <h4 class="font-bold text-xs text-slate-300 mb-2">Ponto de Orvalho Combinado na Saída (PDP °C)</h4>
                        <canvas id="chart-psa-pdp" height="160"></canvas>
                    </div>
                </div>
            </div>

            <div id="subview-sis-mpc" class="hidden space-y-4">
                <div class="card p-5">
                    <div class="flex justify-between items-center mb-3">
                        <h3 class="font-bold text-sm text-white">Controle Preditivo Baseado em Modelo — MPC (Cap. 24)</h3>
                        <button onclick="rodarMpc()" class="bg-blue-600 text-xs px-3 py-1.5 rounded font-bold text-white">Simular MPC</button>
                    </div>
                    <canvas id="chart-mpc" height="180"></canvas>
                </div>
            </div>
        </section>

        <!-- ============================================================== -->
        <!-- ABA 5: ARENA DE TREINAMENTO -->
        <!-- ============================================================== -->
        <section id="view-treinamento" class="hidden space-y-6">
            <div class="card p-6 border-purple-800">
                <div class="flex flex-col gap-3 lg:flex-row lg:items-start lg:justify-between mb-4">
                    <div>
                        <h2 class="text-lg font-bold text-white flex items-center gap-2"><span>🎯</span> Arena de Treinamento e Exame Cego</h2>
                        <p class="text-xs text-slate-400">Ambiente de capacitação para operadores offshore. Analise a telemetria do cenário cego e submeta o diagnóstico.</p>
                    </div>
                    <div class="flex flex-wrap gap-2">
                        <select id="treino-nivel" class="bg-slate-900 border border-slate-700 text-xs rounded px-3 py-1.5 text-white">
                            <option value="Iniciante">Nível: Iniciante</option>
                            <option value="Intermediario" selected>Nível: Intermediário</option>
                            <option value="Avancado">Nível: Avançado</option>
                        </select>
                        <button onclick="novoCasoTreinamento()" class="shrink-0 whitespace-nowrap bg-purple-600 hover:bg-purple-500 text-xs px-4 py-1.5 rounded font-bold text-white shadow">🎲 Gerar Novo Caso Cego</button>
                    </div>
                </div>

                <div class="grid grid-cols-1 lg:grid-cols-3 gap-3 mb-4">
                    <div class="bg-slate-900/60 border border-slate-700 rounded-lg p-3">
                        <div class="text-[10px] uppercase tracking-wider text-purple-300 font-bold">Passo 1</div>
                        <div class="text-sm font-bold text-white mt-1">Escolha o nível</div>
                        <p class="text-[11px] text-slate-400 mt-1">Iniciante tem sintomas evidentes; Avançado e Mestre exigem correlação entre tags.</p>
                    </div>
                    <div class="bg-slate-900/60 border border-slate-700 rounded-lg p-3">
                        <div class="text-[10px] uppercase tracking-wider text-purple-300 font-bold">Passo 2</div>
                        <div class="text-sm font-bold text-white mt-1">Leia a telemetria</div>
                        <p class="text-[11px] text-slate-400 mt-1">Compare P_LP, T_LP, P_HP e SPC com o comportamento saudável do trem.</p>
                    </div>
                    <div class="bg-slate-900/60 border border-slate-700 rounded-lg p-3">
                        <div class="text-[10px] uppercase tracking-wider text-purple-300 font-bold">Passo 3</div>
                        <div class="text-sm font-bold text-white mt-1">Submeta o diagnóstico</div>
                        <p class="text-[11px] text-slate-400 mt-1">Informe mecanismo e severidade; o parecer aponta acertos e lacunas.</p>
                    </div>
                </div>

                <div id="treino-painel" class="hidden space-y-6 pt-4 border-t border-slate-700">
                    <div class="fase-header">📡 FASE 1 — OBSERVAÇÃO DE TELEMETRIA DO CENÁRIO</div>
                    
                    <div class="grid grid-cols-2 md:grid-cols-4 gap-4 text-xs font-mono p-3.5 bg-slate-900 rounded border border-slate-800">
                        <div>P_LP: <span id="t-plp" class="text-blue-400 font-bold">-- bar</span></div>
                        <div>T_LP: <span id="t-tlp" class="text-amber-400 font-bold">-- °C</span></div>
                        <div>P_HP: <span id="t-php" class="text-blue-400 font-bold">-- bar</span></div>
                        <div>SPC: <span id="t-spc" class="text-emerald-400 font-bold">-- kW·min/m³</span></div>
                    </div>

                    <div class="fase-header">🔎 FASE 2 — LEITURA E HIPÓTESE</div>
                    <div class="grid grid-cols-1 md:grid-cols-3 gap-3 text-xs">
                        <div class="bg-slate-900/60 border border-slate-700 rounded-lg p-3">
                            <div class="font-bold text-slate-200">Subsistema</div>
                            <p class="text-slate-400 mt-1">A alteração está na geração (LP/HP), no tratamento térmico ou na rede?</p>
                        </div>
                        <div class="bg-slate-900/60 border border-slate-700 rounded-lg p-3">
                            <div class="font-bold text-slate-200">Mecanismo</div>
                            <p class="text-slate-400 mt-1">Folga, fouling, filtro, secador ou instrumentação? Use a tendência das tags.</p>
                        </div>
                        <div class="bg-slate-900/60 border border-slate-700 rounded-lg p-3">
                            <div class="font-bold text-slate-200">Severidade</div>
                            <p class="text-slate-400 mt-1">Compare o desvio com a faixa saudável para estimar 0,0 a 1,0.</p>
                        </div>
                    </div>

                    <div class="fase-header">📝 FASE 3 — FORMULÁRIO DIAGNÓSTICO</div>
                    <div class="grid grid-cols-1 md:grid-cols-2 gap-4 text-xs">
                        <div>
                            <label class="text-slate-400 block mb-1 font-semibold">1. Qual é a Causa-Raiz Física?</label>
                            <select id="ans-mec" class="w-full bg-slate-900 border border-slate-700 rounded px-3 py-2 text-white font-medium"></select>
                        </div>
                        <div>
                            <label class="text-slate-400 block mb-1 font-semibold">2. Severidade Diagnosticada (0.0 a 1.0)</label>
                            <input id="ans-sev" type="number" step="0.05" min="0" max="1" value="0.5" class="w-full bg-slate-900 border border-slate-700 rounded px-3 py-2 text-white font-mono">
                        </div>
                    </div>

                    <button onclick="submeterTreinamento()" class="w-full bg-blue-600 hover:bg-blue-500 text-xs font-bold py-2.5 rounded-lg text-white shadow">🏁 Submeter Avaliação Diagnóstica</button>

                    <!-- Resultado da Avaliação -->
                    <div id="treino-resultado" class="hidden p-5 rounded-lg text-sm border space-y-3">
                        <div class="flex justify-between items-center">
                            <div class="text-base font-bold" id="tr-score-txt">Pontuação: -- / 100</div>
                            <span id="tr-badge-aprov" class="text-xs px-2 py-0.5 rounded font-bold">--</span>
                        </div>
                        <div class="progress-bar-outer"><div id="tr-score-bar" class="progress-bar-inner" style="width:0%;"></div></div>
                        <div class="text-xs text-slate-300" id="tr-parecer">--</div>
                        <div class="text-xs text-slate-400 pt-2 border-t border-slate-700/80" id="tr-explicacao">--</div>
                    </div>
                    <div class="text-[11px] text-slate-400 pt-2 border-t border-slate-700/80">Aprofunde a anatomia e o diagnóstico na <button onclick="setTab('trilha')" class="text-indigo-300 underline">Trilha Didática</button>.</div>
                </div>
            </div>
        </section>

        <!-- ============================================================== -->
        <!-- ABA 6: TRILHA DIDÁTICA -->
        <!-- ============================================================== -->
        <section id="view-trilha" class="hidden space-y-6">
            <div class="card p-6 border-emerald-800">
                <div class="flex flex-col gap-3 lg:flex-row lg:items-start lg:justify-between mb-4">
                    <div>
                        <h2 class="text-lg font-bold text-white flex items-center gap-2"><span>📚</span> Trilha Didática: Anatomia e Diagnóstico</h2>
                        <p class="text-xs text-slate-400">Módulos teóricos e quizzes para operadores e técnicos de manutenção.</p>
                    </div>
                    <div class="flex flex-wrap gap-2">
                        <select id="trilha-filtro-topico" onchange="filtrarTrilha()" class="bg-slate-900 border border-slate-700 text-xs rounded px-3 py-1.5 text-white">
                            <option value="">Todos os tópicos</option>
                            <option value="anatomia">Anatomia</option>
                            <option value="operacao">Operação</option>
                            <option value="diagnostico">Diagnóstico</option>
                        </select>
                        <button onclick="atualizarProgressoTrilha()" class="shrink-0 whitespace-nowrap bg-emerald-600 hover:bg-emerald-500 text-xs px-4 py-1.5 rounded font-bold text-white shadow">📊 Progresso</button>
                    </div>
                </div>

                <div id="trilha-progresso-card" class="hidden mb-6 p-4 bg-slate-900/70 rounded border border-slate-800">
                    <h3 class="text-sm font-bold text-white mb-2">Progresso da Trilha</h3>
                    <div class="grid grid-cols-2 md:grid-cols-4 gap-4 text-xs font-mono mb-2">
                        <div><span class="text-slate-400">Total:</span> <span id="tp-total" class="text-white font-bold">--</span></div>
                        <div><span class="text-slate-400">Concluídos:</span> <span id="tp-concluidos" class="text-emerald-400 font-bold">--</span></div>
                        <div><span class="text-slate-400">% Concluídos:</span> <span id="tp-pct" class="text-blue-400 font-bold">--</span></div>
                        <div><span class="text-slate-400">Score Médio:</span> <span id="tp-score" class="text-amber-400 font-bold">--</span></div>
                    </div>
                    <div class="progress-bar-outer"><div id="tp-bar" class="progress-bar-inner bg-emerald-500" style="width:0%;"></div></div>
                    <div id="tp-modulos" class="mt-3 space-y-1 text-xs"></div>
                </div>

                <div id="trilha-modulos-lista" class="space-y-4"></div>

                <div id="trilha-quiz-painel" class="hidden mt-6 p-5 bg-slate-900/70 rounded border border-slate-800 space-y-4">
                    <div class="flex justify-between items-start">
                        <h3 id="trilha-quiz-titulo" class="text-base font-bold text-white">--</h3>
                        <button onclick="fecharQuizTrilha()" class="text-xs bg-slate-700 hover:bg-slate-600 text-white px-2 py-1 rounded">✕ Fechar</button>
                    </div>
                    <div id="trilha-quiz-conteudo" class="space-y-4"></div>
                    <button onclick="submeterQuizTrilha()" class="w-full bg-emerald-600 hover:bg-emerald-500 text-xs font-bold py-2.5 rounded-lg text-white shadow">🏁 Submeter Respostas</button>
                    <div id="trilha-quiz-resultado" class="hidden p-4 rounded-lg text-sm border space-y-2"></div>
                </div>

                <div id="trilha-slides-painel" class="hidden mt-6 p-5 bg-slate-900/70 rounded border border-slate-800 space-y-3">
                    <div class="flex justify-between items-start gap-3">
                        <h3 id="trilha-slides-titulo" class="text-base font-bold text-white">Apresentação</h3>
                        <button onclick="fecharSlidesTrilha()" class="text-xs bg-slate-700 hover:bg-slate-600 text-white px-2 py-1 rounded">✕ Fechar</button>
                    </div>
                    <div class="flex flex-wrap items-center gap-2 pt-3 border-t border-slate-700">
                        <button id="btn-narrar" onclick="alternarNarracao()" class="bg-cyan-600 hover:bg-cyan-500 text-white px-3 py-1.5 rounded font-bold text-xs shadow">▶ Ouvir narração</button>
                        <button onclick="pararNarracao()" class="bg-slate-700 hover:bg-slate-600 text-white px-3 py-1.5 rounded text-xs">⏹ Parar</button>
                        <label class="flex items-center gap-1.5 text-xs text-slate-300">
                            <input type="checkbox" id="narracao-auto" checked class="accent-emerald-500"> Avançar sozinho
                        </label>
                        <label class="flex items-center gap-1.5 text-xs text-slate-300">
                            Voz:
                            <select id="narradora-voz" onchange="selecionarVoz(this.value)" class="bg-slate-950 border border-slate-700 rounded px-2 py-1 text-xs text-white max-w-[220px]">
                                <option value="">Carregando vozes…</option>
                            </select>
                        </label>
                    </div>
                    <div id="trilha-narracao-texto" class="text-xs text-slate-300 leading-relaxed bg-slate-950/60 p-3 rounded border border-slate-800" aria-live="polite">A narração aparece aqui, slide a slide.</div>
                    <p class="text-[10px] text-slate-500">Áudio neural pt-BR gravado por slide; se o arquivo não tocar, o navegador usa a voz pt-BR instalada. Sotaque carioca aproximado.</p>

                    <div class="flex items-center gap-2">
                        <button id="trilha-slide-prev" onclick="slideTrilhaAnterior()" class="shrink-0 bg-slate-700 hover:bg-slate-600 disabled:opacity-40 text-white px-3 py-2 rounded" aria-label="Slide anterior">◀</button>
                        <img id="trilha-slide-img" alt="Slide da apresentação de treinamento" class="w-full max-h-[70vh] object-contain rounded border border-slate-700 bg-white" />
                        <button id="trilha-slide-next" onclick="slideTrilhaProximo()" class="shrink-0 bg-slate-700 hover:bg-slate-600 disabled:opacity-40 text-white px-3 py-2 rounded" aria-label="Próximo slide">▶</button>
                    </div>
                    <div class="flex justify-between items-center text-xs text-slate-400">
                        <span id="trilha-slide-contador">--</span>
                        <a id="trilha-slide-link" href='#' target="_blank" rel="noopener" class="underline hover:text-white">Abrir imagem</a>
                    </div>
                    <div id="narradora" class="narradora oculta" role="status" aria-live="polite">
                        <style>
                            .narradora { position: fixed; right: 10px; bottom: 4px; z-index: 90; display: flex; flex-direction: column; align-items: center; gap: 2px; width: 170px; padding: 0; background: transparent; border: 0; box-shadow: none; pointer-events: none; }
                            .narradora.oculta { display: none; }
                            .narradora .avatar-luma { position: relative; width: 160px; height: 160px; flex: 0 0 auto; background: transparent; border: 0; border-radius: 0; overflow: visible; }
                            .narradora .avatar-luma img { width: 100%; height: 100%; display: block; object-fit: contain; filter: drop-shadow(0 12px 18px rgba(0,0,0,.32)); }
                            .narradora .boca-svg { position: absolute; left: 50%; top: 77.5%; width: 17%; transform: translate(-50%, -50%); opacity: 0; transition: opacity .12s linear; overflow: visible; }
                            .narradora .avatar-luma.narrando .boca-svg { opacity: 1; }
                            .narradora .avatar-luma[data-angulo="esquerda"] .boca-svg { left: 52.8%; }
                            .narradora .avatar-luma[data-angulo="direita"] .boca-svg { left: 47.2%; }
                            .narradora .boca-svg path { fill: #2a090c; stroke: #8f3c40; stroke-width: 3.2; stroke-linejoin: round; }
                            .narradora.falando img { animation: luma-pulso 1.1s infinite ease-in-out; }
                            .narradora-texto { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
                            .narradora-texto { align-items: center; text-shadow: 0 1px 6px rgba(0,0,0,.8); }
                            .narradora-texto strong { color: #f8fafc; font-size: 13px; letter-spacing: .04em; }
                            .narradora-texto span { color: #cbd5e1; font-size: 10px; line-height: 1.35; }
                            .narradora .eq { display: flex; align-items: flex-end; gap: 2px; height: 12px; margin-top: 3px; }
                            .narradora .eq i { display: block; width: 3px; height: 4px; border-radius: 2px; background: #22d3ee; opacity: .35; }
                            .narradora.falando .eq i { animation: luma-eq .75s infinite ease-in-out; }
                            .narradora.falando .eq i:nth-child(2) { animation-delay: .12s; }
                            .narradora.falando .eq i:nth-child(3) { animation-delay: .24s; }
                            .narradora.falando .eq i:nth-child(4) { animation-delay: .36s; }
                            .narradora.falando .eq i:nth-child(5) { animation-delay: .48s; }
                            @keyframes luma-pulso { 0%, 100% { transform: scale(1); } 50% { transform: scale(1.035); } }
                            @keyframes luma-eq { 0%, 100% { height: 4px; opacity: .35; } 50% { height: 12px; opacity: 1; } }
                        </style>
                        <div class="avatar-luma" data-angulo="frente">
                            <img id="luma-img" src="/slides/narradora/luma_frente.png" alt="Luma, narradora virtual em 3D" />
                            <svg class="boca-svg" viewBox="0 0 100 50" aria-hidden="true">
                                <path id="boca-viseme" d="M18 26 Q50 34 82 26 Q50 29 18 26 Z"></path>
                            </svg>
                        </div>
                        <div class="narradora-texto">
                            <strong>Luma</strong>
                            <span id="narradora-status">Narradora virtual</span>
                            <span>voz pt-BR · IA de bordo</span>
                            <div class="eq" aria-hidden="true"><i></i><i></i><i></i><i></i><i></i></div>
                        </div>
                    </div>
                </div>
            </div>
        </section>

        <!-- ============================================================== -->
        <!-- ABA 7: CONFIGURAÇÕES & TRENS DE COMPRESSORES -->
        <!-- ============================================================== -->
        <section id="view-config" class="hidden space-y-6">
            <div class="flex justify-between items-center">
                <div>
                    <h2 class="text-lg font-bold text-white">⚙️ Configurações Construtivas, Geometria e Trens de Compressão</h2>
                    <p class="text-xs text-slate-400">Parâmetros geométricos de projeto (ISO 1217 / API 619), topologia de trens da planta e hiperparâmetros de IA.</p>
                </div>
                <button onclick="salvarConfiguracoes()" class="bg-emerald-600 hover:bg-emerald-500 text-xs px-4 py-2 rounded-lg font-bold text-white transition flex items-center gap-1.5 shadow">
                    <span>💾</span> Salvar & Aplicar no Gêmeo Digital
                </button>
            </div>

            <div class="grid grid-cols-1 md:grid-cols-2 gap-6">
                <!-- COLUNA 1 -->
                <div class="space-y-4">
                    <!-- Topologia do Trem de Compressores & Paralelismo -->
                    <details class="card p-4 text-xs" open>
                        <summary class="font-bold text-sm text-slate-200 cursor-pointer select-none mb-3">🔀 Topologia do Trem de Compressores & Capacidade da Planta (API 619 / ISO 1217)</summary>
                        <div class="space-y-4">
                            <!-- Presets Rápidos -->
                            <div>
                                <label class="text-slate-400 block mb-1.5 font-semibold">Presets de Configuração de Trem & Escala:</label>
                                <div class="grid grid-cols-2 gap-2 text-[11px]">
                                    <button type="button" onclick="aplicarPresetTrem(4, 10.0, 'N+1')" class="p-2 bg-slate-800 hover:bg-slate-700 text-left rounded border border-slate-700 text-slate-200">
                                        <b class="text-blue-400 block">🏭 Padrão Industrial</b>
                                        4 compressores × 10 m³/min (40 m³/min)
                                    </button>
                                    <button type="button" onclick="aplicarPresetTrem(3, 35.0, 'N+1')" class="p-2 bg-slate-800 hover:bg-slate-700 text-left rounded border border-slate-700 text-slate-200">
                                        <b class="text-emerald-400 block">🚢 Trem FPSO Offshore</b>
                                        3 compressores × 35 m³/min (105 m³/min)
                                    </button>
                                    <button type="button" onclick="aplicarPresetTrem(6, 50.0, '2N')" class="p-2 bg-slate-800 hover:bg-slate-700 text-left rounded border border-slate-700 text-slate-200">
                                        <b class="text-amber-400 block">⚡ Grande Porte / Processo</b>
                                        6 compressores × 50 m³/min (300 m³/min)
                                    </button>
                                    <button type="button" onclick="aplicarPresetTrem(2, 15.0, 'N+0')" class="p-2 bg-slate-800 hover:bg-slate-700 text-left rounded border border-slate-700 text-slate-200">
                                        <b class="text-purple-400 block">🏢 Unidade Duplex</b>
                                        2 compressores × 15 m³/min (30 m³/min)
                                    </button>
                                </div>
                            </div>

                            <!-- Sliders e Inputs -->
                            <div class="grid grid-cols-2 gap-3 pt-2 border-t border-slate-800">
                                <div>
                                    <label class="text-slate-400 block mb-1 font-semibold">Qtd. Compressores no Trem (N)</label>
                                    <div class="flex items-center gap-2">
                                        <input type="number" id="cfg-ncomp" value="4" step="1" min="1" max="12" onchange="atualizarResumoTrem()" class="w-full bg-slate-900 border border-slate-700 rounded px-2.5 py-1.5 text-white font-mono font-bold">
                                    </div>
                                    <span class="text-[10px] text-slate-500">De 1 a 12 unidades em paralelo</span>
                                </div>
                                <div>
                                    <label class="text-slate-400 block mb-1 font-semibold">FAD Unitário Nominal [m³/min]</label>
                                    <input type="number" id="cfg-fad" value="10.0" step="1.0" min="5.0" max="80.0" onchange="atualizarResumoTrem()" class="w-full bg-slate-900 border border-slate-700 rounded px-2.5 py-1.5 text-white font-mono font-bold">
                                    <span class="text-[10px] text-slate-500">Capacidade por compressor</span>
                                </div>
                            </div>

                            <div>
                                <label class="text-slate-400 block mb-1 font-semibold">Filosofia de Redundância Operacional:</label>
                                <select id="cfg-redundancia" onchange="atualizarResumoTrem()" class="w-full bg-slate-900 border border-slate-700 rounded px-2.5 py-1.5 text-white text-xs">
                                    <option value="N+1" selected>N+1 (Reserva Ativa com Auto-Start em Standby)</option>
                                    <option value="N+0">N+0 (Sem Reserva — 100% de Carga Contínua)</option>
                                    <option value="2N">2N (Dupla Redundância Total para Serviços Críticos)</option>
                                </select>
                            </div>

                            <!-- Cartão de Capacidade Calculada do Trem -->
                            <div class="p-3 bg-slate-900/90 rounded border border-slate-800 grid grid-cols-1 sm:grid-cols-3 gap-2 text-center text-xs">
                                <div>
                                    <span class="text-slate-400 block text-[10px] uppercase">Vazão Total do Trem</span>
                                    <b id="res-trem-vazao" class="text-sm text-blue-400 font-mono font-bold">40.0 m³/min</b>
                                </div>
                                <div>
                                    <span class="text-slate-400 block text-[10px] uppercase">Potência Instalada Est.</span>
                                    <b id="res-trem-pot" class="text-sm text-amber-400 font-mono font-bold">240.0 kW</b>
                                </div>
                                <div>
                                    <span class="text-slate-400 block text-[10px] uppercase">Arranjo Ativo</span>
                                    <b id="res-trem-arranjo" class="text-sm text-emerald-400 font-mono font-bold">4 Unidades</b>
                                </div>
                            </div>
                        </div>
                    </details>

                    <!-- Geometria & Eficiência -->
                    <details class="card p-4 text-xs">
                        <summary class="font-bold text-sm text-slate-200 cursor-pointer select-none mb-3">🏭 Termodinâmica dos Estágios & Mecânica (Caps. 3, 5 e 9)</summary>
                        <div class="space-y-3 font-mono">
                            <div>
                                <label class="text-slate-400 block mb-1">Índice Politrópico de Compressão n (Eq. 5.5 / Eq. 9.5)</label>
                                <input type="number" id="cfg-npol" value="1.35" step="0.01" min="1.20" max="1.45" class="w-full bg-slate-900 border border-slate-700 rounded px-2.5 py-1.5 text-white">
                            </div>
                            <div>
                                <label class="text-slate-400 block mb-1">Razão Volumétrica Interna Fixa V_i (Eq. 5.6)</label>
                                <input type="number" id="cfg-vi" value="2.2" step="0.1" min="1.8" max="6.0" class="w-full bg-slate-900 border border-slate-700 rounded px-2.5 py-1.5 text-white">
                            </div>
                            <div>
                                <label class="text-slate-400 block mb-1">Eficiência Mecânica de Transmissão η_mec</label>
                                <input type="number" id="cfg-etamec" value="0.96" step="0.005" min="0.80" max="1.00" class="w-full bg-slate-900 border border-slate-700 rounded px-2.5 py-1.5 text-white">
                            </div>
                        </div>
                    </details>

                    <!-- Carcaça e Rotores -->
                    <details class="card p-4 text-xs" open>
                        <summary class="font-bold text-sm text-slate-200 cursor-pointer select-none mb-3">🧊 Carcaça e Rotores — Balanço Térmico e Folgas (Eqs. 9.6, 9.7)</summary>
                        <div class="space-y-3 font-mono">
                            <div class="grid grid-cols-2 gap-3">
                                <div>
                                    <label class="text-slate-400 block mb-1">Massa Carcaça M_c [kg]</label>
                                    <input type="number" id="cfg-mcarcaca" value="300.0" step="10" class="w-full bg-slate-900 border border-slate-700 rounded px-2.5 py-1.5 text-white">
                                </div>
                                <div>
                                    <label class="text-slate-400 block mb-1">Calor Espec. c_c [J/kgK]</label>
                                    <input type="number" id="cfg-ccarcaca" value="460.0" step="10" class="w-full bg-slate-900 border border-slate-700 rounded px-2.5 py-1.5 text-white">
                                </div>
                            </div>
                            <div class="grid grid-cols-2 gap-3">
                                <div>
                                    <label class="text-slate-400 block mb-1">Condutância Ext. [W/K]</label>
                                    <input type="number" id="cfg-condext" value="10.0" step="1" class="w-full bg-slate-900 border border-slate-700 rounded px-2.5 py-1.5 text-white">
                                </div>
                                <div>
                                    <label class="text-slate-400 block mb-1">Cond. Arrefecimento [W/K]</label>
                                    <input type="number" id="cfg-condarr" value="20.0" step="1" class="w-full bg-slate-900 border border-slate-700 rounded px-2.5 py-1.5 text-white">
                                </div>
                            </div>
                            <div>
                                <label class="text-slate-400 block mb-1">Folga Nominal a Frio δ_nom [µm]</label>
                                <input type="number" id="cfg-deltanom" value="250.0" step="10" class="w-full bg-slate-900 border border-slate-700 rounded px-2.5 py-1.5 text-white">
                            </div>
                        </div>
                    </details>

                    <!-- Motor & Hood -->
                    <details class="card p-4 text-xs">
                        <summary class="font-bold text-sm text-slate-200 cursor-pointer select-none mb-3">⚡ Motor Elétrico e Invólucro Acústico (Hood) (Eqs. 2.1, 4.10)</summary>
                        <div class="space-y-3 font-mono">
                            <div class="flex items-center gap-2 mb-2">
                                <input type="checkbox" id="cfg-hood-enc" checked class="accent-blue-500 rounded">
                                <label for="cfg-hood-enc" class="text-slate-300">Compressor enclausurado em invólucro acústico (Hood)?</label>
                            </div>
                            <div class="grid grid-cols-2 gap-3">
                                <div>
                                    <label class="text-slate-400 block mb-1">Escorregamento s (Eq. 4.4)</label>
                                    <input type="number" id="cfg-smot" value="0.02" step="0.005" class="w-full bg-slate-900 border border-slate-700 rounded px-2.5 py-1.5 text-white">
                                </div>
                                <div>
                                    <label class="text-slate-400 block mb-1">Perdas Fixas Motor [W]</label>
                                    <input type="number" id="cfg-pfixas" value="1500.0" step="100" class="w-full bg-slate-900 border border-slate-700 rounded px-2.5 py-1.5 text-white">
                                </div>
                            </div>
                            <div>
                                <label class="text-slate-400 block mb-1">Vazão do Exaustor de Ventilação ṁ_vent [kg/s]</label>
                                <input type="number" id="cfg-mvent" value="0.5" step="0.05" class="w-full bg-slate-900 border border-slate-700 rounded px-2.5 py-1.5 text-white">
                            </div>
                        </div>
                    </details>
                </div>

                <!-- COLUNA 2 -->
                <div class="space-y-4">
                    <!-- Resfriadores & Secador PSA -->
                    <details class="card p-4 text-xs" open>
                        <summary class="font-bold text-sm text-slate-200 cursor-pointer select-none mb-3">❄️ Resfriadores, Secador PSA e Topologias de Trem (Caps. 10, 15)</summary>
                        <div class="space-y-3 font-mono">
                            <div>
                                <label class="text-slate-400 block mb-1">Condutância Térmica Global de Projeto UA [W/K]</label>
                                <input type="number" id="cfg-ua" value="4000.0" step="100" class="w-full bg-slate-900 border border-slate-700 rounded px-2.5 py-1.5 text-white">
                            </div>
                            <div class="grid grid-cols-2 gap-3">
                                <div>
                                    <label class="text-slate-400 block mb-1">Material Dessecante</label>
                                    <select id="cfg-mat-psa" class="w-full bg-slate-900 border border-slate-700 rounded px-2.5 py-1.5 text-white">
                                        <option value="Alumina Ativada">Alumina Ativada</option>
                                        <option value="Sílica Gel">Sílica Gel</option>
                                        <option value="Peneira Molecular 13X">Peneira Molecular 13X</option>
                                    </select>
                                </div>
                                <div>
                                    <label class="text-slate-400 block mb-1">Massa do Leito [kg/torre]</label>
                                    <input type="number" id="cfg-mleito" value="200.0" step="10" class="w-full bg-slate-900 border border-slate-700 rounded px-2.5 py-1.5 text-white">
                                </div>
                            </div>
                            <div class="grid grid-cols-2 gap-3">
                                <div>
                                    <label class="text-slate-400 block mb-1">Purga de Regeneração [%]</label>
                                    <input type="number" id="cfg-purga" value="15.0" step="1" class="w-full bg-slate-900 border border-slate-700 rounded px-2.5 py-1.5 text-white">
                                </div>
                                <div>
                                    <label class="text-slate-400 block mb-1">Recuperação Térmica ε</label>
                                    <input type="number" id="cfg-eps-recup" value="0.50" step="0.05" min="0" max="1" class="w-full bg-slate-900 border border-slate-700 rounded px-2.5 py-1.5 text-white">
                                </div>
                            </div>
                        </div>
                    </details>

                    <!-- Vaso Pulmão & Rede -->
                    <details class="card p-4 text-xs" open>
                        <summary class="font-bold text-sm text-slate-200 cursor-pointer select-none mb-3">🫧 Vaso Pulmão e Rede de Distribuição (Caps. 13 e 16)</summary>
                        <div class="space-y-3 font-mono">
                            <div class="grid grid-cols-2 gap-3">
                                <div>
                                    <label class="text-slate-400 block mb-1">Volume do Vaso V_tk [m³]</label>
                                    <input type="number" id="cfg-vvaso" value="2.0" step="0.5" class="w-full bg-slate-900 border border-slate-700 rounded px-2.5 py-1.5 text-white">
                                </div>
                                <div>
                                    <label class="text-slate-400 block mb-1">Pressão Crítica [bar abs]</label>
                                    <input type="number" id="cfg-plimite" value="6.0" step="0.5" class="w-full bg-slate-900 border border-slate-700 rounded px-2.5 py-1.5 text-white">
                                </div>
                            </div>
                            <div>
                                <label class="text-slate-400 block mb-1">Banda Morta Carga/Alívio ΔP_db [bar] (Eq. 13.8)</label>
                                <input type="number" id="cfg-dpdb" value="0.5" step="0.1" class="w-full bg-slate-900 border border-slate-700 rounded px-2.5 py-1.5 text-white">
                            </div>
                        </div>
                    </details>

                    <!-- Tubulações & Dutos -->
                    <details class="card p-4 text-xs">
                        <summary class="font-bold text-sm text-slate-200 cursor-pointer select-none mb-3">🔀 Tubulações Interestágios e Perdas Localizadas (Eq. 5.15)</summary>
                        <div class="space-y-3 font-mono">
                            <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
                                <div>
                                    <label class="text-slate-400 block mb-1">D_linha [m]</label>
                                    <input type="number" id="cfg-dlinha" value="0.10" step="0.01" class="w-full bg-slate-900 border border-slate-700 rounded px-2.5 py-1.5 text-white">
                                </div>
                                <div>
                                    <label class="text-slate-400 block mb-1">L_linha [m]</label>
                                    <input type="number" id="cfg-llinha" value="3.0" step="0.5" class="w-full bg-slate-900 border border-slate-700 rounded px-2.5 py-1.5 text-white">
                                </div>
                                <div>
                                    <label class="text-slate-400 block mb-1">Darcy f_D</label>
                                    <input type="number" id="cfg-fd" value="0.02" step="0.005" class="w-full bg-slate-900 border border-slate-700 rounded px-2.5 py-1.5 text-white">
                                </div>
                            </div>
                        </div>
                    </details>
                </div>
            </div>
        </section>

    </main>

    <!-- PAINEL MODO AULA -->
    <div id="aula-backdrop" class="hidden fixed inset-0 bg-black/40 z-50" onclick="fecharPainelAula()"></div>
    <aside id="painel-aula" role="dialog" aria-modal="true" aria-labelledby="aula-titulo" class="hidden fixed top-0 right-0 h-full overflow-y-auto bg-slate-900/95 border-l border-slate-700 shadow-2xl p-4 space-y-4" style="width:340px;max-width:90vw;z-index:60;">
        <div class="flex justify-between items-center">
            <h3 id="aula-titulo" class="text-sm font-bold text-white flex items-center gap-2"><span>🎓</span> Modo Aula — Trilhas</h3>
            <button onclick="alternarPainelAula()" class="text-slate-400 hover:text-white text-lg leading-none px-1" title="Fechar painel">✕</button>
        </div>
        <div id="aula-trilhas-botoes" class="space-y-2 text-xs"></div>
        <div class="text-xs">
            <div id="aula-progresso-texto" class="text-slate-400 mb-1">—</div>
            <div class="progress-bar-outer"><div id="aula-progresso-barra" class="progress-bar-inner bg-emerald-500" style="width:0%;"></div></div>
        </div>
        <div id="aula-modulos-lista" class="space-y-3 text-xs pb-8"></div>
    </aside>

    <!-- SCRIPTS CLIENT-SIDE -->
    <script>
        let casoAtual = null;
        let chartNos = null, chartResiduo = null, chartEkf = null, chartPso = null;
        let chartExergia = null;
        let chartDin = null, chartPsaGantt = null, chartPsaCap = null, chartPsaPdp = null, chartMpc = null;
        let chartFrotaHi = null, chartFrotaRul = null;
        let catalogoModelosComerciais = [];
        let catalogoSecadoras = [];
        let catalogoFiltros = [];
        let composicaoId = '';
        let frotasSalvasCache = [];
        let layoutUnidades = [];
        let layoutVasos = [];
        let catalogoVasosPadrao = [];
        let layoutPlantaTransform = { escala: 40, ox: 40, oy: 480 };
        let layoutArrasto = null;
        let layoutSelecao = null;
        let layoutYaw = -0.72;
        let layoutZoom = 1.0;
        let layout3dArrasto = null;

        let csvPiGerado = "";
        let catalogoPiGlobal = [];

        function toggleSidebar(force) {
            const abrir = typeof force === 'boolean' ? force : !document.body.classList.contains('sidebar-open');
            document.body.classList.toggle('sidebar-open', abrir);
            const btn = document.getElementById('btn-menu');
            if (btn) btn.setAttribute('aria-expanded', String(abrir));
            const backdrop = document.getElementById('sidebar-backdrop');
            if (backdrop) backdrop.classList.toggle('hidden', !abrir);
        }

        document.addEventListener('keydown', (event) => {
            if (event.key === 'Escape') {
                toggleSidebar(false);
                fecharPainelAula();
            }
        });

        function setTab(name) {
            ['frota', 'layout', 'dashboard', 'pi', 'diagnostico', 'sistema', 'treinamento', 'trilha', 'config'].forEach(t => {
                const viewEl = document.getElementById(`view-${t}`);
                const tabEl = document.getElementById(`tab-${t}`);
                if (viewEl) viewEl.classList.add('hidden');
                if (tabEl) {
                    tabEl.classList.remove('active');
                    tabEl.removeAttribute('aria-current');
                }
            });
            const targetView = document.getElementById(`view-${name}`);
            const targetTab = document.getElementById(`tab-${name}`);
            if (targetView) targetView.classList.remove('hidden');
            if (targetTab) {
                targetTab.classList.add('active');
                targetTab.setAttribute('aria-current', 'page');
            }

            const main = document.getElementById('conteudo');
            if (main) main.scrollTop = 0;

            if (name === 'frota') { carregarModelosComerciais(); carregarFrotasSalvas(); carregarFrota(); }
            if (name === 'layout') inicializarLayout();
            if (name === 'dashboard') carregarDashboard();
            if (name === 'pi') { carregarCatalogoCompletoTags(); }
            if (name === 'sistema') { rodarDinamica('VSD'); }
            if (name === 'trilha') { carregarTrilha(); }

            const fases = { frota: 'requisitos', layout: 'layout', sistema: 'controle', dashboard: 'monitoramento', diagnostico: 'monitoramento' };
            const faixa = document.getElementById('faixa-projeto');
            if (fases[name]) {
                if (faixa) faixa.classList.remove('hidden');
                marcarFaseProjeto(fases[name]);
            } else {
                if (faixa) faixa.classList.add('hidden');
                marcarFaseProjeto(null);
            }
            toggleSidebar(false);
        }

        function marcarFaseProjeto(fase) {
            document.querySelectorAll('.fase-projeto').forEach(botao => {
                const ativo = Boolean(fase) && botao.id === `fase-${fase}`;
                botao.classList.toggle('bg-cyan-900/60', ativo);
                botao.classList.toggle('text-cyan-200', ativo);
                botao.classList.toggle('bg-slate-800', !ativo);
                botao.classList.toggle('text-slate-300', !ativo);
            });
        }

        function irParaFase(fase) {
            if (fase === 'layout') { setTab('layout'); marcarFaseProjeto('layout'); }
            else if (fase === 'controle') { setTab('sistema'); marcarFaseProjeto('controle'); }
            else if (fase === 'monitoramento') { setTab('diagnostico'); marcarFaseProjeto('monitoramento'); }
            else {
                setTab('frota');
                marcarFaseProjeto(fase);
                requestAnimationFrame(() => document.getElementById(`projeto-${fase}`)?.scrollIntoView({ behavior: 'smooth', block: 'start' }));
            }
        }

        function setSubTabPi(name) {
            document.getElementById('subview-pi-export').classList.toggle('hidden', name !== 'export');
            document.getElementById('subview-pi-import').classList.toggle('hidden', name !== 'import');
            document.getElementById('subview-pi-catalogo').classList.toggle('hidden', name !== 'catalogo');
            document.getElementById('subtab-pi-export').classList.toggle('active', name === 'export');
            document.getElementById('subtab-pi-import').classList.toggle('active', name === 'import');
            document.getElementById('subtab-pi-catalogo').classList.toggle('active', name === 'catalogo');
            if (name === 'catalogo') carregarCatalogoCompletoTags();
        }

        async function gerarExportarPiCsv() {
            const params = getParametros();
            const r = await fetch('/api/telemetria', {
                method: 'POST',
                headers: {'Content-Type': 'application/json'},
                body: JSON.stringify({ params, prefixo: "CMP01", seed: Date.now() })
            });
            const data = await r.json();

            const tbody = document.getElementById('tbody-pi-preview');
            tbody.innerHTML = '';
            
            let csvLines = ["timestamp,tag,descricao,ponto,subsistema,valor,unidade,qualidade,status_alarme"];
            const now = new Date().toISOString();

            const list = Array.isArray(data.snapshot) ? data.snapshot : Object.values(data.snapshot);
            list.forEach(t => {
                const stStr = t.status_alarme_str || t.status_alarme || 'Normal';
                const badgeClass = stStr === 'Normal' ? 'badge-normal' : (stStr.includes('Alerta') ? 'badge-alerta' : 'badge-trip');
                const row = `<tr>
                    <td class="p-2 text-slate-500">${now.slice(0,19)}Z</td>
                    <td class="p-2 font-bold text-blue-400">${t.tag}</td>
                    <td class="p-2 text-slate-300">${t.descricao}</td>
                    <td class="p-2 text-slate-400 font-bold">${t.ponto}</td>
                    <td class="p-2 text-white font-bold">${t.valor.toFixed(2)}</td>
                    <td class="p-2 text-slate-400">${t.unidade}</td>
                    <td class="p-2 text-emerald-400 font-semibold">${t.qualidade}</td>
                    <td class="p-2"><span class="${badgeClass}">${stStr}</span></td>
                </tr>`;
                tbody.innerHTML += row;
                csvLines.push(`${now},${t.tag},"${t.descricao}",${t.ponto},${t.subsistema},${t.valor.toFixed(4)},${t.unidade},${t.qualidade},${stStr}`);
            });

            csvPiGerado = csvLines.join('\n');
            const btnDl = document.getElementById('btn-dl-csv');
            btnDl.disabled = false;
            btnDl.classList.remove('opacity-50', 'cursor-not-allowed');
        }

        async function downloadPiCsv() {
            if (!csvPiGerado) {
                await gerarExportarPiCsv();
            }
            const blob = new Blob([csvPiGerado], { type: 'text/csv;charset=utf-8;' });
            const url = URL.createObjectURL(blob);
            const link = document.createElement('a');
            link.setAttribute('href', url);
            link.setAttribute('download', `telemetria_pi_${new Date().toISOString().slice(0,10)}.csv`);
            document.body.appendChild(link);
            link.click();
            document.body.removeChild(link);
        }

        async function inserirExemploPi() {
            try {
                const resposta = await fetch('/api/simular', {
                    method: 'POST',
                    headers: {'Content-Type': 'application/json'},
                    body: JSON.stringify(getParametros())
                });
                if (!resposta.ok) throw new Error('Não foi possível gerar o exemplo pelo modelo local.');
                const base = await resposta.json();
                const inicio = Date.now() - 6 * 60000;
                const linhas = ['timestamp,tag,valor,unidade,qualidade'];
                for (let i = 0; i < 6; i++) {
                    const timestamp = new Date(inicio + i * 60000).toISOString();
                    const vazao = base.nos[0].m_dot + (i - 2.5) * 0.00001;
                    const temperatura = base.nos[3].t_c + (i - 2.5) * 0.05;
                    linhas.push(`${timestamp},Empresa.Flow,${vazao},kg/s,Good`);
                    linhas.push(`${timestamp},Empresa.Temp,${temperatura},°C,Good`);
                    linhas.push(`${timestamp},CMP01:LP_TDISC,${base.nos[2].t_c},°C,Good`);
                    linhas.push(`${timestamp},CMP01:LP_PSUC,${base.nos[1].p_bar},bar,Good`);
                }
                document.getElementById('txt-pi-aliases').value = JSON.stringify({
                    "Empresa.Flow": "DT_M_DOT_SECO",
                    "Empresa.Temp": "IC_TAC_OUT"
                }, null, 2);
                document.getElementById('txt-pi-import').value = linhas.join('\n');
                await processarDadosPiImportados();
            } catch (erro) {
                mostrarErroImportacaoPi({ erro: `Falha ao gerar exemplo offline: ${erro.message}` });
            }
        }

        function selecionarAtivo() {
            const id = document.getElementById('sel-ativo').value;
            const mapaNomes = {
                'CMP-01': 'CMP-01A (Principal)',
                'CMP-02': 'CMP-01B (Principal)',
                'CMP-03': 'CMP-01C (Standby Ativo)',
                'CMP-04': 'CMP-01D (Reserva Fria)'
            };
            const mapaHi = { 'CMP-01': '98.0%', 'CMP-02': '78.5%', 'CMP-03': '92.0%', 'CMP-04': '48.2%' };
            const mapaCor = { 'CMP-01': '#15803d', 'CMP-02': '#b45309', 'CMP-03': '#15803d', 'CMP-04': '#b91c1c' };
            
            const hiEl = document.getElementById('side-hi');
            if (hiEl) {
                hiEl.innerText = mapaHi[id] || '95.0%';
                hiEl.style.color = mapaCor[id] || '#15803d';
            }
            const nomeEl = document.getElementById('dash-ativo-nome');
            if (nomeEl) {
                nomeEl.innerText = `📊 Dashboard — ${mapaNomes[id] || id}`;
            }
            carregarDashboard();
        }

        function lerArquivoPi(event) {
            const file = event.target.files[0];
            if (!file) return;
            const reader = new FileReader();
            reader.onload = function(e) {
                document.getElementById('txt-pi-import').value = e.target.result;
            };
            reader.readAsText(file);
        }

        function escapeHtmlPi(valor) {
            return String(valor ?? '').replace(/[&<>"']/g, caractere => ({
                '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;'
            })[caractere]);
        }

        function resumoImportacaoHtml(resumo) {
            if (!resumo) return '';
            const desconhecidas = (resumo.tags_desconhecidas || []).length
                ? `<p class="text-amber-300 mt-2">Tags sem mapeamento: ${escapeHtmlPi(resumo.tags_desconhecidas.join(', '))}</p>` : '';
            return `<div class="p-3 bg-slate-800/80 rounded border border-slate-700">
                <b class="text-slate-200">${escapeHtmlPi(resumo.formato)}:</b>
                ${Number(resumo.registros_validos)} válidos de ${Number(resumo.registros_lidos)} lidos;
                ${Number(resumo.registros_descartados)} descartados.
                ${desconhecidas}
            </div>`;
        }

        function renderizarPreviaImportada(registros) {
            const container = document.getElementById('import-preview-container');
            const preview = document.getElementById('import-preview');
            if (!registros || !registros.length) {
                container.classList.add('hidden');
                preview.innerHTML = '';
                return;
            }
            const linhas = registros.slice(0, 10).map(r => `<tr class="border-b border-slate-800">
                <td class="p-2">${escapeHtmlPi(r.timestamp)}</td>
                <td class="p-2">${escapeHtmlPi(r.tag_original)}</td>
                <td class="p-2 font-mono text-cyan-300">${escapeHtmlPi(r.tag)}</td>
                <td class="p-2 text-right">${Number(r.valor).toPrecision(6)}</td>
                <td class="p-2">${escapeHtmlPi(r.unidade)}</td>
                <td class="p-2">${escapeHtmlPi(r.qualidade)}</td>
            </tr>`).join('');
            preview.innerHTML = `<table class="w-full text-left border border-slate-800 rounded">
                <thead class="bg-slate-900 text-slate-400"><tr>
                    <th class="p-2">Timestamp</th><th class="p-2">Tag original</th><th class="p-2">Canal</th>
                    <th class="p-2 text-right">Valor</th><th class="p-2">Unidade</th><th class="p-2">Qualidade</th>
                </tr></thead><tbody>${linhas}</tbody>
            </table>`;
            container.classList.remove('hidden');
        }

        function mostrarErroImportacaoPi(data) {
            document.getElementById('import-res-status').innerHTML = `<div class="p-3 bg-red-950/50 border border-red-800 rounded text-red-200">
                ${escapeHtmlPi(data.erro || 'Não foi possível analisar o arquivo.')}
            </div>${resumoImportacaoHtml(data.resumo)}`;
            renderizarPreviaImportada(data.pre_visualizacao || []);
        }

        function renderizarResultadoImportacaoPi(data) {
            const e = data.ekf;
            const consistenciaOk = Number(e.nis_medio) <= Number(e.nis_limite_95_df2);
            const hipoteses = data.diagnostico.disponivel
                ? `<div class="p-3 bg-slate-800/80 rounded border border-slate-700">
                    <b class="text-slate-200">Diagnóstico por resíduo — cinco primeiras hipóteses</b>
                    <p class="text-slate-400 mb-2">Pesos relativos não são probabilidades calibradas.</p>
                    ${data.diagnostico.hipoteses.map(h => `<div class="flex justify-between gap-3 py-1 border-b border-slate-800">
                        <span>${escapeHtmlPi(h.mecanismo_nome)}</span>
                        <span class="font-mono">J=${Number(h.custo_j).toFixed(3)} · peso=${(100 * Number(h.peso_relativo)).toFixed(1)}%</span>
                    </div>`).join('')}
                </div>`
                : `<div class="p-3 bg-slate-800/60 rounded border border-slate-700">${escapeHtmlPi(data.diagnostico.motivo)}</div>`;
            const avisos = (data.avisos || []).length
                ? `<div class="p-3 bg-amber-950/30 border border-amber-800/60 rounded"><b class="text-amber-200">Avisos</b><ul class="list-disc ml-5">${data.avisos.map(a => `<li>${escapeHtmlPi(a)}</li>`).join('')}</ul></div>` : '';
            document.getElementById('import-res-status').innerHTML = `${resumoImportacaoHtml(data.resumo)}
                <div class="grid grid-cols-2 gap-2">
                    <div class="p-3 bg-slate-800/80 rounded"><span class="block text-slate-400">Folga relativa estimada</span><b class="text-cyan-300">${(1000 * Number(e.folga_rel_estimada)).toFixed(3)} μm/m</b><span class="block">σ = ${(1000 * Number(e.std_folga_rel)).toFixed(3)} μm/m</span></div>
                    <div class="p-3 bg-slate-800/80 rounded"><span class="block text-slate-400">Fouling estimado</span><b class="text-cyan-300">${Number(e.r_f_estimado).toExponential(3)} m²K/W</b><span class="block">σ = ${Number(e.std_r_f).toExponential(3)}</span></div>
                    <div class="p-3 bg-slate-800/80 rounded"><span class="block text-slate-400">NIS médio / último</span><b>${Number(e.nis_medio).toFixed(3)} / ${Number(e.nis_ultimo).toFixed(3)}</b><span class="block">limite 95% (2 canais) = ${Number(e.nis_limite_95_df2).toFixed(3)}</span></div>
                    <div class="p-3 bg-slate-800/80 rounded"><span class="block text-slate-400">Amostras EKF / sem par</span><b>${Number(e.n_amostras)} / ${Number(e.medicoes_sem_par)}</b><span class="block">alinhamento máx. = ${Number(e.alinhamento_max_s).toFixed(3)} s</span></div>
                </div>
                <div class="p-3 rounded border ${consistenciaOk ? 'bg-emerald-950/30 border-emerald-800 text-emerald-200' : 'bg-amber-950/30 border-amber-800 text-amber-200'}">
                    ${escapeHtmlPi(e.consistencia_95)}. Esta é uma auditoria do modelo, não uma declaração de operação segura.
                </div>
                ${hipoteses}${avisos}`;
            renderizarPreviaImportada(data.pre_visualizacao || []);
        }

        async function processarDadosPiImportados() {
            const txt = document.getElementById('txt-pi-import').value.trim();
            if (!txt) {
                mostrarErroImportacaoPi({ erro: 'Selecione um arquivo ou cole os dados CSV/JSON.' });
                return;
            }
            let aliases;
            try {
                aliases = JSON.parse(document.getElementById('txt-pi-aliases').value || '{}');
                if (!aliases || Array.isArray(aliases) || typeof aliases !== 'object') {
                    throw new Error('Os aliases devem formar um objeto JSON.');
                }
            } catch (erro) {
                mostrarErroImportacaoPi({ erro: `Aliases inválidos: ${erro.message}` });
                return;
            }

            const botao = document.getElementById('btn-analisar-pi');
            botao.disabled = true;
            botao.textContent = 'Analisando dados locais...';
            try {
                const resposta = await fetch('/api/pi/importar/analisar', {
                    method: 'POST',
                    headers: {'Content-Type': 'application/json'},
                    body: JSON.stringify({
                        conteudo: txt,
                        aliases,
                        params_base: getParametros(),
                        tolerancia_alinhamento_s: Number(document.getElementById('pi-tolerancia-alinhamento').value),
                        sigma_m_dot: Number(document.getElementById('pi-sigma-m-dot').value),
                        sigma_t_hp_k: Number(document.getElementById('pi-sigma-temperatura').value)
                    })
                });
                const data = await resposta.json();
                if (!resposta.ok) {
                    mostrarErroImportacaoPi(data);
                    return;
                }
                renderizarResultadoImportacaoPi(data);
            } catch (erro) {
                mostrarErroImportacaoPi({ erro: `Falha na análise local: ${erro.message}` });
            } finally {
                botao.disabled = false;
                botao.innerHTML = '<span>🔍</span> Analisar dados locais';
            }
        }

        async function carregarCatalogoCompletoTags() {
            const tags = [
                { tag: "CMP01:P_SUC", desc: "Pressão de Admissão do Ar", ponto: "A", tipo: "Analógico (bar abs)", min: 0.90, max: 1.10, limites: "0.85 / 0.95 / 1.05 / 1.15", ref: "Eq. 5.1 / ISO 1217" },
                { tag: "CMP01:T_SUC", desc: "Temperatura de Admissão", ponto: "A", tipo: "Analógico (°C)", min: 10.0, max: 50.0, limites: "5.0 / 10.0 / 40.0 / 45.0", ref: "Eq. 5.2 / API 619" },
                { tag: "CMP01:DP_FILTRO", desc: "Perda de Carga no Filtro", ponto: "A-B", tipo: "Analógico (mbar)", min: 5.0, max: 50.0, limites: "- / - / 35.0 / 45.0", ref: "Eq. 5.4" },
                { tag: "CMP01:P_DISCH_LP", desc: "Pressão de Descarga Estágio LP", ponto: "C", tipo: "Analógico (bar abs)", min: 2.5, max: 4.5, limites: "2.0 / 2.3 / 3.8 / 4.2", ref: "Eq. 5.5" },
                { tag: "CMP01:T_DISCH_LP", desc: "Temperatura de Descarga LP", ponto: "C", tipo: "Analógico (°C)", min: 100.0, max: 180.0, limites: "- / - / 140.0 / 160.0", ref: "Eq. 5.5 / Eq. 9.6" },
                { tag: "CMP01:T_CARCACA_LP", desc: "Temperatura da Carcaça LP", ponto: "LP", tipo: "Analógico (°C)", min: 40.0, max: 120.0, limites: "- / - / 95.0 / 110.0", ref: "Eq. 9.6" },
                { tag: "CMP01:DP_INTERCOOLER", desc: "Perda de Carga Intercooler", ponto: "C-D", tipo: "Analógico (mbar)", min: 10.0, max: 80.0, limites: "- / - / 50.0 / 70.0", ref: "Eq. 10.5" },
                { tag: "CMP01:T_OUT_INTERCOOLER", desc: "Temperatura Saída Intercooler", ponto: "D", tipo: "Analógico (°C)", min: 20.0, max: 60.0, limites: "- / - / 45.0 / 55.0", ref: "Eq. 10.5 / 12.4" },
                { tag: "CMP01:P_DISCH_HP", desc: "Pressão de Descarga Estágio HP", ponto: "E", tipo: "Analógico (bar abs)", min: 6.0, max: 12.0, limites: "5.0 / 6.0 / 9.5 / 10.5", ref: "Eq. 5.5" },
                { tag: "CMP01:T_DISCH_HP", desc: "Temperatura de Descarga HP", ponto: "E", tipo: "Analógico (°C)", min: 110.0, max: 190.0, limites: "- / - / 150.0 / 175.0", ref: "Eq. 5.5 / Eq. 9.6" },
                { tag: "CMP01:PDP_REDE", desc: "Ponto de Orvalho da Rede (PDP)", ponto: "I", tipo: "Analógico (°C)", min: -60.0, max: 10.0, limites: "- / - / -30.0 / -20.0", ref: "ISO 8573-1 Classe 2 (-40°C)" },
                { tag: "CMP01:W_ELETRICO", desc: "Potência Elétrica Total", ponto: "Motor", tipo: "Calculado (kW)", min: 20.0, max: 150.0, limites: "- / - / 85.0 / 95.0", ref: "Eq. 4.10 / IEC 60034" },
                { tag: "CMP01:SPC_REAL", desc: "Consumo Específico de Energia", ponto: "Planta", tipo: "Calculado (kW·m⁻³·min)", min: 4.0, max: 10.0, limites: "- / - / 7.2 / 8.5", ref: "ISO 1217 Anexo C" }
            ];
            catalogoPiGlobal = tags;
            renderizarTabelaCatalogo(tags);
        }

        function renderizarTabelaCatalogo(tags) {
            const tbody = document.getElementById('tbody-catalogo-tags');
            tbody.innerHTML = '';
            tags.forEach(t => {
                tbody.innerHTML += `<tr>
                    <td class="p-2 font-bold text-blue-400">${t.tag}</td>
                    <td class="p-2 text-slate-200">${t.desc}</td>
                    <td class="p-2 font-bold text-amber-400">${t.ponto}</td>
                    <td class="p-2 text-slate-400">${t.tipo}</td>
                    <td class="p-2 text-slate-300 font-mono">[${t.min}, ${t.max}]</td>
                    <td class="p-2 text-slate-300 font-mono">${t.limites}</td>
                    <td class="p-2 text-emerald-400">${t.ref}</td>
                </tr>`;
            });
        }

        function filtrarCatalogoTags() {
            const q = document.getElementById('filtro-tags-pi').value.toLowerCase();
            const filtradas = catalogoPiGlobal.filter(t => t.tag.toLowerCase().includes(q) || t.desc.toLowerCase().includes(q) || t.ponto.toLowerCase().includes(q));
            renderizarTabelaCatalogo(filtradas);
        }

        function setSubTabDiag(name) {
            document.getElementById('subview-diag-lab').classList.toggle('hidden', name !== 'lab');
            document.getElementById('subview-diag-motores').classList.toggle('hidden', name !== 'motores');
            document.getElementById('subtab-diag-lab').classList.toggle('active', name === 'lab');
            document.getElementById('subtab-diag-motores').classList.toggle('active', name === 'motores');
            if (name === 'motores') { rodarEkf(); }
        }

        function setSubTabSis(name) {
            document.getElementById('subview-sis-din').classList.toggle('hidden', name !== 'din');
            document.getElementById('subview-sis-psa').classList.toggle('hidden', name !== 'psa');
            document.getElementById('subview-sis-mpc').classList.toggle('hidden', name !== 'mpc');
            document.getElementById('subtab-sis-din').classList.toggle('active', name === 'din');
            document.getElementById('subtab-sis-psa').classList.toggle('active', name === 'psa');
            document.getElementById('subtab-sis-mpc').classList.toggle('active', name === 'mpc');
            if (name === 'psa') rodarPsa();
            if (name === 'mpc') rodarMpc();
        }

        function toggleModoTreinamento() {
            const b = document.getElementById('banner-treinamento');
            const ativo = !b.classList.contains('hidden');
            b.classList.toggle('hidden', ativo);
            document.getElementById('lbl-btn-treino').innerText = ativo ? 'Entrar no Modo Treinamento' : 'Sair do Treinamento';
            if (!ativo) {
                setTab('treinamento');
            }
        }

        function salvarConfiguracoes() {
            carregarDashboard();
            alert('✅ Parâmetros construtivos e de trem aplicados com sucesso no Gêmeo Digital!');
        }

        function atualizarPSet() {
            const pSet = parseFloat(document.getElementById('sl-pset').value);
            const pAmbMbar = parseFloat(document.getElementById('sl-pamb').value);
            const pAmbBar = pAmbMbar / 1000.0;
            const piCalc = pSet / pAmbBar;
            document.getElementById('v-pset').innerText = pSet.toFixed(1) + ' bar';
            document.getElementById('v-pamb').innerText = pAmbMbar.toFixed(0) + ' mbar';
            document.getElementById('v-pamb-txt').innerText = pAmbBar.toFixed(3) + ' bar';
            document.getElementById('v-pi-calc').innerText = piCalc.toFixed(2);
            atualizarParams();
        }

        function atualizarParams() {
            const pSet = parseFloat(document.getElementById('sl-pset').value);
            const pAmbMbar = parseFloat(document.getElementById('sl-pamb').value);
            document.getElementById('v-pset').innerText = pSet.toFixed(1) + ' bar';
            document.getElementById('v-pamb').innerText = pAmbMbar.toFixed(0) + ' mbar';
            document.getElementById('v-fvsd').innerText = parseFloat(document.getElementById('sl-fvsd').value).toFixed(1) + ' Hz';
            document.getElementById('v-dem').innerText = parseFloat(document.getElementById('sl-dem').value).toFixed(1) + ' m³/min';
            document.getElementById('v-tamb').innerText = parseFloat(document.getElementById('sl-tamb').value).toFixed(1) + ' °C';
            document.getElementById('v-ur').innerText = parseFloat(document.getElementById('sl-ur').value).toFixed(0) + ' %';
            document.getElementById('v-tagua').innerText = parseFloat(document.getElementById('sl-tagua').value).toFixed(1) + ' °C';
            document.getElementById('v-folga').innerText = parseFloat(document.getElementById('sl-folga').value).toFixed(4);
            document.getElementById('v-rf').innerText = parseFloat(document.getElementById('sl-rf').value).toFixed(4);
            document.getElementById('v-zeta').innerText = parseFloat(document.getElementById('sl-zeta').value).toFixed(1);
            carregarDashboard();
        }

        function getParametros() {
            const getVal = (id, def) => {
                const el = document.getElementById(id);
                return el ? parseFloat(el.value) : def;
            };
            const pSetBar = parseFloat(document.getElementById('sl-pset').value);
            const pAmbMbar = parseFloat(document.getElementById('sl-pamb').value);
            const pAmbPa = pAmbMbar * 100.0;
            const piTotal = (pSetBar * 1e5) / pAmbPa;

            return {
                t_amb: parseFloat(document.getElementById('sl-tamb').value) + 273.15,
                ur_amb: parseFloat(document.getElementById('sl-ur').value) / 100.0,
                p_amb: pAmbPa,
                pi_total: piTotal,
                fad_m3_min: getVal('cfg-fad', 10.0),
                n_compressores: parseInt(getVal('cfg-ncomp', 1)),
                n: getVal('cfg-npol', 1.35),
                v_i: getVal('cfg-vi', 2.2),
                eta_mec: getVal('cfg-etamec', 0.96),
                k_folga: 0.05,
                folga_rel: parseFloat(document.getElementById('sl-folga').value),
                m_carcaca: getVal('cfg-mcarcaca', 300.0),
                c_carcaca: getVal('cfg-ccarcaca', 460.0),
                cond_ext_carcaca: getVal('cfg-condext', 10.0),
                cond_arref_carcaca: getVal('cfg-condarr', 20.0),
                s_motor: getVal('cfg-smot', 0.02),
                p_fixas_motor: getVal('cfg-pfixas', 1500.0),
                m_dot_vent: getVal('cfg-mvent', 0.5),
                p_loss_hood_outros: 2000.0,
                hood_enclausurado: document.getElementById('cfg-hood-enc') ? document.getElementById('cfg-hood-enc').checked : true,
                f_d_linha: getVal('cfg-fd', 0.02),
                l_linha: getVal('cfg-llinha', 3.0),
                d_linha: getVal('cfg-dlinha', 0.10),
                zeta_filtro: parseFloat(document.getElementById('sl-zeta').value),
                t_agua: parseFloat(document.getElementById('sl-tagua').value) + 273.15,
                ua_projeto: getVal('cfg-ua', 4000.0),
                r_f_equiv: parseFloat(document.getElementById('sl-rf').value),
                eta_sep: 0.98,
                fator_purga: getVal('cfg-purga', 15.0) / 100.0,
                delta_t_regen: 80.0,
                v_vaso: getVal('cfg-vvaso', 2.0),
                p_limite: getVal('cfg-plimite', 6.0) * 1e5,
                demanda_m3_min: parseFloat(document.getElementById('sl-dem').value),
                dp_real_psa: 30000.0,
                pdp_real_c: -40.0,
                eps_recup_psa: getVal('cfg-eps-recup', 0.5),
                cond_rotor: 15.0,
                q_cond_eixo: 50.0,
                delta_nom_um: getVal('cfg-deltanom', 250.0),
                alpha_rotor: 12e-6,
                l_rotor: 1.0,
                alpha_carcaca: 10e-6,
                l_carcaca: 1.0,
                psi_p: 1.0,
                d_p_particula: 0.0015,
                porosidade_leito: 0.38,
                l_leito_psa: 2.3,
                d_vaso_psa: 0.30,
                mu_ar_psa: 2.6e-5
            };
        }

        async function carregarDashboard() {
            const params = getParametros();
            const r = await fetch('/api/simular', { method: 'POST', headers: {'Content-Type': 'application/json'}, body: JSON.stringify(params) });
            const data = await r.json();

            document.getElementById('kpi-pot').innerHTML = `${(data.potencias.w_total / 1000).toFixed(1)} <span class="text-sm font-normal text-slate-400">kW</span>`;
            document.getElementById('kpi-spc').innerHTML = `${data.kpis.spc.toFixed(3)} <span class="text-sm font-normal text-slate-400">kW·m⁻³·min</span>`;
            document.getElementById('kpi-eta').innerHTML = `${(data.kpis.eta_global * 100).toFixed(1)} <span class="text-sm font-normal text-slate-400">%</span>`;

            const exerg = Math.max(0, (data.potencias.w_total - data.potencias.w_isotermico) / 1000);
            document.getElementById('kpi-exerg').innerText = exerg.toFixed(1) + ' kW';
            document.getElementById('kpi-co2').innerText = ((data.potencias.w_total / 1000) * 0.40).toFixed(1) + ' kg/h';
            
            const pdp = data.nos[data.nos.length - 1].pdp_c;
            document.getElementById('kpi-pdp').innerText = pdp.toFixed(1) + ' °C';
            const pdpDelta = pdp - (-40.0);
            document.getElementById('kpi-pdp-delta').innerText = `${pdpDelta >= 0 ? '+' : ''}${pdpDelta.toFixed(1)} vs Classe 2 (-40°C)`;

            document.getElementById('val-pamb-res').innerText = `${data.nos[0].p_bar.toFixed(3)} bar (${(data.nos[0].p_bar * 1000).toFixed(0)} mbar)`;
            document.getElementById('val-dpfiltro-res').innerText = `${data.kpis.dp_filtro_mbar.toFixed(1)} mbar (Sucção: ${data.nos[1].p_bar.toFixed(3)} bar)`;
            document.getElementById('val-tcarcaca').innerText = data.kpis.t_carcaca_c.toFixed(1) + ' °C';
            document.getElementById('val-folga-res').innerText = data.kpis.folga_residual_um.toFixed(1) + ' µm';
            document.getElementById('val-hides').innerText = data.kpis.hi_des.toFixed(3);

            // Gráfico de Nós
            const labels = data.nos.map(n => n.nome.split(':')[0]);
            const press = data.nos.map(n => n.p_bar);
            const temp = data.nos.map(n => n.t_c);

            const ctx = document.getElementById('chart-nos').getContext('2d');
            if (chartNos) chartNos.destroy();
            chartNos = new Chart(ctx, {
                type: 'line',
                data: {
                    labels,
                    datasets: [
                        { label: 'Pressão [bar abs]', data: press, borderColor: '#3b82f6', backgroundColor: 'rgba(59,130,246,0.15)', fill: true, tension: 0.2, yAxisID: 'y' },
                        { label: 'Temperatura [°C]', data: temp, borderColor: '#ef4444', backgroundColor: 'rgba(239,68,68,0.1)', fill: true, tension: 0.2, yAxisID: 'y1' }
                    ]
                },
                options: {
                    responsive: true,
                    scales: {
                        y: { type: 'linear', position: 'left', grid: { color: '#334155' } },
                        y1: { type: 'linear', position: 'right', grid: { drawOnChartArea: false } }
                    }
                }
            });

            // Tabela de Nós
            const tbody = document.getElementById('tbody-nos');
            tbody.innerHTML = '';
            data.nos.forEach(n => {
                const tr = document.createElement('tr');
                tr.innerHTML = `<td class="py-1 text-slate-300 font-semibold">${n.nome}</td><td class="text-blue-400 font-bold font-mono">${n.p_bar.toFixed(3)}</td><td class="text-amber-400 font-bold font-mono">${n.t_c.toFixed(1)}</td><td class="text-purple-400 font-mono">${n.pdp_c.toFixed(1)}</td>`;
                tbody.appendChild(tr);
            });

            // Grassmann — exergia por componente (Eqs. 17.7-17.10)
            const ex = data.exergia;
            if (ex) {
                document.getElementById('kpi-eta-ex').innerText = (ex.eta_ex * 100).toFixed(1) + ' %';
                document.getElementById('kpi-i-total').innerText = ex.i_total_kw.toFixed(2) + ' kW';

                const comp = [
                    ['Filtro admissão', ex.destruicao.filtro_admissao],
                    ['Compressor LP', ex.destruicao.compressor_lp],
                    ['Intercooler', ex.destruicao.intercooler],
                    ['Compressor HP', ex.destruicao.compressor_hp],
                    ['Aftercooler', ex.destruicao.aftercooler],
                    ['Separador', ex.destruicao.separador],
                    ['Secador PSA', ex.destruicao.secador_psa],
                    ['Motor/transmissão', ex.destruicao.motor_transmissao]
                ];
                comp.sort((a, b) => b[1] - a[1]);
                const ctxEx = document.getElementById('chart-exergia').getContext('2d');
                if (chartExergia) chartExergia.destroy();
                chartExergia = new Chart(ctxEx, {
                    type: 'bar',
                    data: {
                        labels: comp.map(c => c[0]),
                        datasets: [{ label: 'İ_k [kW]', data: comp.map(c => c[1]), backgroundColor: '#f59e0b' }]
                    },
                    options: {
                        indexAxis: 'y',
                        responsive: true,
                        scales: {
                            x: { grid: { color: '#334155' }, title: { display: true, text: 'İ_k [kW]' } },
                            y: { grid: { display: false } }
                        }
                    }
                });
            }

            // Tags PI e Expanders
            const rPi = await fetch('/api/pi/snapshot');
            const dataPi = await rPi.json();
            carregarExpandersPI(dataPi.snapshot);
        }

        function carregarExpandersPI(snapshot) {
            const icones = {
                "Painel Elétrico / MCC": "⚡", "Transmissão / Eixos": "⚙️", "Compressão Estágio LP": "🔵",
                "Intercooler": "❄️", "Compressão Estágio HP": "🔴", "Aftercooler": "🌊",
                "Secagem PSA": "💨", "Filtragem de Linha": "🔲", "Vaso de Pressão (Air Receiver)": "🫧",
                "Header / Distribuição": "🔀", "Circuito de Lubrificação": "🟡", "Gêmeo Digital (Saúde)": "🧠"
            };

            const grupos = {};
            let nAlarmes = 0;
            for (let k of Object.keys(snapshot)) {
                const t = snapshot[k];
                if (!grupos[t.subsistema]) grupos[t.subsistema] = [];
                grupos[t.subsistema].push(t);
                if (t.status_alarme_str !== 'Normal') nAlarmes++;
            }

            document.getElementById('kpi-alarmes-cnt').innerText = `${nAlarmes} Ativo(s)`;
            document.getElementById('kpi-alarmes-status').innerText = nAlarmes > 0 ? '⚠️ Verificar tags' : '✅ Todos normais';
            document.getElementById('kpi-alarmes-status').className = nAlarmes > 0 ? 'text-[10px] text-amber-400' : 'text-[10px] text-emerald-400';

            const cont = document.getElementById('pi-expanders-container');
            cont.innerHTML = '';

            for (let sub of Object.keys(grupos).sort()) {
                const tags = grupos[sub];
                const temAlarme = tags.some(t => t.status_alarme_str !== 'Normal');
                const ico = icones[sub] || '📍';

                const details = document.createElement('details');
                details.className = 'card p-3 text-xs';
                if (temAlarme) details.open = true;

                let tableRows = tags.map(t => {
                    let badge = '<span class="badge-normal">OK</span>';
                    if (t.status_alarme_str.includes('Trip')) badge = '<span class="badge-trip">TRIP</span>';
                    else if (t.status_alarme_str.includes('Alerta')) badge = '<span class="badge-alerta">ALERTA</span>';
                    return `<tr class="border-b border-slate-800/60"><td class="py-1 font-mono text-slate-300">${t.tag}</td><td>${t.descricao}</td><td class="font-mono text-blue-400 font-bold">${t.valor.toFixed(3)} ${t.unidade}</td><td>${badge}</td></tr>`;
                }).join('');

                details.innerHTML = `
                    <summary class="font-bold text-slate-200 cursor-pointer flex justify-between items-center select-none">
                        <span>${ico} ${sub}</span>
                        <span class="${temAlarme ? 'text-amber-400' : 'text-emerald-400'} font-normal text-[11px]">${temAlarme ? '⚠️ Atenção Requerida' : '✅ Normal'}</span>
                    </summary>
                    <div class="mt-3 overflow-x-auto">
                        <table class="w-full text-left font-mono">
                            <thead class="text-slate-400 border-b border-slate-700">
                                <tr><th class="pb-1">Tag</th><th class="pb-1">Descrição</th><th class="pb-1">Valor</th><th class="pb-1">Status</th></tr>
                            </thead>
                            <tbody>${tableRows}</tbody>
                        </table>
                    </div>
                `;
                cont.appendChild(details);
            }
        }

        async function aplicarPresetTrem(nComp, fadUnit, red) {
            document.getElementById('cfg-ncomp').value = nComp;
            document.getElementById('cfg-fad').value = fadUnit.toFixed(1);
            document.getElementById('cfg-redundancia').value = red;
            atualizarResumoTrem();
            await carregarFrota(`/api/frota?n_compressores=${nComp}&fad_unitario=${fadUnit}`);
            carregarDashboard();
        }

        function atualizarResumoTrem() {
            const n = parseInt(document.getElementById('cfg-ncomp').value) || 4;
            const fad = parseFloat(document.getElementById('cfg-fad').value) || 10.0;
            const red = document.getElementById('cfg-redundancia').value;

            const vazaoTotal = n * fad;
            const potTotal = n * (fad * 6.2); // ~6.2 kW/(m³/min) SPC nominal

            document.getElementById('res-trem-vazao').innerText = `${vazaoTotal.toFixed(1)} m³/min`;
            document.getElementById('res-trem-pot').innerText = `${potTotal.toFixed(1)} kW`;
            document.getElementById('res-trem-arranjo').innerText = `${n} Unidades (${red})`;
        }

        async function carregarModelosComerciais() {
            if (catalogoModelosComerciais.length === 0) {
                const r = await fetch('/api/modelos-comerciais');
                const data = await r.json();
                catalogoModelosComerciais = data.modelos || [];
                catalogoSecadoras = data.secadoras || [];
                catalogoFiltros = data.filtros || [];
                catalogoVasosPadrao = data.vasos_padrao || [];
            }
            const fabricantes = [...new Set(catalogoModelosComerciais.map(modelo => modelo.fabricante))].sort();
            const fabricanteAnterior = document.getElementById('catalogo-fabricante').value;
            document.getElementById('catalogo-fabricante').innerHTML = '<option value="">Todos</option>'
                + fabricantes.map(fabricante => `<option>${fabricante}</option>`).join('');
            document.getElementById('catalogo-fabricante').value = fabricantes.includes(fabricanteAnterior) ? fabricanteAnterior : '';
            const filtroAnterior = document.getElementById('filtros-modelo').value;
            document.getElementById('filtros-modelo').innerHTML = catalogoFiltros.map(filtro =>
                `<option value="${filtro.id}">${filtro.fabricante} ${filtro.modelo} — ${filtro.capacidade_m3_min.toFixed(2)} m³/min a ${filtro.pressao_referencia_bar} bar</option>`
            ).join('');
            document.getElementById('filtros-modelo').value = filtroAnterior || 'atlas_ud_550_plus';
            atualizarModelosSecadoras();
            renderizarCatalogoFiltrado();
            const editor = document.getElementById('editor-unidades');
            if (editor.children.length === 0 && catalogoModelosComerciais.length > 0) {
                adicionarUnidadeEditor('atlas_zt75_vsd_10_4', 2, 8.4, 2);
                adicionarUnidadeEditor('gardner_ultima_u75', 1, 8.6, 0);
            }
            atualizarConfiguracaoUtilidades();
        }

        function utilidadesPadraoLocal() {
            return {
                secadoras: {
                    quantidade: 1,
                    capacidade_unitaria_m3_min: 25,
                    distribuicao: 'comum',
                    tecnologia: 'psa',
                    modelo_id: 'personalizada',
                    ponto_orvalho_c: -40,
                    purga_percentual: 0
                },
                filtros: {
                    quantidade: 1,
                    modelo_id: 'atlas_ud_550_plus',
                    distribuicao: 'comum',
                    pre_coalescente: true,
                    pos_particulas: true,
                    carvao_ativado: false
                },
                vasos_pulmao: { quantidade: 1, volume_unitario_m3: 2, distribuicao: 'comum' }
            };
        }

        function coletarUtilidades() {
            return {
                secadoras: {
                    quantidade: parseInt(document.getElementById('secadoras-quantidade').value),
                    capacidade_unitaria_m3_min: parseFloat(document.getElementById('secadoras-capacidade').value),
                    distribuicao: document.getElementById('secadoras-distribuicao').value,
                    tecnologia: document.getElementById('secadoras-tecnologia').value,
                    modelo_id: document.getElementById('secadoras-modelo').value,
                    ponto_orvalho_c: parseFloat(document.getElementById('secadoras-pdp').value),
                    purga_percentual: parseFloat(document.getElementById('secadoras-purga').value)
                },
                filtros: {
                    quantidade: parseInt(document.getElementById('filtros-quantidade').value),
                    modelo_id: document.getElementById('filtros-modelo').value,
                    distribuicao: document.getElementById('filtros-distribuicao').value,
                    pre_coalescente: document.getElementById('filtros-pre').checked,
                    pos_particulas: document.getElementById('filtros-pos').checked,
                    carvao_ativado: document.getElementById('filtros-carbono').checked
                },
                vasos_pulmao: {
                    quantidade: parseInt(document.getElementById('vasos-quantidade').value),
                    volume_unitario_m3: parseFloat(document.getElementById('vasos-volume').value),
                    distribuicao: document.getElementById('vasos-distribuicao').value
                }
            };
        }

        function valorDemandaM3Min(id) {
            const valor = parseFloat(document.getElementById(id).value);
            if (!Number.isFinite(valor)) return NaN;
            return document.getElementById('demanda-unidade').value === 'nm3_h' ? valor / 60 : valor;
        }

        function alterarUnidadeDemanda(novaUnidade) {
            const anterior = alterarUnidadeDemanda.unidade || 'm3_min';
            const converter = valor => {
                if (!Number.isFinite(valor)) return valor;
                const emM3Min = anterior === 'nm3_h' ? valor / 60 : valor;
                return novaUnidade === 'nm3_h' ? emM3Min * 60 : emM3Min;
            };
            ['demanda-header', 'demanda-pico-header'].forEach(id => {
                const campo = document.getElementById(id);
                if (campo.value !== '') campo.value = converter(parseFloat(campo.value)).toFixed(2);
            });
            alterarUnidadeDemanda.unidade = novaUnidade;
            atualizarRequisitosProjeto();
        }

        function demandasProjetoLocal() {
            const demandaBase = valorDemandaM3Min('demanda-header');
            const pico = valorDemandaM3Min('demanda-pico-header');
            const demanda = Number.isFinite(pico) ? Math.max(demandaBase, pico) : demandaBase;
            const perdas = parseFloat(document.getElementById('perdas-rede').value) || 0;
            const margem = parseFloat(document.getElementById('margem-capacidade').value) || 0;
            const tecnologia = document.getElementById('secadoras-tecnologia').value;
            const purga = tecnologia === 'psa' ? (parseFloat(document.getElementById('secadoras-purga').value) || 0) : 0;
            const denominadorRede = 1 - perdas / 100;
            const denominadorPurga = 1 - purga / 100;
            const tratamento = denominadorRede > 0 ? demanda * (1 + margem / 100) / denominadorRede : NaN;
            const projeto = denominadorPurga > 0 ? tratamento / denominadorPurga : NaN;
            return { demanda, tratamento, projeto, purga };
        }

        function fatorCorrecaoFiltroLocal(pressao) {
            const pressoes = [1, 2, 3, 4, 5, 6, 7, 8, 10, 12, 14, 16];
            const fatores = [0.38, 0.53, 0.65, 0.75, 0.83, 0.92, 1, 1.06, 1.20, 1.31, 1.41, 1.50];
            if (!Number.isFinite(pressao) || pressao < 1 || pressao > 16) return null;
            const exato = pressoes.indexOf(pressao);
            if (exato >= 0) return fatores[exato];
            const superior = pressoes.findIndex(valor => valor > pressao);
            const fracao = (pressao - pressoes[superior - 1]) / (pressoes[superior] - pressoes[superior - 1]);
            return fatores[superior - 1] + fracao * (fatores[superior] - fatores[superior - 1]);
        }

        function modelosFiltrados() {
            const busca = document.getElementById('catalogo-busca').value.trim().toLowerCase();
            const fabricante = document.getElementById('catalogo-fabricante').value;
            const vazaoMinima = parseFloat(document.getElementById('catalogo-vazao-minima').value) || 0;
            const somenteCompativeis = document.getElementById('catalogo-compativeis').checked;
            const setpoint = parseFloat(document.getElementById('setpoint-header').value);
            const qualidade = document.getElementById('qualidade-header').value;
            return catalogoModelosComerciais.filter(modelo => {
                if (busca && !`${modelo.fabricante} ${modelo.modelo}`.toLowerCase().includes(busca)) return false;
                if (fabricante && modelo.fabricante !== fabricante) return false;
                if (modelo.fad_max_m3_min + 1e-9 < vazaoMinima) return false;
                if (somenteCompativeis && (setpoint < modelo.pressao_min_bar || setpoint > modelo.pressao_max_bar || modelo.qualidade_ar !== qualidade)) return false;
                return true;
            });
        }

        function renderizarCatalogoFiltrado() {
            const modelos = modelosFiltrados();
            document.getElementById('catalogo-resultados').innerText = `${modelos.length} de ${catalogoModelosComerciais.length} modelos. Nm³/h é apenas a conversão aritmética de FAD ×60; confirmar a condição de referência na fonte.`;
            document.getElementById('catalogo-opcoes').innerHTML = modelos.map(modelo => `
                <tr>
                    <td class="p-2"><b>${modelo.fabricante}</b>${modelo.pais_origem ? `<span class="text-slate-500"> · ${modelo.pais_origem}</span>` : ''}<br><span class="text-slate-400">${modelo.modelo}</span></td>
                    <td>${modelo.fad_min_m3_min.toFixed(2)}–${modelo.fad_max_m3_min.toFixed(2)}</td>
                    <td>${(modelo.fad_max_m3_min * 60).toFixed(0)}</td>
                    <td>${modelo.pressao_min_bar.toFixed(1)}–${modelo.pressao_max_bar.toFixed(1)}</td>
                    <td>${modelo.potencia_nominal_kw ?? '—'}</td>
                    <td><a href="${modelo.fonte_url}" target="_blank" rel="noopener" class="text-blue-400 underline">dados</a> · <a href="${modelo.manual_url || modelo.fonte_url}" target="_blank" rel="noopener" class="text-blue-400 underline">manual</a></td>
                    <td><button onclick="adicionarUnidadeEditor('${modelo.id}', 1, ${modelo.pressao_nominal_bar}, 1)" class="bg-slate-700 hover:bg-slate-600 px-2 py-1 rounded text-white">Adicionar</button></td>
                </tr>
            `).join('') || '<tr><td colspan="7" class="p-4 text-center text-slate-400">Nenhum modelo atende aos filtros. Revise pressão, qualidade e vazão.</td></tr>';
            document.querySelectorAll('.editor-modelo').forEach(select => {
                const atual = select.value;
                const modeloAtual = catalogoModelosComerciais.find(modelo => modelo.id === atual);
                const opcoes = modeloAtual && !modelos.some(modelo => modelo.id === atual) ? [modeloAtual, ...modelos] : modelos;
                select.innerHTML = opcoes.map(modelo => `<option value="${modelo.id}" ${modelo.id === atual ? 'selected' : ''}>${modelo.fabricante} — ${modelo.modelo}${modelo.id === atual && !modelos.some(item => item.id === atual) ? ' (fora dos filtros)' : ''}</option>`).join('');
            });
        }

        function atualizarModelosSecadoras() {
            const select = document.getElementById('secadoras-modelo');
            const tecnologia = document.getElementById('secadoras-tecnologia').value;
            const anterior = select.value || 'personalizada';
            const pdpRequerido = parseFloat(document.getElementById('pdp-requerido').value);
            const setpoint = parseFloat(document.getElementById('setpoint-header').value);
            const modelos = catalogoSecadoras.filter(modelo => modelo.tecnologia === tecnologia);
            const compativel = modelo => modelo.ponto_orvalho_c <= pdpRequerido + 1e-9 && modelo.pressao_max_bar + 1e-9 >= setpoint;
            const modeloAnterior = catalogoSecadoras.find(modelo => modelo.id === anterior && modelo.tecnologia === tecnologia);
            const opcoes = modelos.filter(modelo => compativel(modelo) || modelo.id === anterior);
            select.innerHTML = '<option value="personalizada">Personalizada — informar dados</option>' + opcoes.map(modelo =>
                `<option value="${modelo.id}">${modelo.fabricante} ${modelo.modelo} — ${modelo.capacidade_m3_min.toFixed(2)} m³/min · PDP ${modelo.ponto_orvalho_c} °C${compativel(modelo) ? '' : ' (revisar requisitos)'}</option>`
            ).join('');
            const selecionado = modeloAnterior ? anterior : (opcoes.find(compativel)?.id || 'personalizada');
            selecionarSecadoraComercial(selecionado);
        }

        function selecionarSecadoraComercial(id) {
            const select = document.getElementById('secadoras-modelo');
            select.value = id;
            const modelo = catalogoSecadoras.find(item => item.id === id);
            if (modelo) {
                document.getElementById('secadoras-tecnologia').value = modelo.tecnologia;
                document.getElementById('secadoras-capacidade').value = modelo.capacidade_m3_min;
                document.getElementById('secadoras-pdp').value = modelo.ponto_orvalho_c;
            }
            atualizarConfiguracaoUtilidades();
        }

        function atualizarRequisitosProjeto() {
            renderizarCatalogoFiltrado();
            atualizarModelosSecadoras();
            atualizarResumoRequisitos();
        }

        function atualizarResumoRequisitos() {
            const demandas = demandasProjetoLocal();
            const autonomia = parseFloat(document.getElementById('autonomia-reserva').value) || 0;
            const setpoint = parseFloat(document.getElementById('setpoint-header').value);
            const pressaoMinima = parseFloat(document.getElementById('pressao-minima-rede').value);
            const volume = autonomia > 0 && setpoint > pressaoMinima
                ? demandas.demanda * autonomia / 60 * 1.01325 / (setpoint - pressaoMinima)
                : null;
            atualizarResumoRequisitos.volume = volume;
            document.getElementById('requisitos-resumo').innerHTML = Number.isFinite(demandas.projeto)
                ? `Rede <b>${demandas.demanda.toFixed(2)} m³/min</b> · tratamento <b>${demandas.tratamento.toFixed(2)}</b> · compressores com purga <b>${demandas.projeto.toFixed(2)} m³/min</b>${volume !== null ? ` · reserva estimada <b>${volume.toFixed(2)} m³</b>` : ''}`
                : '<span class="text-red-400">Revise demanda, perdas, margem e purga.</span>';
            document.getElementById('btn-volume-reserva').disabled = volume === null;
            document.getElementById('btn-volume-reserva').classList.toggle('opacity-50', volume === null);
        }

        function aplicarRequisitosProjeto() {
            atualizarRequisitosProjeto();
            marcarFaseProjeto('frota');
            document.getElementById('projeto-frota').scrollIntoView({ behavior: 'smooth', block: 'start' });
        }

        function usarVolumeReservaEstimado() {
            const volume = atualizarResumoRequisitos.volume;
            if (!Number.isFinite(volume)) return;
            const quantidade = Math.max(1, parseInt(document.getElementById('vasos-quantidade').value) || 1);
            document.getElementById('vasos-volume').value = Math.ceil(volume / quantidade * 100) / 100;
            atualizarConfiguracaoUtilidades();
        }

        function vasosConfiguradosLocal(utilidades, existentes) {
            const vasos = [];
            const antigo = id => existentes.find(vaso => vaso.id === id);
            const posicaoAnterior = anterior => Number.isFinite(anterior?.x) && Number.isFinite(anterior?.y)
                ? { x_m: anterior.x, y_m: anterior.y, rotacao_graus: 0 }
                : (anterior?.posicao ?? null);
            const quantidadeVasos = Math.max(0, Math.min(16, utilidades.vasos_pulmao.quantidade || 0));
            for (let indice = 0; indice < quantidadeVasos; indice++) {
                const numero = indice + 1;
                const porTrem = utilidades.vasos_pulmao.distribuicao === 'por_trem';
                const id = porTrem ? `TK-AR-T${String(numero).padStart(2, '0')}` : `TK-AR-${String(numero).padStart(2, '0')}`;
                const anterior = antigo(id);
                vasos.push({
                    id,
                    nome: porTrem ? `Vaso pulmão — trem ${numero}` : `Vaso pulmão de ar ${numero}`,
                    tipo: 'vaso_pulmao',
                    diametro_m: anterior?.diametro_m ?? 1.20,
                    altura_m: anterior?.altura_m ?? 2.40,
                    volume_m3: utilidades.vasos_pulmao.volume_unitario_m3,
                    comprimento_m: null,
                    largura_m: null,
                    trem: porTrem ? numero : null,
                    posicao: posicaoAnterior(anterior)
                });
            }
            const secadora = catalogoSecadoras.find(modelo => modelo.id === utilidades.secadoras.modelo_id);
            const quantidadeSecadoras = Math.max(0, Math.min(16, utilidades.secadoras.quantidade || 0));
            for (let indice = 0; indice < quantidadeSecadoras; indice++) {
                const numero = indice + 1;
                const porTrem = utilidades.secadoras.distribuicao === 'por_trem';
                const prefixo = porTrem ? `PSA-T${String(numero).padStart(2, '0')}` : quantidadeSecadoras === 1 ? 'PSA' : `PSA-${String(numero).padStart(2, '0')}`;
                if (utilidades.secadoras.tecnologia === 'psa') {
                    ['A', 'B'].forEach(torre => {
                        const id = `${prefixo}-${torre}`;
                        const anterior = antigo(id);
                        vasos.push({
                            id,
                            nome: porTrem ? `Torre ${torre} — secadora do trem ${numero}` : `Torre ${torre} — secadora ${numero}`,
                            tipo: 'torre_psa',
                            diametro_m: anterior?.diametro_m ?? 0.30,
                            altura_m: anterior?.altura_m ?? 2.80,
                            volume_m3: null,
                            comprimento_m: null,
                            largura_m: null,
                            trem: porTrem ? numero : null,
                            posicao: posicaoAnterior(anterior)
                        });
                    });
                } else {
                    const id = porTrem ? `DRY-T${String(numero).padStart(2, '0')}` : `DRY-${String(numero).padStart(2, '0')}`;
                    const anterior = antigo(id);
                    vasos.push({
                        id,
                        nome: secadora ? `${secadora.fabricante} ${secadora.modelo} — ${porTrem ? `trem ${numero}` : 'comum'}` : 'Secadora personalizada',
                        tipo: utilidades.secadoras.tecnologia === 'tambor_rotativo' ? 'secadora_tambor' : 'secadora_refrigeracao',
                        diametro_m: anterior?.diametro_m ?? 0.80,
                        altura_m: anterior?.altura_m ?? secadora?.dimensoes_m.altura ?? 1.80,
                        volume_m3: null,
                        comprimento_m: anterior?.comprimento_m ?? secadora?.dimensoes_m.comprimento ?? 1.20,
                        largura_m: anterior?.largura_m ?? secadora?.dimensoes_m.largura ?? 0.80,
                        trem: porTrem ? numero : null,
                        posicao: posicaoAnterior(anterior)
                    });
                }
            }
            const filtro = catalogoFiltros.find(modelo => modelo.id === utilidades.filtros.modelo_id);
            const estagios = [
                [utilidades.filtros.pre_coalescente, 'PRE', 'filtro_pre', 'Pré-filtro coalescente'],
                [utilidades.filtros.pos_particulas, 'POS', 'filtro_pos', 'Filtro final de partículas'],
                [utilidades.filtros.carvao_ativado, 'CAR', 'filtro_carvao', 'Filtro de carvão ativado']
            ];
            const quantidadeFiltros = Math.max(0, Math.min(16, utilidades.filtros.quantidade || 0));
            for (let indice = 0; indice < quantidadeFiltros; indice++) {
                const numero = indice + 1;
                const porTrem = utilidades.filtros.distribuicao === 'por_trem';
                estagios.forEach(([ativo, sufixo, tipo, nome]) => {
                    if (!ativo) return;
                    const id = porTrem ? `FLT-${sufixo}-T${String(numero).padStart(2, '0')}` : `FLT-${sufixo}-${String(numero).padStart(2, '0')}`;
                    const anterior = antigo(id);
                    vasos.push({
                        id,
                        nome: `${nome} ${filtro ? `${filtro.fabricante} ${filtro.modelo}` : ''}`.trim(),
                        tipo,
                        diametro_m: anterior?.diametro_m ?? 0.20,
                        altura_m: anterior?.altura_m ?? filtro?.dimensoes_m.altura ?? 0.60,
                        volume_m3: null,
                        comprimento_m: anterior?.comprimento_m ?? filtro?.dimensoes_m.comprimento ?? 0.20,
                        largura_m: anterior?.largura_m ?? filtro?.dimensoes_m.largura ?? 0.20,
                        trem: porTrem ? numero : null,
                        posicao: posicaoAnterior(anterior)
                    });
                });
            }
            return vasos;
        }

        function atualizarConfiguracaoUtilidades() {
            const personalizada = document.getElementById('secadoras-modelo').value === 'personalizada';
            document.getElementById('secadoras-capacidade').readOnly = !personalizada;
            document.getElementById('secadoras-pdp').readOnly = !personalizada;
            document.getElementById('secadoras-capacidade').classList.toggle('opacity-70', !personalizada);
            document.getElementById('secadoras-pdp').classList.toggle('opacity-70', !personalizada);
            document.getElementById('secadoras-purga-grupo').classList.toggle('hidden', document.getElementById('secadoras-tecnologia').value !== 'psa');
            const existentes = layoutVasos.length > 0 ? layoutVasos : catalogoVasosPadrao;
            layoutVasos = vasosConfiguradosLocal(coletarUtilidades(), existentes);
            atualizarResumoRequisitos();
            atualizarGraficoComposicao();
            if (!document.getElementById('view-layout').classList.contains('hidden')) reconstruirLayout();
        }

        function adicionarUnidadeEditor(modeloId, quantidade, setpoint, emServico = null) {
            if (catalogoModelosComerciais.length === 0) return;
            const modelo = catalogoModelosComerciais.find(item => item.id === modeloId) || modelosFiltrados()[0] || catalogoModelosComerciais[0];
            const instalados = quantidade || 1;
            const ativos = emServico ?? instalados;
            const linha = document.createElement('div');
            linha.className = 'grid grid-cols-12 gap-2 items-center bg-slate-900/60 border border-slate-700 rounded p-2';
            const filtrados = modelosFiltrados();
            const opcoesModelos = filtrados.some(item => item.id === modelo.id) ? filtrados : [modelo, ...filtrados];
            const opcoes = opcoesModelos.map(item =>
                `<option value="${item.id}" ${item.id === modelo.id ? 'selected' : ''}>${item.fabricante} — ${item.modelo}${item.id === modelo.id && !filtrados.some(filtrado => filtrado.id === modelo.id) ? ' (fora dos filtros)' : ''}</option>`
            ).join('');
            linha.innerHTML = `
                <select class="editor-modelo col-span-5 bg-slate-900 border border-slate-700 rounded p-2 text-xs text-slate-200">${opcoes}</select>
                <input class="editor-quantidade col-span-2 bg-slate-900 border border-slate-700 rounded p-2 text-xs text-slate-200" type="number" min="1" max="16" step="1" value="${instalados}">
                <input class="editor-em-servico col-span-2 bg-slate-900 border border-slate-700 rounded p-2 text-xs text-slate-200" type="number" min="0" max="16" step="1" value="${ativos}">
                <input class="editor-setpoint col-span-2 bg-slate-900 border border-slate-700 rounded p-2 text-xs text-slate-200" type="number" min="1" max="13" step="0.1" value="${setpoint || modelo.pressao_nominal_bar}">
                <button class="editor-remover col-span-1 text-red-400 hover:text-red-300 font-bold" title="Remover grupo">×</button>
            `;
            linha.querySelector('.editor-modelo').addEventListener('change', atualizarGraficoComposicao);
            linha.querySelector('.editor-quantidade').addEventListener('input', atualizarGraficoComposicao);
            linha.querySelector('.editor-em-servico').addEventListener('input', atualizarGraficoComposicao);
            linha.querySelector('.editor-setpoint').addEventListener('input', atualizarGraficoComposicao);
            linha.querySelector('.editor-remover').addEventListener('click', () => {
                linha.remove();
                atualizarConfiguracaoUtilidades();
            });
            document.getElementById('editor-unidades').appendChild(linha);
            atualizarGraficoComposicao();
        }

        function aplicarFilosofiaSelecionada() {
            let restantes = parseInt(document.getElementById('filosofia-operacao').value) || 0;
            document.querySelectorAll('#editor-unidades > div').forEach(linha => {
                const instalados = parseInt(linha.querySelector('.editor-quantidade').value) || 0;
                const ativos = Math.min(instalados, restantes);
                linha.querySelector('.editor-em-servico').value = ativos;
                restantes -= ativos;
            });
            atualizarGraficoComposicao();
        }

        function coletarComposicao() {
            return {
                id: composicaoId,
                nome: document.getElementById('frota-nome').value.trim(),
                unidades: Array.from(document.querySelectorAll('#editor-unidades > div')).map(linha => ({
                    modelo_id: linha.querySelector('.editor-modelo').value,
                    quantidade: parseInt(linha.querySelector('.editor-quantidade').value),
                    em_servico: parseInt(linha.querySelector('.editor-em-servico').value),
                    setpoint_bar: parseFloat(linha.querySelector('.editor-setpoint').value)
                })),
                setpoint_bar: parseFloat(document.getElementById('setpoint-header').value),
                demanda_m3_min: valorDemandaM3Min('demanda-header'),
                demanda_pico_m3_min: Number.isFinite(valorDemandaM3Min('demanda-pico-header')) ? valorDemandaM3Min('demanda-pico-header') : null,
                qualidade_requerida: document.getElementById('qualidade-header').value,
                ponto_orvalho_requerido_c: parseFloat(document.getElementById('pdp-requerido').value),
                perdas_rede_percent: parseFloat(document.getElementById('perdas-rede').value),
                margem_capacidade_percent: parseFloat(document.getElementById('margem-capacidade').value),
                autonomia_reserva_s: parseFloat(document.getElementById('autonomia-reserva').value),
                pressao_minima_rede_bar: parseFloat(document.getElementById('pressao-minima-rede').value),
                controlador_comum: document.getElementById('controle-header').checked,
                retencao_individual: document.getElementById('retencao-header').checked,
                isolamento_individual: document.getElementById('isolamento-header').checked,
                protecao_individual: document.getElementById('protecao-header').checked,
                utilidades: coletarUtilidades(),
                layout: coletarLayout()
            };
        }

        function coletarLayout() {
            const totalAtual = coletarUnidadesSemLayout().length;
            const vasos = layoutVasos.length > 0 ? layoutVasos : catalogoVasosPadrao;
            return {
                afastamento_m: parseFloat(document.getElementById('layout-afastamento').value),
                corredor_m: parseFloat(document.getElementById('layout-corredor').value),
                posicoes: layoutUnidades.length === totalAtual
                    ? layoutUnidades.map(unidade => ({ x_m: unidade.x, y_m: unidade.y, rotacao_graus: unidade.rotacao }))
                    : [],
                vasos: vasos.map(vaso => ({
                    id: vaso.id,
                    nome: vaso.nome,
                    tipo: vaso.tipo,
                    diametro_m: vaso.diametro_m,
                    altura_m: vaso.altura_m,
                    volume_m3: vaso.volume_m3,
                    comprimento_m: vaso.comprimento_m ?? null,
                    largura_m: vaso.largura_m ?? null,
                    trem: vaso.trem ?? null,
                    posicao: Number.isFinite(vaso.x) && Number.isFinite(vaso.y)
                        ? { x_m: vaso.x, y_m: vaso.y, rotacao_graus: 0 }
                        : null
                }))
            };
        }

        function coletarUnidadesSemLayout() {
            const unidades = [];
            document.querySelectorAll('#editor-unidades > div').forEach(linha => {
                const modeloId = linha.querySelector('.editor-modelo').value;
                const quantidade = parseInt(linha.querySelector('.editor-quantidade').value) || 0;
                const setpoint = parseFloat(linha.querySelector('.editor-setpoint').value);
                for (let indice = 0; indice < quantidade; indice++) unidades.push({ modeloId, setpoint });
            });
            return unidades;
        }

        function atualizarGraficoComposicao() {
            const grafico = document.getElementById('composicao-grafica');
            if (!grafico) return;
            grafico.innerHTML = '';
            const composicao = coletarComposicao();
            const linha = document.createElement('div');
            linha.className = 'flex items-start justify-center gap-3';
            let total = 0;
            let totalAtivo = 0;
            let fadTotal = 0;
            let fadAtiva = 0;
            const capacidades = [];
            composicao.unidades.forEach(grupo => {
                const modelo = catalogoModelosComerciais.find(item => item.id === grupo.modelo_id);
                if (!modelo) return;
                const quantidade = Math.max(0, Math.min(16, grupo.quantidade || 0));
                const ativos = Math.max(0, Math.min(quantidade, grupo.em_servico ?? quantidade));
                total += quantidade;
                totalAtivo += ativos;
                fadTotal += quantidade * modelo.fad_max_m3_min;
                fadAtiva += ativos * modelo.fad_max_m3_min;
                for (let indice = 0; indice < quantidade; indice++) capacidades.push(modelo.fad_max_m3_min);
                for (let indice = 1; indice <= quantidade; indice++) {
                    const emServico = indice <= ativos;
                    const no = document.createElement('div');
                    no.className = 'w-36 flex flex-col items-center text-center';
                    no.innerHTML = `
                        <div class="w-full h-28 bg-slate-800 border-2 ${emServico ? 'border-cyan-600' : 'border-slate-600 opacity-70'} rounded-lg p-2 shadow">
                            <div class="text-[10px] font-bold text-white">${modelo.fabricante}</div>
                            <div class="text-[10px] text-cyan-300">${modelo.modelo}</div>
                            <div class="text-[10px] ${emServico ? 'text-emerald-300' : 'text-slate-400'} mt-1">${emServico ? 'EM SERVIÇO' : 'RESERVA'} · U${indice}/${quantidade}</div>
                            <div class="text-xs text-amber-300 font-mono mt-1">${Number.isFinite(grupo.setpoint_bar) ? grupo.setpoint_bar.toFixed(1) : '—'} bar</div>
                        </div>
                        <div class="w-0.5 h-6 ${emServico ? 'bg-cyan-500' : 'bg-slate-600'}"></div>
                    `;
                    linha.appendChild(no);
                }
            });
            if (total === 0) {
                linha.innerHTML = '<div class="text-xs text-slate-400 p-4">Adicione ao menos uma unidade para visualizar a frota.</div>';
            }
            grafico.appendChild(linha);
            const barra = document.createElement('div');
            barra.className = 'h-1 bg-cyan-500 rounded-full min-w-40';
            grafico.appendChild(barra);
            const header = document.createElement('div');
            header.className = 'mt-2 mx-auto w-fit bg-cyan-950 border border-cyan-500 rounded px-4 py-2 text-center text-xs';
            header.innerHTML = `<b class="text-cyan-200">HEADER</b><span class="text-slate-300"> — ${Number.isFinite(composicao.setpoint_bar) ? composicao.setpoint_bar.toFixed(1) : '—'} bar · demanda ${Number.isFinite(composicao.demanda_m3_min) ? composicao.demanda_m3_min.toFixed(1) : '—'} m³/min · ${totalAtivo} de ${total}</span>`;
            grafico.appendChild(header);

            const secadoras = composicao.utilidades.secadoras;
            const filtros = composicao.utilidades.filtros;
            const vasos = composicao.utilidades.vasos_pulmao;
            const capacidadeSecagem = (secadoras.quantidade || 0) * (secadoras.capacidade_unitaria_m3_min || 0);
            const volumeTotal = (vasos.quantidade || 0) * (vasos.volume_unitario_m3 || 0);
            const filtro = catalogoFiltros.find(modelo => modelo.id === filtros.modelo_id);
            const fatorFiltro = fatorCorrecaoFiltroLocal(composicao.setpoint_bar) || 0;
            const capacidadeFiltragem = (filtros.quantidade || 0) * (filtro?.capacidade_m3_min || 0) * fatorFiltro;
            const tecnologiaSecagem = { psa: 'PSA', tambor_rotativo: 'tambor', refrigeracao: 'refrigeração' }[secadoras.tecnologia] || secadoras.tecnologia;
            const utilidades = document.createElement('div');
            utilidades.className = 'mt-3 flex flex-wrap justify-center gap-3 text-xs';
            utilidades.innerHTML = `
                <div class="bg-cyan-950/50 border border-cyan-700 rounded px-4 py-2"><b>SECADORAS · ${tecnologiaSecagem.toUpperCase()}</b><br>${secadoras.quantidade || 0} × ${Number(secadoras.capacidade_unitaria_m3_min || 0).toFixed(1)} m³/min · ${secadoras.distribuicao === 'por_trem' ? 'uma por trem' : 'comum(ns)'}</div>
                <div class="bg-emerald-950/50 border border-emerald-700 rounded px-4 py-2"><b>FILTRAGEM</b><br>${filtros.quantidade || 0} linha(s) · ${capacidadeFiltragem.toFixed(1)} m³/min na pressão do projeto</div>
                <div class="bg-violet-950/50 border border-violet-700 rounded px-4 py-2"><b>VASOS PULMÃO</b><br>${vasos.quantidade || 0} × ${Number(vasos.volume_unitario_m3 || 0).toFixed(1)} m³ · ${vasos.distribuicao === 'por_trem' ? 'um por trem' : 'comum(ns)'}</div>
            `;
            grafico.appendChild(utilidades);

            const filosofia = document.getElementById('filosofia-operacao');
            if (filosofia.options.length !== total) {
                filosofia.innerHTML = Array.from({ length: total }, (_, indice) => `<option value="${indice + 1}">${indice + 1} de ${total}</option>`).join('');
            }
            if (totalAtivo > 0) filosofia.value = String(totalAtivo);
            capacidades.sort((a, b) => b - a);
            let acumulada = 0;
            let minimo = null;
            capacidades.forEach((capacidade, indice) => {
                acumulada += capacidade;
                if (minimo === null && acumulada + 1e-9 >= demandasProjetoLocal().projeto) minimo = indice + 1;
            });
            const reserva = total - totalAtivo;
            const minimoTexto = minimo === null ? 'demanda acima da FAD instalada' : `mínimo estimado: ${minimo} em serviço + ${reserva} reserva = ${minimo + reserva} instalados`;
            const demandas = demandasProjetoLocal();
            document.getElementById('dimensionamento-composicao').innerHTML = `<b>${totalAtivo} de ${total}</b> · FAD ativa ${fadAtiva.toFixed(2)} / instalada ${fadTotal.toFixed(2)} m³/min · demanda de projeto ${demandas.projeto.toFixed(2)} m³/min · ${minimoTexto}. A estimativa preserva a reserva atual.`;
            const torres = secadoras.tecnologia === 'psa' ? `, ${2 * (secadoras.quantidade || 0)} torre(s)` : ', um pacote por secadora';
            document.getElementById('resumo-secadoras').innerText = `${tecnologiaSecagem}: capacidade agregada ${capacidadeSecagem.toFixed(2)} m³/min · ${secadoras.quantidade || 0} secadora(s)${torres} · PDP ${secadoras.ponto_orvalho_c} °C.`;
            document.getElementById('resumo-filtros').innerText = `${filtro ? `${filtro.fabricante} ${filtro.modelo}` : 'Filtro não encontrado'} · ${capacidadeFiltragem.toFixed(2)} m³/min agregados a ${composicao.setpoint_bar.toFixed(1)} bar (fator ${fatorFiltro.toFixed(3)}).`;
            const volumeRecomendado = atualizarResumoRequisitos.volume;
            document.getElementById('resumo-vasos').innerText = `Volume geométrico agregado: ${volumeTotal.toFixed(2)} m³ · ${vasos.quantidade || 0} vaso(s)${volumeRecomendado !== null && Number.isFinite(volumeRecomendado) ? ` · mínimo estimado para autonomia: ${volumeRecomendado.toFixed(2)} m³` : ''}.`;
            const secadoraComercial = catalogoSecadoras.find(modelo => modelo.id === secadoras.modelo_id);
            document.getElementById('fontes-secadora').innerHTML = secadoraComercial
                ? `<a href="${secadoraComercial.fonte_url}" target="_blank" rel="noopener" class="text-blue-400 underline">Fonte dos dados</a> · <a href="${secadoraComercial.manual_url || secadoraComercial.fonte_url}" target="_blank" rel="noopener" class="text-blue-400 underline">Manual/documentação</a><br>${secadoraComercial.fonte_descricao} (consulta ${secadoraComercial.data_consulta}).`
                : 'Modelo personalizado: capacidade e PDP são premissas do usuário, sem fonte comercial associada.';
            document.getElementById('fontes-filtros').innerHTML = filtro
                ? `<a href="${filtro.fonte_url}" target="_blank" rel="noopener" class="text-blue-400 underline">Brochura e tabela de correção</a><br>${filtro.fonte_descricao} (consulta ${filtro.data_consulta}).`
                : 'Selecione um filtro catalogado.';
            document.getElementById('resumo-composicao').innerText = `${totalAtivo} em serviço + ${reserva} reserva · FAD ativa ${fadAtiva.toFixed(2)} m³/min`;
            if (!document.getElementById('view-layout').classList.contains('hidden')) reconstruirLayout();
        }

        function exibirDimensionamento(dimensionamento) {
            if (!dimensionamento) return;
            const minimo = dimensionamento.minimo_unidades_em_servico === null
                ? 'Não há combinação dos modelos instalados que atenda à demanda.'
                : `Mínimo estimado: ${dimensionamento.minimo_unidades_em_servico} em serviço e ${dimensionamento.minimo_unidades_instaladas} instalados, mantendo ${dimensionamento.unidades_reserva} de reserva.`;
            document.getElementById('dimensionamento-validado').innerHTML = `
                <div class="bg-slate-900/70 border border-slate-700 rounded p-3 grid grid-cols-1 md:grid-cols-2 xl:grid-cols-4 gap-2 text-slate-300">
                    <div><b class="text-cyan-200">Compressores:</b> ${dimensionamento.filosofia_operacao} · ${dimensionamento.fad_em_servico_m3_min.toFixed(2)} m³/min ativos<br>Demanda de projeto: ${dimensionamento.demanda_projeto_m3_min.toFixed(2)} m³/min<br>${minimo}</div>
                    <div><b class="text-cyan-200">Secagem:</b> ${dimensionamento.secadora_modelo}<br>${dimensionamento.secadoras_instaladas} × ${(dimensionamento.capacidade_secagem_total_m3_min / Math.max(1, dimensionamento.secadoras_instaladas)).toFixed(2)} = ${dimensionamento.capacidade_secagem_total_m3_min.toFixed(2)} m³/min<br>PDP ${dimensionamento.ponto_orvalho_secadora_c ?? '—'} °C · purga considerada ${dimensionamento.purga_secagem_percentual.toFixed(1)}%</div>
                    <div><b class="text-emerald-200">Filtragem:</b> ${dimensionamento.filtro_modelo}<br>${dimensionamento.filtros_instalados} corpos de filtro · ${dimensionamento.capacidade_filtragem_total_m3_min.toFixed(2)} m³/min<br>${dimensionamento.distribuicao_filtros === 'por_trem' ? 'Uma linha por trem' : 'Comum aos trens'}</div>
                    <div><b class="text-violet-200">Vasos:</b> ${dimensionamento.vasos_pulmao_instalados} · volume total ${dimensionamento.volume_pulmao_total_m3.toFixed(2)} m³<br>${dimensionamento.volume_pulmao_recomendado_m3 === null ? 'Sem requisito de autonomia' : `Mínimo para autonomia: ${dimensionamento.volume_pulmao_recomendado_m3.toFixed(2)} m³`}<br>${dimensionamento.distribuicao_vasos === 'por_trem' ? 'Um por trem' : 'Comum aos trens'}</div>
                </div>`;
        }

        function exibirValidacao(validacao) {
            const destino = document.getElementById('validacao-header');
            const mensagens = [...(validacao.erros || []), ...(validacao.avisos || [])];
            destino.innerHTML = (validacao.compativel
                ? `<div class="text-emerald-400 font-bold">Combinação preliminar compatível. FAD agregada: ${validacao.fad_total_m3_min.toFixed(2)} m³/min.</div>`
                : '<div class="text-red-400 font-bold">Combinação não aceita para a simulação.</div>')
                + mensagens.map(mensagem => `<div class="text-amber-300">${mensagem}</div>`).join('');
        }

        async function aplicarComposicao() {
            const composicao = coletarComposicao();
            const r = await fetch('/api/frota/composicao', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify(composicao)
            });
            const data = await r.json();
            exibirValidacao(data.validacao);
            exibirDimensionamento(data.dimensionamento);
            const modelos = composicao.unidades.map(grupo => catalogoModelosComerciais.find(modelo => modelo.id === grupo.modelo_id)).filter(Boolean);
            document.getElementById('fontes-header').innerHTML = modelos.map(modelo =>
                `<div><b>${modelo.fabricante} ${modelo.modelo}</b>: <a href="${modelo.fonte_url}" target="_blank" rel="noopener" class="text-blue-400 underline">fonte dos dados</a> · <a href="${modelo.manual_url || modelo.fonte_url}" target="_blank" rel="noopener" class="text-blue-400 underline">manual/documentação</a> (consulta ${modelo.data_consulta}).<br><span class="text-slate-500">${modelo.fonte_descricao}</span></div>`
            ).join('');
            if (data.validacao.compativel) {
                reconstruirLayout(data.composicao);
                await carregarFrota();
            }
        }

        async function inicializarLayout() {
            await carregarModelosComerciais();
            reconstruirLayout();
            prepararEventosLayout();
        }

        function reconstruirLayout(composicao = coletarComposicao()) {
            layoutSelecao = null;
            const base = coletarUnidadesSemLayout();
            const layout = composicao.layout || {};
            const posicoes = layout.posicoes && layout.posicoes.length === base.length
                ? layout.posicoes
                : [];
            layoutUnidades = base.map((item, indice) => {
                const modelo = catalogoModelosComerciais.find(modelo => modelo.id === item.modeloId);
                if (!modelo) return null;
                const posicao = posicoes[indice];
                return {
                    indice,
                    modelo,
                    setpoint: item.setpoint,
                    x: posicao ? posicao.x_m : 0,
                    y: posicao ? posicao.y_m : 0,
                    rotacao: posicao ? posicao.rotacao_graus : 0,
                    comprimento: modelo.dimensoes_m.comprimento,
                    largura: modelo.dimensoes_m.largura,
                    altura: modelo.dimensoes_m.altura
                };
            }).filter(Boolean);
            if (posicoes.length === 0 && layoutUnidades.length > 0) {
                const automaticas = layoutAutomatico(base.length);
                layoutUnidades.forEach((unidade, indice) => Object.assign(unidade, automaticas[indice]));
            }
            const vasos = layout.vasos && layout.vasos.length > 0 ? layout.vasos : catalogoVasosPadrao;
            const configurados = vasosConfiguradosLocal(composicao.utilidades || utilidadesPadraoLocal(), vasos);
            layoutVasos = configurados.map(vaso => ({
                ...vaso,
                x: vaso.posicao ? vaso.posicao.x_m : null,
                y: vaso.posicao ? vaso.posicao.y_m : null
            }));
            posicionarVasosAutomaticos();
            desenharLayout();
        }

        function posicionarVasosAutomaticos() {
            const afastamento = parseFloat(document.getElementById('layout-afastamento').value) || 0;
            const corredor = parseFloat(document.getElementById('layout-corredor').value) || 0;
            let y = layoutUnidades.reduce((maximo, unidade) => {
                const dim = dimensoesUnidade(unidade);
                return Math.max(maximo, unidade.y + dim.largura);
            }, 0) + corredor + afastamento;
            if (layoutUnidades.length === 0) y = afastamento;
            let x = afastamento;
            layoutVasos.forEach(vaso => {
                if (!Number.isFinite(vaso.x) || !Number.isFinite(vaso.y)) {
                    vaso.x = x;
                    vaso.y = y;
                }
                x += dimensoesVasoLayout(vaso).comprimento + 2 * afastamento;
            });
        }

        function layoutAutomatico(total) {
            const afastamento = parseFloat(document.getElementById('layout-afastamento').value) || 0;
            const corredor = parseFloat(document.getElementById('layout-corredor').value) || 0;
            const posicoes = [];
            let y = afastamento;
            for (let inicio = 0; inicio < total; inicio += 4) {
                let x = afastamento;
                let larguraMaxima = 0;
                for (let indice = inicio; indice < Math.min(inicio + 4, total); indice++) {
                    const unidade = layoutUnidades[indice];
                    posicoes.push({ x, y, rotacao: 0 });
                    x += unidade.comprimento + 2 * afastamento;
                    larguraMaxima = Math.max(larguraMaxima, unidade.largura);
                }
                y += larguraMaxima + 2 * afastamento + corredor;
            }
            return posicoes;
        }

        function aplicarArranjoAutomatico() {
            const composicao = coletarComposicao();
            composicao.layout.posicoes = [];
            composicao.layout.vasos = composicao.layout.vasos.map(vaso => ({ ...vaso, posicao: null }));
            reconstruirLayout(composicao);
        }

        function atualizarParametrosLayout() {
            desenharLayout();
        }

        function dimensoesUnidade(unidade) {
            const rotacao = ((unidade.rotacao % 360) + 360) % 360;
            return rotacao === 90 || rotacao === 270
                ? { comprimento: unidade.largura, largura: unidade.comprimento }
                : { comprimento: unidade.comprimento, largura: unidade.largura };
        }

        function dimensoesVasoLayout(vaso) {
            return {
                comprimento: vaso.comprimento_m ?? vaso.diametro_m,
                largura: vaso.largura_m ?? vaso.diametro_m,
                retangular: vaso.comprimento_m !== null && vaso.comprimento_m !== undefined
                    || vaso.largura_m !== null && vaso.largura_m !== undefined
            };
        }

        function limitesLayoutAtual() {
            const afastamento = parseFloat(document.getElementById('layout-afastamento').value) || 0;
            let largura = 1;
            let altura = 1;
            let alturaMaxima = 0;
            let baseMaquinas = 0;
            let baseVasos = 0;
            layoutUnidades.forEach(unidade => {
                const dim = dimensoesUnidade(unidade);
                largura = Math.max(largura, unidade.x + dim.comprimento + afastamento);
                altura = Math.max(altura, unidade.y + dim.largura + afastamento);
                alturaMaxima = Math.max(alturaMaxima, unidade.altura);
                baseMaquinas += dim.comprimento * dim.largura;
            });
            layoutVasos.forEach(vaso => {
                const dim = dimensoesVasoLayout(vaso);
                largura = Math.max(largura, vaso.x + dim.comprimento + afastamento);
                altura = Math.max(altura, vaso.y + dim.largura + afastamento);
                alturaMaxima = Math.max(alturaMaxima, vaso.altura_m);
                baseVasos += dim.retangular ? dim.comprimento * dim.largura : Math.PI * vaso.diametro_m * vaso.diametro_m / 4;
            });
            return { largura, altura, alturaMaxima, baseMaquinas, baseVasos };
        }

        function colisoesLayout() {
            const afastamento = parseFloat(document.getElementById('layout-afastamento').value) || 0;
            const colisoes = [];
            const maquinas = layoutUnidades.map(unidade => {
                const dim = dimensoesUnidade(unidade);
                return {
                    chave: `U${unidade.indice}`,
                    nome: `U${String(unidade.indice + 1).padStart(2, '0')}`,
                    envelope: [unidade.x - afastamento, unidade.y - afastamento,
                        unidade.x + dim.comprimento + afastamento, unidade.y + dim.largura + afastamento]
                };
            });
            const vasos = layoutVasos.map((vaso, indice) => {
                const dim = dimensoesVasoLayout(vaso);
                return {
                    chave: `V${indice}`,
                    nome: vaso.id,
                    envelope: [vaso.x - afastamento, vaso.y - afastamento,
                        vaso.x + dim.comprimento + afastamento, vaso.y + dim.largura + afastamento]
                };
            });
            const equipamentos = [...maquinas, ...vasos];
            for (let i = 0; i < equipamentos.length; i++) {
                for (let j = i + 1; j < equipamentos.length; j++) {
                    const a = equipamentos[i].envelope, b = equipamentos[j].envelope;
                    const tolerancia = 1e-6;
                    if (a[0] < b[2] - tolerancia && a[2] > b[0] + tolerancia && a[1] < b[3] - tolerancia && a[3] > b[1] + tolerancia) {
                        colisoes.push([equipamentos[i], equipamentos[j]]);
                    }
                }
            }
            return colisoes;
        }

        function corModelo(modelo) {
            if (modelo.fabricante.includes('Atlas')) return '#38bdf8';
            if (modelo.fabricante.includes('Ingersoll')) return '#f59e0b';
            if (modelo.fabricante.includes('Gardner')) return '#34d399';
            if (modelo.fabricante.includes('Denair')) return '#dc2626';
            if (modelo.fabricante.includes('Kaishan')) return '#1d4ed8';
            if (modelo.fabricante.includes('Hanbell')) return '#22c55e';
            if (modelo.fabricante.includes('ELGi')) return '#f97316';
            if (modelo.fabricante.includes('Hitachi')) return '#64748b';
            if (modelo.fabricante.includes('CompAir')) return '#0ea5e9';
            if (modelo.fabricante.includes('Boge')) return '#84cc16';
            if (modelo.fabricante.includes('Schulz')) return '#eab308';
            return '#a78bfa';
        }

        function ajustarCor(hex, fator) {
            const valor = parseInt(hex.slice(1), 16);
            const r = Math.min(255, Math.round(((valor >> 16) & 255) * fator));
            const g = Math.min(255, Math.round(((valor >> 8) & 255) * fator));
            const b = Math.min(255, Math.round((valor & 255) * fator));
            return `rgb(${r},${g},${b})`;
        }

        function corCanvasFundo() {
            return getComputedStyle(document.documentElement).getPropertyValue('--canvas-bg').trim() || '#020617';
        }

        function corCanvasTexto() {
            return getComputedStyle(document.documentElement).getPropertyValue('--canvas-text').trim() || '#f8fafc';
        }

        function prepararCanvas(id) {
            const canvas = document.getElementById(id);
            const rect = canvas.getBoundingClientRect();
            canvas.width = Math.max(400, Math.round(rect.width));
            canvas.height = Math.max(420, Math.round(rect.height));
            return [canvas, canvas.getContext('2d')];
        }

        function passoAjusteLayout() {
            return parseFloat(document.getElementById('layout-passo').value) || 0.05;
        }

        function equipamentoSelecionadoLayout() {
            if (!layoutSelecao) return null;
            return layoutSelecao.tipo === 'vaso' ? layoutVasos[layoutSelecao.indice] : layoutUnidades[layoutSelecao.indice];
        }

        function selecionarEquipamentoLayout(tipo, indice) {
            const existe = tipo === 'vaso' ? layoutVasos[indice] : layoutUnidades[indice];
            if (!existe) return;
            layoutSelecao = { tipo, indice };
            desenharLayout();
        }

        function atualizarPainelSelecaoLayout() {
            const destino = document.getElementById('layout-selecao');
            const equipamento = equipamentoSelecionadoLayout();
            if (!equipamento) {
                destino.innerHTML = '<div class="bg-slate-900/60 border border-slate-700 rounded p-2.5 text-[11px] text-slate-400">Selecione uma máquina, secadora, filtro ou vaso na planta ou na tabela para ajustar X/Y com precisão.</div>';
                return;
            }
            const unidade = layoutSelecao.tipo === 'unidade';
            const tag = unidade ? `U${String(equipamento.indice + 1).padStart(2, '0')} · ${equipamento.modelo.modelo}` : `${equipamento.id} · ${equipamento.nome}`;
            destino.innerHTML = `
                <div class="bg-slate-900/70 border border-cyan-800 rounded p-3 space-y-2">
                    <div class="text-xs text-cyan-200 font-bold">Selecionado: ${tag}</div>
                    <div class="flex flex-wrap items-end gap-2 text-[11px] text-slate-300">
                        <label>X [m]<input type="number" min="0" step="${passoAjusteLayout()}" value="${equipamento.x.toFixed(3)}" onchange="atualizarCoordenadaSelecionada('x', this.value)" class="ml-1 w-24 bg-slate-950 border border-slate-700 rounded p-1.5 text-slate-200"></label>
                        <label>Y [m]<input type="number" min="0" step="${passoAjusteLayout()}" value="${equipamento.y.toFixed(3)}" onchange="atualizarCoordenadaSelecionada('y', this.value)" class="ml-1 w-24 bg-slate-950 border border-slate-700 rounded p-1.5 text-slate-200"></label>
                        ${unidade ? `<label>Rotação<select onchange="atualizarCoordenadaSelecionada('rotacao', this.value)" class="ml-1 bg-slate-950 border border-slate-700 rounded p-1.5 text-slate-200">${[0, 90, 180, 270].map(angulo => `<option value="${angulo}" ${equipamento.rotacao === angulo ? 'selected' : ''}>${angulo}°</option>`).join('')}</select></label>` : ''}
                        <div class="flex items-center gap-1" aria-label="Mover selecionado">
                            <button title="Mover para a esquerda" onclick="moverSelecaoLayout(-1, 0)" class="bg-slate-700 hover:bg-slate-600 px-2 py-1.5 rounded">←</button>
                            <button title="Mover para cima" onclick="moverSelecaoLayout(0, 1)" class="bg-slate-700 hover:bg-slate-600 px-2 py-1.5 rounded">↑</button>
                            <button title="Mover para baixo" onclick="moverSelecaoLayout(0, -1)" class="bg-slate-700 hover:bg-slate-600 px-2 py-1.5 rounded">↓</button>
                            <button title="Mover para a direita" onclick="moverSelecaoLayout(1, 0)" class="bg-slate-700 hover:bg-slate-600 px-2 py-1.5 rounded">→</button>
                        </div>
                    </div>
                </div>`;
        }

        function atualizarCoordenadaSelecionada(campo, valor) {
            const equipamento = equipamentoSelecionadoLayout();
            const numero = Number(valor);
            if (!equipamento || !Number.isFinite(numero) || (campo !== 'rotacao' && numero < 0) || (campo === 'rotacao' && ![0, 90, 180, 270].includes(numero))) {
                document.getElementById('layout-render-status').innerHTML = '<div class="bg-red-950/60 border border-red-700 text-red-300 rounded p-2">Coordenada ou rotação inválida. X/Y devem ser não negativos e a rotação deve ser múltipla de 90°.</div>';
                desenharLayout();
                return;
            }
            equipamento[campo] = numero;
            document.getElementById('layout-render-status').innerHTML = '';
            desenharLayout();
        }

        function moverSelecaoLayout(direcaoX, direcaoY, multiplicador = 1) {
            const equipamento = equipamentoSelecionadoLayout();
            if (!equipamento) return;
            const passo = passoAjusteLayout() * multiplicador;
            equipamento.x = Math.max(0, Math.round((equipamento.x + direcaoX * passo) * 1e6) / 1e6);
            equipamento.y = Math.max(0, Math.round((equipamento.y + direcaoY * passo) * 1e6) / 1e6);
            desenharLayout();
        }

        function desenharLayout() {
            desenharPlanta();
            desenhar3d();
            const limites = limitesLayoutAtual();
            const colisoes = colisoesLayout();
            document.getElementById('layout-area').innerHTML = `
                <h4 class="font-bold text-slate-200 mb-2">Ocupação preliminar</h4>
                <div>Compressores: <b>${layoutUnidades.length}</b> · Vasos/torres: <b>${layoutVasos.length}</b></div>
                <div>Envelope do layout: <b>${limites.largura.toFixed(2)} × ${limites.altura.toFixed(2)} m</b></div>
                <div>Área com afastamentos: <b>${(limites.largura * limites.altura).toFixed(2)} m²</b></div>
                <div>Base das máquinas: <b>${limites.baseMaquinas.toFixed(2)} m²</b></div>
                <div>Base projetada dos vasos: <b>${limites.baseVasos.toFixed(2)} m²</b></div>
                <div class="${colisoes.length ? 'text-red-400' : 'text-emerald-400'} mt-2">${colisoes.length ? `${colisoes.length} colisão(ões) ou afastamento(s) insuficiente(s)` : 'Sem colisões entre os envelopes com afastamento'}</div>
            `;
            document.getElementById('layout-alertas').innerHTML = colisoes.map(([a, b]) =>
                `<div class="bg-red-950/60 border border-red-700 text-red-300 rounded p-2">Colisão ou afastamento insuficiente entre ${a.nome} e ${b.nome}.</div>`
            ).join('');
            document.getElementById('layout-dimensoes').innerHTML = layoutUnidades.map((unidade, indice) => `
                <tr>
                    <td class="py-2 font-bold text-cyan-300"><button onclick="selecionarEquipamentoLayout('unidade', ${indice})" class="underline">U${String(unidade.indice + 1).padStart(2, '0')}</button></td>
                    <td>${unidade.modelo.fabricante}<br><span class="text-slate-400">${unidade.modelo.modelo}</span></td>
                    <td>${unidade.comprimento.toFixed(3)} × ${unidade.largura.toFixed(3)} × ${unidade.altura.toFixed(3)}</td>
                    <td>${unidade.modelo.massa_kg ?? '—'}</td>
                    <td>${unidade.modelo.potencia_nominal_kw ?? '—'}</td>
                    <td><a class="text-blue-400 underline" target="_blank" rel="noopener" href="${unidade.modelo.fonte_dimensoes_url || unidade.modelo.fonte_url}">dimensões</a></td>
                </tr>
            `).join('');
            document.getElementById('layout-vasos-dimensoes').innerHTML = layoutVasos.map((vaso, indice) => {
                const retangular = vaso.comprimento_m !== null && vaso.comprimento_m !== undefined || vaso.largura_m !== null && vaso.largura_m !== undefined;
                const campos = retangular ? ['comprimento_m', 'largura_m', 'altura_m', 'volume_m3'] : ['diametro_m', null, 'altura_m', 'volume_m3'];
                return `
                <tr>
                    <td class="py-2 font-bold text-violet-300"><button onclick="selecionarEquipamentoLayout('vaso', ${indice})" class="underline">${vaso.id}</button></td>
                    <td>${vaso.nome}<br><span class="text-slate-400">${vaso.tipo}</span></td>
                    ${campos.map(campo => campo === null ? '<td class="text-slate-600">—</td>' : `
                        <td><input type="number" min="0.01" step="0.05" value="${vaso[campo] ?? ''}" ${campo === 'volume_m3' && vaso[campo] === null ? 'placeholder="—" readonly' : ''} ${campo === 'volume_m3' && vaso.tipo === 'vaso_pulmao' ? 'readonly title="Edite o volume no painel Vasos pulmão da aba Frota"' : ''} onchange="atualizarDimensaoVaso(${indice}, '${campo}', this.value)" class="w-20 bg-slate-900 border border-slate-700 rounded p-1.5 text-slate-200 ${campo === 'volume_m3' ? 'opacity-70' : ''}"></td>
                    `).join('')}
                    <td><input type="number" min="0" step="${passoAjusteLayout()}" value="${vaso.x.toFixed(3)}" onchange="atualizarPosicaoVaso(${indice}, 'x', this.value)" class="w-20 bg-slate-900 border border-slate-700 rounded p-1.5 text-slate-200"></td>
                    <td><input type="number" min="0" step="${passoAjusteLayout()}" value="${vaso.y.toFixed(3)}" onchange="atualizarPosicaoVaso(${indice}, 'y', this.value)" class="w-20 bg-slate-900 border border-slate-700 rounded p-1.5 text-slate-200"></td>
                </tr>`;
            }).join('');
            atualizarPainelSelecaoLayout();
            atualizarVisualizacaoRealista();
        }

        function atualizarDimensaoVaso(indice, campo, valor) {
            const vaso = layoutVasos[indice];
            if (!vaso) return;
            if (campo === 'volume_m3' && valor.trim() === '') {
                vaso[campo] = null;
            } else {
                const numero = Number(valor);
                if (!Number.isFinite(numero) || numero <= 0) {
                    desenharLayout();
                    document.getElementById('layout-alertas').innerHTML = '<div class="bg-red-950/60 border border-red-700 text-red-300 rounded p-2">Dimensões e volumes devem ser números positivos.</div>';
                    return;
                }
                vaso[campo] = numero;
            }
            desenharLayout();
        }

        function atualizarPosicaoVaso(indice, campo, valor) {
            if (!layoutVasos[indice]) return;
            layoutSelecao = { tipo: 'vaso', indice };
            atualizarCoordenadaSelecionada(campo, valor);
        }

        function conexoesArLayout(yAr, yArSeco) {
            const torres = layoutVasos.filter(vaso => ['torre_psa', 'secadora_tambor', 'secadora_refrigeracao'].includes(vaso.tipo));
            const receptores = layoutVasos.filter(vaso => vaso.tipo === 'vaso_pulmao');
            const secadoraComum = torres.some(vaso => vaso.trem === null || vaso.trem === undefined);
            const vasoComum = receptores.some(vaso => vaso.trem === null || vaso.trem === undefined);
            const conexoes = [];
            const centroVaso = vaso => ({ x: vaso.x + dimensoesVasoLayout(vaso).comprimento / 2, y: vaso.y });
            layoutUnidades.forEach(unidade => {
                const dim = dimensoesUnidade(unidade);
                const origem = { x: unidade.x + dim.comprimento / 2, y: unidade.y };
                const dedicadas = torres.filter(vaso => vaso.trem === unidade.indice + 1);
                if (dedicadas.length === 0) {
                    conexoes.push({ origem, destino: { x: origem.x, y: yAr }, tipo: 'umido' });
                } else {
                    dedicadas.forEach(torre => conexoes.push({ origem, destino: centroVaso(torre), tipo: 'umido' }));
                }
            });
            torres.forEach(torre => {
                const origem = centroVaso(torre);
                if (torre.trem === null || torre.trem === undefined) {
                    conexoes.push({ origem, destino: { x: origem.x, y: yAr }, tipo: 'umido' });
                    conexoes.push({ origem, destino: { x: origem.x, y: yArSeco }, tipo: 'seco' });
                } else {
                    const receptor = receptores.find(vaso => vaso.trem === torre.trem);
                    conexoes.push({
                        origem,
                        destino: receptor ? centroVaso(receptor) : { x: origem.x, y: yArSeco },
                        tipo: 'seco'
                    });
                }
            });
            receptores.forEach(vaso => {
                const dedicada = torres.some(torre => torre.trem !== null && torre.trem === vaso.trem);
                if (!dedicada) conexoes.push({ origem: centroVaso(vaso), destino: { x: centroVaso(vaso).x, y: yArSeco }, tipo: 'seco' });
            });
            layoutVasos.filter(vaso => vaso.tipo === 'filtro_pre').forEach(filtro => {
                conexoes.push({ origem: centroVaso(filtro), destino: { x: centroVaso(filtro).x, y: yAr }, tipo: 'umido' });
            });
            layoutVasos.filter(vaso => ['filtro_pos', 'filtro_carvao'].includes(vaso.tipo)).forEach(filtro => {
                conexoes.push({ origem: centroVaso(filtro), destino: { x: centroVaso(filtro).x, y: yArSeco }, tipo: 'seco' });
            });
            return { conexoes, secadoraComum, headerSeco: secadoraComum || vasoComum };
        }

        function desenharUtilidadesPlanta(ctx, ox, oy, escala, largura, corredor) {
            const px = x => ox + x * escala;
            const py = y => oy - y * escala;
            const linha = (x0, y0, x1, y1, cor, tracejada = false, espessura = 2) => {
                ctx.strokeStyle = cor;
                ctx.lineWidth = espessura;
                ctx.setLineDash(tracejada ? [7, 5] : []);
                ctx.beginPath();
                ctx.moveTo(px(x0), py(y0));
                ctx.lineTo(px(x1), py(y1));
                ctx.stroke();
                ctx.setLineDash([]);
            };
            const yAr = -corredor / 2;
            const yAguaEntrada = yAr - 0.35;
            const yAguaRetorno = yAr - 0.70;
            const yArSeco = yAr - 1.05;
            const ar = conexoesArLayout(yAr, yArSeco);
            if (ar.secadoraComum) linha(0, yAr, largura, yAr, '#22d3ee', false, 3);
            linha(0, yAguaEntrada, largura, yAguaEntrada, '#38bdf8');
            linha(0, yAguaRetorno, largura, yAguaRetorno, '#2563eb', true);
            if (ar.headerSeco) linha(0, yArSeco, largura, yArSeco, '#67e8f9', true, 2);
            ar.conexoes.forEach(conexao => linha(
                conexao.origem.x,
                conexao.origem.y,
                conexao.destino.x,
                conexao.destino.y,
                conexao.tipo === 'seco' ? '#67e8f9' : '#22d3ee',
                conexao.tipo === 'seco',
                1.4
            ));
            layoutUnidades.forEach(unidade => {
                const dim = dimensoesUnidade(unidade);
                const cx = unidade.x + dim.comprimento / 2;
                linha(cx - 0.10, unidade.y, cx - 0.10, yAguaEntrada, '#38bdf8', false, 1.2);
                linha(cx + 0.10, unidade.y, cx + 0.10, yAguaRetorno, '#2563eb', true, 1.2);
                const x0 = unidade.x + 0.12 * dim.comprimento;
                const x1 = unidade.x + 0.42 * dim.comprimento;
                const y0 = unidade.y + 0.15 * dim.largura;
                const y1 = unidade.y + 0.55 * dim.largura;
                linha(x0, y0, x1, y0, '#f59e0b', false, 1.5);
                linha(x1, y0, x1, y1, '#f59e0b', false, 1.5);
                linha(x1, y1, x0, y1, '#f59e0b', false, 1.5);
                linha(x0, y1, x0, y0, '#f59e0b', false, 1.5);
                ctx.fillStyle = '#fbbf24';
                ctx.font = 'bold 8px sans-serif';
                ctx.fillText('ÓLEO', px(x0), py(y1) - 3);
            });
            ctx.font = 'bold 10px sans-serif';
            if (ar.secadoraComum) {
                ctx.fillStyle = '#67e8f9';
                ctx.fillText('AR ÚMIDO — COLETOR COMUM', px(0.05), py(yAr) + 15);
            }
            ctx.fillStyle = '#7dd3fc';
            ctx.fillText('ÁGUA — ALIMENTAÇÃO', px(0.05), py(yAguaEntrada) + 14);
            ctx.fillStyle = '#60a5fa';
            ctx.fillText('ÁGUA — RETORNO', px(0.05), py(yAguaRetorno) + 14);
            if (ar.headerSeco) {
                ctx.fillStyle = '#a5f3fc';
                ctx.fillText('AR SECO — COLETOR COMUM', px(0.05), py(yArSeco) + 14);
            }
        }

        function desenharPlanta() {
            const [canvas, ctx] = prepararCanvas('layout-planta');
            const w = canvas.width, h = canvas.height;
            const limites = limitesLayoutAtual();
            const afastamento = parseFloat(document.getElementById('layout-afastamento').value) || 0;
            const corredor = parseFloat(document.getElementById('layout-corredor').value) || 0;
            const margemUtilidades = corredor + 1.25;
            const escala = Math.min((w - 70) / limites.largura, (h - 70) / (limites.altura + margemUtilidades));
            const ox = 35, oy = h - 35 - margemUtilidades * escala;
            layoutPlantaTransform = { escala, ox, oy };
            ctx.clearRect(0, 0, w, h);
            ctx.fillStyle = corCanvasFundo();
            ctx.fillRect(0, 0, w, h);
            ctx.strokeStyle = '#1e293b';
            ctx.lineWidth = 0.6;
            for (let x = 0; x <= limites.largura; x += 1) {
                ctx.beginPath(); ctx.moveTo(ox + x * escala, 20); ctx.lineTo(ox + x * escala, oy); ctx.stroke();
            }
            for (let y = 0; y <= limites.altura; y += 1) {
                ctx.beginPath(); ctx.moveTo(ox, oy - y * escala); ctx.lineTo(w - 20, oy - y * escala); ctx.stroke();
            }
            desenharUtilidadesPlanta(ctx, ox, oy, escala, limites.largura, corredor);
            const colisoes = colisoesLayout();
            const emColisao = new Set(colisoes.flat().map(equipamento => equipamento.chave));
            layoutUnidades.forEach((unidade, indice) => {
                const selecionado = layoutSelecao?.tipo === 'unidade' && layoutSelecao.indice === indice;
                const dim = dimensoesUnidade(unidade);
                const x = ox + unidade.x * escala;
                const y = oy - (unidade.y + dim.largura) * escala;
                const largura = dim.comprimento * escala;
                const altura = dim.largura * escala;
                if (afastamento > 0) {
                    ctx.strokeStyle = emColisao.has(`U${unidade.indice}`) ? '#ef4444' : '#64748b';
                    ctx.setLineDash([5, 4]);
                    ctx.strokeRect(x - afastamento * escala, y - afastamento * escala,
                        largura + 2 * afastamento * escala, altura + 2 * afastamento * escala);
                    ctx.setLineDash([]);
                }
                ctx.fillStyle = ajustarCor(corModelo(unidade.modelo), 0.55);
                ctx.strokeStyle = emColisao.has(`U${unidade.indice}`) ? '#ef4444' : selecionado ? '#f8fafc' : corModelo(unidade.modelo);
                ctx.lineWidth = selecionado ? 3 : 1.5;
                ctx.fillRect(x, y, largura, altura);
                ctx.strokeRect(x, y, largura, altura);
                ctx.fillStyle = '#f8fafc';
                ctx.font = 'bold 11px sans-serif';
                ctx.fillText(`U${String(unidade.indice + 1).padStart(2, '0')}`, x + 5, y + 16);
                ctx.font = '9px sans-serif';
                ctx.fillText(unidade.modelo.modelo, x + 5, y + 30);
                ctx.fillText(`${dim.comprimento.toFixed(2)} × ${dim.largura.toFixed(2)} m`, x + 5, y + altura - 7);
            });
            layoutVasos.forEach((vaso, indice) => {
                const dim = dimensoesVasoLayout(vaso);
                const selecionado = layoutSelecao?.tipo === 'vaso' && layoutSelecao.indice === indice;
                const emConflito = emColisao.has(`V${indice}`);
                const cor = vaso.tipo.startsWith('filtro_') ? '#34d399' : vaso.tipo.startsWith('secadora_') ? '#22d3ee' : '#a78bfa';
                const cx = ox + (vaso.x + dim.comprimento / 2) * escala;
                const cy = oy - (vaso.y + dim.largura / 2) * escala;
                if (dim.retangular) {
                    const x = ox + vaso.x * escala;
                    const y = oy - (vaso.y + dim.largura) * escala;
                    const largura = dim.comprimento * escala;
                    const altura = dim.largura * escala;
                    if (afastamento > 0) {
                        ctx.strokeStyle = emConflito ? '#ef4444' : '#64748b';
                        ctx.setLineDash([5, 4]);
                        ctx.strokeRect(x - afastamento * escala, y - afastamento * escala, largura + 2 * afastamento * escala, altura + 2 * afastamento * escala);
                        ctx.setLineDash([]);
                    }
                    ctx.fillStyle = vaso.tipo.startsWith('filtro_') ? 'rgba(16, 185, 129, 0.42)' : 'rgba(8, 145, 178, 0.48)';
                    ctx.strokeStyle = emConflito ? '#ef4444' : selecionado ? '#f8fafc' : cor;
                    ctx.lineWidth = selecionado ? 3 : 2;
                    ctx.fillRect(x, y, Math.max(5, largura), Math.max(5, altura));
                    ctx.strokeRect(x, y, Math.max(5, largura), Math.max(5, altura));
                } else {
                    const raio = vaso.diametro_m * escala / 2;
                    if (afastamento > 0) {
                        ctx.strokeStyle = emConflito ? '#ef4444' : '#64748b';
                        ctx.setLineDash([5, 4]);
                        ctx.beginPath();
                        ctx.arc(cx, cy, raio + afastamento * escala, 0, 2 * Math.PI);
                        ctx.stroke();
                        ctx.setLineDash([]);
                    }
                    ctx.fillStyle = 'rgba(139, 92, 246, 0.48)';
                    ctx.strokeStyle = emConflito ? '#ef4444' : selecionado ? '#f8fafc' : cor;
                    ctx.lineWidth = selecionado ? 3 : 2;
                    ctx.beginPath();
                    ctx.arc(cx, cy, Math.max(4, raio), 0, 2 * Math.PI);
                    ctx.fill();
                    ctx.stroke();
                }
                ctx.fillStyle = '#f8fafc';
                ctx.textAlign = 'center';
                ctx.font = 'bold 10px sans-serif';
                ctx.fillText(vaso.id, cx, cy + 3);
                if (dim.comprimento >= 0.60) {
                    ctx.font = '9px sans-serif';
                    const cota = dim.retangular ? `${dim.comprimento.toFixed(2)} × ${dim.largura.toFixed(2)} × H${vaso.altura_m.toFixed(2)} m` : `Ø${vaso.diametro_m.toFixed(2)} × H${vaso.altura_m.toFixed(2)} m`;
                    ctx.fillText(cota, cx, cy - Math.max(8, dim.largura * escala / 2) - 7);
                }
                ctx.textAlign = 'left';
            });
        }

        function projeto3d(x, y, z, centro, escala, w, h) {
            const cos = Math.cos(layoutYaw), sin = Math.sin(layoutYaw);
            const xr = (x - centro.x) * cos - (y - centro.y) * sin;
            const yr = (x - centro.x) * sin + (y - centro.y) * cos;
            return [w / 2 + xr * escala, h * 0.72 + yr * escala * 0.48 - z * escala, yr];
        }

        function desenharUtilidades3d(ctx, centro, escala, w, h, limites, corredor) {
            const linha = (p0, p1, cor, tracejada = false, espessura = 1.5) => {
                const a = projeto3d(p0[0], p0[1], p0[2], centro, escala, w, h);
                const b = projeto3d(p1[0], p1[1], p1[2], centro, escala, w, h);
                ctx.strokeStyle = cor;
                ctx.lineWidth = espessura;
                ctx.setLineDash(tracejada ? [6, 4] : []);
                ctx.beginPath();
                ctx.moveTo(a[0], a[1]);
                ctx.lineTo(b[0], b[1]);
                ctx.stroke();
                ctx.setLineDash([]);
            };
            const yAr = -corredor / 2;
            const yAguaEntrada = yAr - 0.35;
            const yAguaRetorno = yAr - 0.70;
            const yArSeco = yAr - 1.05;
            const ar = conexoesArLayout(yAr, yArSeco);
            if (ar.secadoraComum) linha([0, yAr, 0.04], [limites.largura, yAr, 0.04], '#22d3ee', false, 2.5);
            linha([0, yAguaEntrada, 0.04], [limites.largura, yAguaEntrada, 0.04], '#38bdf8');
            linha([0, yAguaRetorno, 0.04], [limites.largura, yAguaRetorno, 0.04], '#2563eb', true);
            if (ar.headerSeco) linha([0, yArSeco, 0.04], [limites.largura, yArSeco, 0.04], '#67e8f9', true, 2);
            ar.conexoes.forEach(conexao => linha(
                [conexao.origem.x, conexao.origem.y, 0.05],
                [conexao.destino.x, conexao.destino.y, 0.05],
                conexao.tipo === 'seco' ? '#67e8f9' : '#22d3ee',
                conexao.tipo === 'seco'
            ));
            layoutUnidades.forEach(unidade => {
                const dim = dimensoesUnidade(unidade);
                const cx = unidade.x + dim.comprimento / 2;
                linha([cx - 0.10, unidade.y, 0.05], [cx - 0.10, yAguaEntrada, 0.05], '#38bdf8');
                linha([cx + 0.10, unidade.y, 0.05], [cx + 0.10, yAguaRetorno, 0.05], '#2563eb', true);
                const x0 = unidade.x + 0.12 * dim.comprimento;
                const x1 = unidade.x + 0.42 * dim.comprimento;
                const y0 = unidade.y + 0.15 * dim.largura;
                const y1 = unidade.y + 0.55 * dim.largura;
                const z = unidade.altura + 0.03;
                linha([x0, y0, z], [x1, y0, z], '#f59e0b');
                linha([x1, y0, z], [x1, y1, z], '#f59e0b');
                linha([x1, y1, z], [x0, y1, z], '#f59e0b');
                linha([x0, y1, z], [x0, y0, z], '#f59e0b');
            });
        }

        function estiloCompressor(modelo) {
            if (modelo.fabricante.includes('Atlas')) return { corpo: '#8b9aa3', detalhe: '#2c6f88' };
            if (modelo.fabricante.includes('Kaeser')) return { corpo: '#a3a59f', detalhe: '#b89a24' };
            if (modelo.fabricante.includes('Ingersoll')) return { corpo: '#8b9296', detalhe: '#c06d2d' };
            if (modelo.fabricante.includes('Gardner')) return { corpo: '#7e968a', detalhe: '#287054' };
            return { corpo: corModelo(modelo), detalhe: ajustarCor(corModelo(modelo), 0.65) };
        }

        function pontoFace(pontos, u, v) {
            const baixo = [pontos[0][0] + (pontos[1][0] - pontos[0][0]) * u, pontos[0][1] + (pontos[1][1] - pontos[0][1]) * u];
            const alto = [pontos[3][0] + (pontos[2][0] - pontos[3][0]) * u, pontos[3][1] + (pontos[2][1] - pontos[3][1]) * u];
            return [baixo[0] + (alto[0] - baixo[0]) * v, baixo[1] + (alto[1] - baixo[1]) * v];
        }

        function poligonoFace(ctx, pontos, coordenadas) {
            ctx.beginPath();
            coordenadas.forEach(([u, v], indice) => {
                const ponto = pontoFace(pontos, u, v);
                if (indice === 0) ctx.moveTo(ponto[0], ponto[1]);
                else ctx.lineTo(ponto[0], ponto[1]);
            });
            ctx.closePath();
        }

        function desenharDetalheFace(ctx, pontos, estilo, tipo, indiceFace) {
            if (tipo === 'base') return;
            ctx.save();
            poligonoFace(ctx, pontos, [[0, 0], [1, 0], [1, 1], [0, 1]]);
            ctx.clip();
            ctx.strokeStyle = ajustarCor(estilo.corpo, 0.58);
            ctx.lineWidth = 0.75;
            [0.34, 0.67].forEach(u => {
                poligonoFace(ctx, pontos, [[u, 0.06], [u, 0.94]]);
                ctx.stroke();
            });
            poligonoFace(ctx, pontos, [[0.04, 0.10], [0.96, 0.10]]);
            ctx.stroke();
            if (indiceFace % 2 === 0) {
                ctx.fillStyle = ajustarCor(estilo.corpo, 0.52);
                poligonoFace(ctx, pontos, [[0.10, 0.48], [0.46, 0.48], [0.46, 0.84], [0.10, 0.84]]);
                ctx.fill();
                ctx.strokeStyle = ajustarCor(estilo.corpo, 1.20);
                ctx.lineWidth = 0.65;
                for (let v = 0.51; v <= 0.82; v += 0.035) {
                    poligonoFace(ctx, pontos, [[0.12, v], [0.44, v]]);
                    ctx.stroke();
                }
            } else if (tipo === 'secadora_tambor') {
                ctx.fillStyle = ajustarCor(estilo.corpo, 0.72);
                ctx.strokeStyle = estilo.detalhe;
                ctx.lineWidth = 1.4;
                poligonoFace(ctx, pontos, Array.from({ length: 25 }, (_, i) => {
                    const a = 2 * Math.PI * i / 24;
                    return [0.52 + 0.25 * Math.cos(a), 0.53 + 0.30 * Math.sin(a)];
                }));
                ctx.fill();
                ctx.stroke();
            } else {
                ctx.fillStyle = '#26343a';
                poligonoFace(ctx, pontos, [[0.62, 0.50], [0.86, 0.50], [0.86, 0.76], [0.62, 0.76]]);
                ctx.fill();
                ctx.fillStyle = '#6fa5aa';
                poligonoFace(ctx, pontos, [[0.65, 0.61], [0.83, 0.61], [0.83, 0.71], [0.65, 0.71]]);
                ctx.fill();
                ctx.fillStyle = '#b9c6c9';
                [0.68, 0.75, 0.82].forEach(u => {
                    poligonoFace(ctx, pontos, [[u - 0.012, 0.54], [u + 0.012, 0.54], [u + 0.012, 0.57], [u - 0.012, 0.57]]);
                    ctx.fill();
                });
            }
            ctx.fillStyle = estilo.detalhe;
            poligonoFace(ctx, pontos, [[0.10, 0.87], [0.34, 0.87], [0.34, 0.93], [0.10, 0.93]]);
            ctx.fill();
            ctx.restore();
        }

        function desenharBloco3d(ctx, x, y, comprimento, largura, altura, cor, etiqueta, centro, escala, w, h, opcoes = {}) {
            const rotacao = opcoes.rotacao || 0;
            const z0 = opcoes.z0 || 0;
            const z1 = opcoes.z1 ?? altura;
            const tipo = opcoes.tipo || 'compressor';
            const estilo = { corpo: cor, detalhe: opcoes.detalhe || ajustarCor(cor, 0.62) };
            const mapear = (u, v, z) => {
                let px, py;
                if (rotacao === 90) { px = x + v * largura; py = y + (1 - u) * comprimento; }
                else if (rotacao === 180) { px = x + (1 - u) * comprimento; py = y + (1 - v) * largura; }
                else if (rotacao === 270) { px = x + (1 - v) * largura; py = y + u * comprimento; }
                else { px = x + u * comprimento; py = y + v * largura; }
                return projeto3d(px, py, z, centro, escala, w, h);
            };
            const pontos = [
                mapear(0, 0, z0), mapear(1, 0, z0), mapear(1, 1, z0), mapear(0, 1, z0),
                mapear(0, 0, z1), mapear(1, 0, z1), mapear(1, 1, z1), mapear(0, 1, z1)
            ];
            const faces = [
                { ids: [0, 1, 5, 4], cor: ajustarCor(cor, 0.64), indice: 0, vertical: true },
                { ids: [1, 2, 6, 5], cor: ajustarCor(cor, 0.76), indice: 1, vertical: true },
                { ids: [2, 3, 7, 6], cor: ajustarCor(cor, 0.86), indice: 2, vertical: true },
                { ids: [3, 0, 4, 7], cor: ajustarCor(cor, 0.70), indice: 3, vertical: true },
                { ids: [4, 5, 6, 7], cor: ajustarCor(cor, 1.08), indice: 4, vertical: false }
            ];
            const verticais = faces.filter(face => face.vertical).sort((a, b) => {
                const da = a.ids.reduce((s, id) => s + pontos[id][2], 0) / a.ids.length;
                const db = b.ids.reduce((s, id) => s + pontos[id][2], 0) / b.ids.length;
                return da - db;
            });
            verticais.forEach((face, indice) => { face.detalhar = indice >= 2; });
            faces.sort((a, b) => {
                const da = a.ids.reduce((s, id) => s + pontos[id][2], 0) / a.ids.length;
                const db = b.ids.reduce((s, id) => s + pontos[id][2], 0) / b.ids.length;
                return da - db || a.indice - b.indice;
            });
            faces.forEach(face => {
                const projetados = face.ids.map(id => pontos[id]);
                ctx.beginPath();
                projetados.forEach((ponto, indice) => indice === 0 ? ctx.moveTo(ponto[0], ponto[1]) : ctx.lineTo(ponto[0], ponto[1]));
                ctx.closePath();
                ctx.fillStyle = face.cor;
                ctx.fill();
                ctx.strokeStyle = ajustarCor(cor, 0.48);
                ctx.lineWidth = 0.8;
                ctx.stroke();
                if (face.detalhar) desenharDetalheFace(ctx, projetados, estilo, tipo, face.indice);
                if (!face.vertical && tipo !== 'base') {
                    ctx.strokeStyle = ajustarCor(cor, 0.72);
                    ctx.lineWidth = 0.8;
                    poligonoFace(ctx, projetados, [[0.06, 0.08], [0.94, 0.08], [0.94, 0.92], [0.06, 0.92]]);
                    ctx.stroke();
                    if (tipo === 'secadora_refrigeracao') {
                        [0.30, 0.70].forEach(centroFan => {
                            ctx.fillStyle = ajustarCor(cor, 0.62);
                            ctx.strokeStyle = estilo.detalhe;
                            poligonoFace(ctx, projetados, Array.from({ length: 25 }, (_, i) => {
                                const a = 2 * Math.PI * i / 24;
                                return [centroFan + 0.13 * Math.cos(a), 0.50 + 0.28 * Math.sin(a)];
                            }));
                            ctx.fill();
                            ctx.stroke();
                        });
                    }
                }
            });
            if (etiqueta) {
                const topo = mapear(0.5, 0.5, altura + 0.08);
                ctx.font = `bold ${Math.max(8, Math.min(12, escala * 0.12))}px sans-serif`;
                ctx.textAlign = 'center';
                ctx.lineWidth = 3;
                ctx.strokeStyle = corCanvasFundo();
                ctx.strokeText(etiqueta, topo[0], topo[1]);
                ctx.fillStyle = corCanvasTexto();
                ctx.fillText(etiqueta, topo[0], topo[1]);
                ctx.textAlign = 'left';
            }
        }

        function desenharVasoIndustrial3d(ctx, vaso, dim, centro, escala, w, h) {
            const filtro = vaso.tipo.startsWith('filtro_');
            const cx = vaso.x + dim.comprimento / 2;
            const cy = vaso.y + dim.largura / 2;
            const raio = filtro ? Math.min(dim.comprimento, dim.largura) * 0.42 : vaso.diametro_m / 2;
            const altura = vaso.altura_m;
            const cor = filtro ? '#82928f' : vaso.tipo === 'torre_psa' ? '#9daeb5' : '#8199a6';
            const cabeca = Math.min(raio * 0.55, altura * 0.10);
            const apoio = filtro ? 0 : Math.min(altura * 0.10, 0.22);
            const aneis = filtro
                ? [{ z: altura * 0.03, r: 0.72 }, { z: altura * 0.09, r: 1 }, { z: altura * 0.73, r: 1 }]
                : [
                    { z: apoio, r: 0.38 }, { z: apoio + cabeca * 0.55, r: 0.84 },
                    { z: apoio + cabeca, r: 1 }, { z: altura - cabeca, r: 1 },
                    { z: altura - cabeca * 0.42, r: 0.82 }, { z: altura - cabeca * 0.08, r: 0.20 }
                ];
            if (!filtro) {
                for (let i = 0; i < 4; i++) {
                    const a = Math.PI / 4 + i * Math.PI / 2;
                    const lado = Math.max(0.035, raio * 0.16);
                    const x = cx + Math.cos(a) * raio * 0.62 - lado / 2;
                    const y = cy + Math.sin(a) * raio * 0.62 - lado / 2;
                    desenharBloco3d(ctx, x, y, lado, lado, apoio + cabeca * 0.65, '#3e4a50', '', centro, escala, w, h, { z0: 0, z1: apoio + cabeca * 0.65, tipo: 'base' });
                }
            }
            const segmentos = 24;
            const pontos = aneis.map(anel => Array.from({ length: segmentos }, (_, i) => {
                const a = 2 * Math.PI * i / segmentos;
                return projeto3d(cx + raio * anel.r * Math.cos(a), cy + raio * anel.r * Math.sin(a), anel.z, centro, escala, w, h);
            }));
            const faces = [];
            for (let nivel = 0; nivel < aneis.length - 1; nivel++) {
                for (let i = 0; i < segmentos; i++) {
                    const j = (i + 1) % segmentos;
                    const ids = [i, j, segmentos + j, segmentos + i];
                    const projetados = [pontos[nivel][i], pontos[nivel][j], pontos[nivel + 1][j], pontos[nivel + 1][i]];
                    const profundidade = projetados.reduce((s, p) => s + p[2], 0) / 4;
                    const luz = 0.64 + 0.30 * (0.5 + 0.5 * Math.cos(2 * Math.PI * (i + 0.5) / segmentos - layoutYaw));
                    faces.push({ projetados, profundidade, cor: ajustarCor(cor, luz), chave: `${nivel}-${i}` });
                }
            }
            faces.sort((a, b) => a.profundidade - b.profundidade || a.chave.localeCompare(b.chave));
            faces.forEach(face => {
                ctx.beginPath();
                face.projetados.forEach((ponto, indice) => indice === 0 ? ctx.moveTo(ponto[0], ponto[1]) : ctx.lineTo(ponto[0], ponto[1]));
                ctx.closePath();
                ctx.fillStyle = face.cor;
                ctx.fill();
                ctx.strokeStyle = ajustarCor(cor, 0.62);
                ctx.lineWidth = 0.35;
                ctx.stroke();
            });
            const topo = pontos[pontos.length - 1];
            ctx.beginPath();
            topo.forEach((ponto, indice) => indice === 0 ? ctx.moveTo(ponto[0], ponto[1]) : ctx.lineTo(ponto[0], ponto[1]));
            ctx.closePath();
            ctx.fillStyle = ajustarCor(cor, 1.08);
            ctx.fill();
            ctx.strokeStyle = ajustarCor(cor, 0.65);
            ctx.stroke();
            if (!filtro) {
                const bocal0 = projeto3d(cx, cy, altura - cabeca * 0.08, centro, escala, w, h);
                const bocal1 = projeto3d(cx, cy, altura, centro, escala, w, h);
                ctx.strokeStyle = '#55666e';
                ctx.lineWidth = Math.max(1.5, raio * escala * 0.10);
                ctx.beginPath(); ctx.moveTo(bocal0[0], bocal0[1]); ctx.lineTo(bocal1[0], bocal1[1]); ctx.stroke();
            }
            if (vaso.id) {
                const etiqueta = projeto3d(cx, cy, altura + 0.10, centro, escala, w, h);
                ctx.font = `bold ${Math.max(8, Math.min(11, escala * 0.11))}px sans-serif`;
                ctx.textAlign = 'center';
                ctx.lineWidth = 3;
                ctx.strokeStyle = corCanvasFundo();
                ctx.strokeText(vaso.id, etiqueta[0], etiqueta[1]);
                ctx.fillStyle = corCanvasTexto();
                ctx.fillText(vaso.id, etiqueta[0], etiqueta[1]);
                ctx.textAlign = 'left';
            }
        }

        function desenharFiltroIndustrial3d(ctx, vaso, dim, centro, escala, w, h) {
            desenharVasoIndustrial3d(ctx, vaso, dim, centro, escala, w, h);
            desenharBloco3d(ctx, vaso.x, vaso.y, dim.comprimento, dim.largura, vaso.altura_m, '#65777b', vaso.id, centro, escala, w, h, {
                z0: vaso.altura_m * 0.70, z1: vaso.altura_m, tipo: 'base'
            });
        }

        function desenharManifoldsPsa3d(ctx, centro, escala, w, h) {
            const torres = layoutVasos.filter(vaso => vaso.tipo === 'torre_psa');
            torres.filter(vaso => vaso.id.endsWith('-A')).forEach(primeira => {
                const segunda = torres.find(vaso => vaso.id === `${primeira.id.slice(0, -1)}B` && vaso.trem === primeira.trem);
                if (!segunda) return;
                const altura = Math.min(primeira.altura_m, segunda.altura_m);
                [0.22, 0.84].forEach(fracao => {
                    const a = projeto3d(primeira.x + primeira.diametro_m / 2, primeira.y + primeira.diametro_m / 2, altura * fracao, centro, escala, w, h);
                    const b = projeto3d(segunda.x + segunda.diametro_m / 2, segunda.y + segunda.diametro_m / 2, altura * fracao, centro, escala, w, h);
                    ctx.strokeStyle = '#42535b';
                    ctx.lineWidth = 4;
                    ctx.beginPath(); ctx.moveTo(a[0], a[1]); ctx.lineTo(b[0], b[1]); ctx.stroke();
                    ctx.strokeStyle = '#9aabb2';
                    ctx.lineWidth = 2;
                    ctx.beginPath(); ctx.moveTo(a[0], a[1] - 1); ctx.lineTo(b[0], b[1] - 1); ctx.stroke();
                });
            });
        }

        function desenhar3d(canvasDestino = null) {
            const [canvas, ctx] = canvasDestino
                ? [canvasDestino, canvasDestino.getContext('2d')]
                : prepararCanvas('layout-3d');
            const w = canvas.width, h = canvas.height;
            const corredor = parseFloat(document.getElementById('layout-corredor').value) || 0;
            const limites = limitesLayoutAtual();
            const centro = { x: limites.largura / 2, y: limites.altura / 2 };
            const escala = Math.min(
                w / (limites.largura + limites.altura + 1.5),
                h / (limites.largura * 0.45 + limites.altura * 0.45 + limites.alturaMaxima + 1.5)
            ) * layoutZoom;
            ctx.clearRect(0, 0, w, h);
            ctx.fillStyle = corCanvasFundo();
            ctx.fillRect(0, 0, w, h);
            ctx.strokeStyle = '#1e293b';
            ctx.lineWidth = 0.7;
            for (let x = 0; x <= limites.largura; x += 1) {
                const a = projeto3d(x, 0, 0, centro, escala, w, h);
                const b = projeto3d(x, limites.altura, 0, centro, escala, w, h);
                ctx.beginPath(); ctx.moveTo(a[0], a[1]); ctx.lineTo(b[0], b[1]); ctx.stroke();
            }
            for (let y = 0; y <= limites.altura; y += 1) {
                const a = projeto3d(0, y, 0, centro, escala, w, h);
                const b = projeto3d(limites.largura, y, 0, centro, escala, w, h);
                ctx.beginPath(); ctx.moveTo(a[0], a[1]); ctx.lineTo(b[0], b[1]); ctx.stroke();
            }
            desenharUtilidades3d(ctx, centro, escala, w, h, limites, corredor);
            const ordenadas = [...layoutUnidades].sort((a, b) => {
                const da = projeto3d(a.x, a.y, 0, centro, escala, w, h)[2];
                const db = projeto3d(b.x, b.y, 0, centro, escala, w, h)[2];
                return da - db;
            });
            ordenadas.forEach(unidade => {
                const estilo = estiloCompressor(unidade.modelo);
                const base = Math.min(0.14, unidade.altura * 0.07);
                const etiqueta = `U${String(unidade.indice + 1).padStart(2, '0')} · ${unidade.modelo.modelo}`;
                desenharBloco3d(ctx, unidade.x, unidade.y, unidade.comprimento, unidade.largura, base, '#35434a', '', centro, escala, w, h, {
                    z0: 0, z1: base, rotacao: unidade.rotacao, tipo: 'base'
                });
                desenharBloco3d(ctx, unidade.x, unidade.y, unidade.comprimento, unidade.largura, unidade.altura, estilo.corpo, etiqueta, centro, escala, w, h, {
                    z0: base, z1: unidade.altura, rotacao: unidade.rotacao, detalhe: estilo.detalhe, tipo: 'compressor'
                });
            });
            desenharManifoldsPsa3d(ctx, centro, escala, w, h);
            const ordenadasVasos = [...layoutVasos].sort((a, b) => {
                const da = projeto3d(a.x, a.y, 0, centro, escala, w, h)[2];
                const db = projeto3d(b.x, b.y, 0, centro, escala, w, h)[2];
                return da - db || a.id.localeCompare(b.id);
            });
            ordenadasVasos.forEach(vaso => {
                const dim = dimensoesVasoLayout(vaso);
                if (dim.retangular && vaso.tipo.startsWith('filtro_')) {
                    desenharFiltroIndustrial3d(ctx, vaso, dim, centro, escala, w, h);
                    return;
                }
                if (dim.retangular) {
                    const cor = vaso.tipo === 'secadora_refrigeracao' ? '#8b9fa3' : '#829b96';
                    const detalhe = vaso.tipo === 'secadora_refrigeracao' ? '#316475' : '#356d5c';
                    const base = Math.min(0.10, vaso.altura_m * 0.06);
                    desenharBloco3d(ctx, vaso.x, vaso.y, dim.comprimento, dim.largura, base, '#35434a', '', centro, escala, w, h, { z0: 0, z1: base, tipo: 'base' });
                    desenharBloco3d(ctx, vaso.x, vaso.y, dim.comprimento, dim.largura, vaso.altura_m, cor, vaso.id, centro, escala, w, h, {
                        z0: base, z1: vaso.altura_m, detalhe, tipo: vaso.tipo
                    });
                    return;
                }
                desenharVasoIndustrial3d(ctx, vaso, dim, centro, escala, w, h);
            });
        }

        function prepararEventosLayout() {
            if (prepararEventosLayout.pronto) return;
            prepararEventosLayout.pronto = true;
            const planta = document.getElementById('layout-planta');
            planta.addEventListener('pointerdown', event => {
                const rect = planta.getBoundingClientRect();
                const px = (event.clientX - rect.left) * planta.width / rect.width;
                const py = (event.clientY - rect.top) * planta.height / rect.height;
                const { escala, ox, oy } = layoutPlantaTransform;
                const x = (px - ox) / escala, y = (oy - py) / escala;
                layoutArrasto = null;
                layoutSelecao = null;
                for (let i = layoutUnidades.length - 1; i >= 0; i--) {
                    const unidade = layoutUnidades[i];
                    const dim = dimensoesUnidade(unidade);
                    if (x >= unidade.x && x <= unidade.x + dim.comprimento && y >= unidade.y && y <= unidade.y + dim.largura) {
                        layoutArrasto = { tipo: 'unidade', indice: i, dx: x - unidade.x, dy: y - unidade.y };
                        layoutSelecao = { tipo: 'unidade', indice: i };
                        break;
                    }
                }
                if (!layoutArrasto) {
                    for (let i = layoutVasos.length - 1; i >= 0; i--) {
                        const vaso = layoutVasos[i];
                        const dim = dimensoesVasoLayout(vaso);
                        const cx = vaso.x + dim.comprimento / 2;
                        const cy = vaso.y + dim.largura / 2;
                        const atingiu = dim.retangular
                            ? x >= vaso.x - 4 / escala && x <= vaso.x + dim.comprimento + 4 / escala && y >= vaso.y - 4 / escala && y <= vaso.y + dim.largura + 4 / escala
                            : Math.hypot(x - cx, y - cy) <= Math.max(vaso.diametro_m / 2, 7 / escala);
                        if (atingiu) {
                            layoutArrasto = { tipo: 'vaso', indice: i, dx: x - vaso.x, dy: y - vaso.y };
                            layoutSelecao = { tipo: 'vaso', indice: i };
                            break;
                        }
                    }
                }
                if (layoutArrasto) planta.setPointerCapture(event.pointerId);
                planta.focus({ preventScroll: true });
                desenharLayout();
            });
            planta.addEventListener('pointermove', event => {
                if (!layoutArrasto) return;
                const rect = planta.getBoundingClientRect();
                const px = (event.clientX - rect.left) * planta.width / rect.width;
                const py = (event.clientY - rect.top) * planta.height / rect.height;
                const { escala, ox, oy } = layoutPlantaTransform;
                const equipamento = layoutArrasto.tipo === 'vaso'
                    ? layoutVasos[layoutArrasto.indice]
                    : layoutUnidades[layoutArrasto.indice];
                let novoX = Math.max(0, (px - ox) / escala - layoutArrasto.dx);
                let novoY = Math.max(0, (oy - py) / escala - layoutArrasto.dy);
                if (document.getElementById('layout-encaixe').checked) {
                    const passo = passoAjusteLayout();
                    novoX = Math.round(novoX / passo) * passo;
                    novoY = Math.round(novoY / passo) * passo;
                }
                equipamento.x = Math.max(0, Math.round(novoX * 1e6) / 1e6);
                equipamento.y = Math.max(0, Math.round(novoY * 1e6) / 1e6);
                desenharLayout();
            });
            planta.addEventListener('pointerup', () => { layoutArrasto = null; });
            planta.addEventListener('pointercancel', () => { layoutArrasto = null; });
            planta.addEventListener('keydown', event => {
                const direcoes = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] };
                const direcao = direcoes[event.key];
                if (!direcao || !layoutSelecao) return;
                event.preventDefault();
                moverSelecaoLayout(direcao[0], direcao[1], event.shiftKey ? 10 : 1);
            });

            const canvas3d = document.getElementById('layout-3d');
            canvas3d.addEventListener('pointerdown', event => {
                layout3dArrasto = { x: event.clientX };
                canvas3d.setPointerCapture(event.pointerId);
            });
            canvas3d.addEventListener('pointermove', event => {
                if (!layout3dArrasto) return;
                layoutYaw += (event.clientX - layout3dArrasto.x) * 0.012;
                layout3dArrasto.x = event.clientX;
                desenhar3d();
            });
            canvas3d.addEventListener('pointerup', () => { layout3dArrasto = null; });
            canvas3d.addEventListener('pointercancel', () => { layout3dArrasto = null; });
            canvas3d.addEventListener('wheel', event => {
                event.preventDefault();
                layoutZoom = Math.max(0.45, Math.min(3.0, layoutZoom * (event.deltaY < 0 ? 1.1 : 0.9)));
                desenhar3d();
            }, { passive: false });
        }

        async function renderizarModeloCompleto() {
            const botao = document.getElementById('btn-renderizar-modelo');
            const status = document.getElementById('layout-render-status');
            botao.disabled = true;
            botao.innerText = 'Renderizando modelo...';
            try {
                if (layoutUnidades.length === 0 && layoutVasos.length === 0) throw new Error('Configure ao menos um equipamento antes de renderizar.');
                layoutZoom = 1.0;
                desenharLayout();
                const canvas = document.createElement('canvas');
                canvas.width = 2400;
                canvas.height = 1600;
                desenhar3d(canvas);
                const ctx = canvas.getContext('2d');
                const nome = document.getElementById('frota-nome').value.trim() || 'Frota industrial';
                ctx.fillStyle = corCanvasTexto();
                ctx.font = 'bold 34px sans-serif';
                ctx.textAlign = 'left';
                ctx.fillText(`Layout completo — ${nome}`, 45, 55);
                ctx.fillStyle = corCanvasTexto();
                ctx.font = '20px sans-serif';
                ctx.fillText(`${layoutUnidades.length} compressores · ${layoutVasos.length} equipamentos · ilustração paramétrica, não réplica OEM · envelopes preliminares em metros`, 45, 90);
                ctx.fillText('Rotas esquemáticas; confirmar interfaces, afastamentos e acessos no projeto de detalhamento.', 45, 120);
                const blob = await new Promise((resolve, reject) => canvas.toBlob(resultado => resultado ? resolve(resultado) : reject(new Error('Falha ao gerar o PNG.')), 'image/png'));
                const url = URL.createObjectURL(blob);
                const link = document.createElement('a');
                link.href = url;
                link.download = `${nome.replace(/[^a-zA-Z0-9]+/g, '_') || 'layout_frota'}_modelo_completo.png`;
                document.body.appendChild(link);
                link.click();
                link.remove();
                setTimeout(() => URL.revokeObjectURL(url), 1000);
                status.innerHTML = `<div class="bg-emerald-950/60 border border-emerald-700 text-emerald-300 rounded p-2">Modelo completo renderizado em PNG (2400 × 1600): ${layoutUnidades.length} compressores e ${layoutVasos.length} equipamentos de tratamento/armazenamento, com as utilidades visíveis.</div>`;
            } catch (erro) {
                status.innerHTML = `<div class="bg-red-950/60 border border-red-700 text-red-300 rounded p-2">${erro.message}</div>`;
            } finally {
                botao.disabled = false;
                botao.innerText = 'Renderizar modelo completo (PNG)';
            }
        }

        async function exportarLayoutDxf() {
            const r = await fetch('/api/layout/dxf', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify(coletarComposicao())
            });
            const data = await r.json();
            if (!data.validacao.compativel) {
                exibirValidacao(data.validacao);
                return;
            }
            const blob = new Blob([data.dxf], { type: 'application/dxf' });
            const link = document.createElement('a');
            link.href = URL.createObjectURL(blob);
            link.download = `${document.getElementById('frota-nome').value.trim().replace(/[^a-zA-Z0-9]+/g, '_') || 'layout_frota'}.dxf`;
            document.body.appendChild(link);
            link.click();
            document.body.removeChild(link);
            URL.revokeObjectURL(link.href);
            document.getElementById('layout-alertas').innerHTML = `<div class="bg-emerald-950/60 border border-emerald-700 text-emerald-300 rounded p-2">DXF exportado em metros: ${data.largura_m.toFixed(2)} × ${data.altura_m.toFixed(2)} m. Revisar afastamentos e interfaces no CAD antes da liberação do layout.</div>`;
        }

        async function carregarFrotasSalvas() {
            const r = await fetch('/api/frotas-salvas');
            const data = await r.json();
            frotasSalvasCache = data.frotas || [];
            const select = document.getElementById('frotas-salvas-select');
            select.innerHTML = '';
            if (frotasSalvasCache.length === 0) {
                select.innerHTML = '<option value="">Nenhuma frota salva</option>';
                return;
            }
            frotasSalvasCache.forEach(frota => {
                const total = frota.unidades.reduce((soma, unidade) => soma + unidade.quantidade, 0);
                const ativos = frota.unidades.reduce((soma, unidade) => soma + (unidade.em_servico ?? unidade.quantidade), 0);
                const option = document.createElement('option');
                option.value = frota.id;
                option.innerText = `${frota.nome} — ${ativos} de ${total} em serviço`;
                select.appendChild(option);
            });
            if (composicaoId && frotasSalvasCache.some(frota => frota.id === composicaoId)) {
                select.value = composicaoId;
            }
        }

        function preencherEditor(frota) {
            composicaoId = frota.id;
            document.getElementById('frota-nome').value = frota.nome;
            document.getElementById('setpoint-header').value = frota.setpoint_bar;
            document.getElementById('demanda-unidade').value = 'm3_min';
            alterarUnidadeDemanda.unidade = 'm3_min';
            document.getElementById('demanda-header').value = frota.demanda_m3_min;
            document.getElementById('demanda-pico-header').value = frota.demanda_pico_m3_min ?? '';
            document.getElementById('qualidade-header').value = frota.qualidade_requerida || 'ISO 8573-1 Classe 0';
            document.getElementById('pdp-requerido').value = frota.ponto_orvalho_requerido_c ?? -40;
            document.getElementById('perdas-rede').value = frota.perdas_rede_percent ?? 0;
            document.getElementById('margem-capacidade').value = frota.margem_capacidade_percent ?? 0;
            document.getElementById('autonomia-reserva').value = frota.autonomia_reserva_s ?? 0;
            document.getElementById('pressao-minima-rede').value = frota.pressao_minima_rede_bar ?? 7;
            document.getElementById('controle-header').checked = frota.controlador_comum;
            document.getElementById('retencao-header').checked = frota.retencao_individual;
            document.getElementById('isolamento-header').checked = frota.isolamento_individual;
            document.getElementById('protecao-header').checked = frota.protecao_individual;
            const padrao = utilidadesPadraoLocal();
            const utilidades = {
                ...padrao,
                ...(frota.utilidades || {}),
                secadoras: { ...padrao.secadoras, ...(frota.utilidades?.secadoras || {}) },
                filtros: { ...padrao.filtros, ...(frota.utilidades?.filtros || {}) },
                vasos_pulmao: { ...padrao.vasos_pulmao, ...(frota.utilidades?.vasos_pulmao || {}) }
            };
            document.getElementById('secadoras-tecnologia').value = utilidades.secadoras.tecnologia;
            atualizarModelosSecadoras();
            document.getElementById('secadoras-modelo').value = utilidades.secadoras.modelo_id;
            document.getElementById('secadoras-quantidade').value = utilidades.secadoras.quantidade;
            document.getElementById('secadoras-capacidade').value = utilidades.secadoras.capacidade_unitaria_m3_min;
            document.getElementById('secadoras-pdp').value = utilidades.secadoras.ponto_orvalho_c;
            document.getElementById('secadoras-purga').value = utilidades.secadoras.purga_percentual;
            document.getElementById('secadoras-distribuicao').value = utilidades.secadoras.distribuicao;
            document.getElementById('filtros-modelo').value = utilidades.filtros.modelo_id;
            document.getElementById('filtros-quantidade').value = utilidades.filtros.quantidade;
            document.getElementById('filtros-distribuicao').value = utilidades.filtros.distribuicao;
            document.getElementById('filtros-pre').checked = utilidades.filtros.pre_coalescente;
            document.getElementById('filtros-pos').checked = utilidades.filtros.pos_particulas;
            document.getElementById('filtros-carbono').checked = utilidades.filtros.carvao_ativado;
            document.getElementById('vasos-quantidade').value = utilidades.vasos_pulmao.quantidade;
            document.getElementById('vasos-volume').value = utilidades.vasos_pulmao.volume_unitario_m3;
            document.getElementById('vasos-distribuicao').value = utilidades.vasos_pulmao.distribuicao;
            document.getElementById('editor-unidades').innerHTML = '';
            frota.unidades.forEach(unidade => adicionarUnidadeEditor(unidade.modelo_id, unidade.quantidade, unidade.setpoint_bar, unidade.em_servico ?? unidade.quantidade));
            document.getElementById('validacao-header').innerHTML = '<div class="text-slate-400">Composição carregada para edição; a simulação ativa não foi alterada.</div>';
            layoutUnidades = [];
            layoutVasos = [];
            layoutSelecao = null;
            atualizarGraficoComposicao();
            reconstruirLayout(frota);
        }

        function carregarComposicaoSelecionada() {
            const id = document.getElementById('frotas-salvas-select').value;
            const frota = frotasSalvasCache.find(item => item.id === id);
            if (frota) preencherEditor(frota);
        }

        function novaComposicao() {
            composicaoId = '';
            layoutUnidades = [];
            layoutVasos = [];
            document.getElementById('frota-nome').value = 'Nova frota industrial';
            const utilidades = utilidadesPadraoLocal();
            document.getElementById('secadoras-tecnologia').value = utilidades.secadoras.tecnologia;
            atualizarModelosSecadoras();
            document.getElementById('secadoras-modelo').value = utilidades.secadoras.modelo_id;
            document.getElementById('secadoras-quantidade').value = utilidades.secadoras.quantidade;
            document.getElementById('secadoras-capacidade').value = utilidades.secadoras.capacidade_unitaria_m3_min;
            document.getElementById('secadoras-pdp').value = utilidades.secadoras.ponto_orvalho_c;
            document.getElementById('secadoras-purga').value = utilidades.secadoras.purga_percentual;
            document.getElementById('secadoras-distribuicao').value = utilidades.secadoras.distribuicao;
            document.getElementById('filtros-modelo').value = utilidades.filtros.modelo_id;
            document.getElementById('filtros-quantidade').value = utilidades.filtros.quantidade;
            document.getElementById('filtros-distribuicao').value = utilidades.filtros.distribuicao;
            document.getElementById('filtros-pre').checked = utilidades.filtros.pre_coalescente;
            document.getElementById('filtros-pos').checked = utilidades.filtros.pos_particulas;
            document.getElementById('filtros-carbono').checked = utilidades.filtros.carvao_ativado;
            document.getElementById('vasos-quantidade').value = utilidades.vasos_pulmao.quantidade;
            document.getElementById('vasos-volume').value = utilidades.vasos_pulmao.volume_unitario_m3;
            document.getElementById('vasos-distribuicao').value = utilidades.vasos_pulmao.distribuicao;
            document.getElementById('editor-unidades').innerHTML = '';
            if (catalogoModelosComerciais.length > 0) adicionarUnidadeEditor('atlas_zt75_vsd_10_4', 1, 8.6, 1);
            document.getElementById('validacao-header').innerHTML = '';
            document.getElementById('dimensionamento-validado').innerHTML = '';
            atualizarConfiguracaoUtilidades();
        }

        async function salvarComposicao(comoNova) {
            const composicao = coletarComposicao();
            if (comoNova) composicao.id = '';
            const r = await fetch('/api/frotas-salvas', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify(composicao)
            });
            const data = await r.json();
            if (data.validacao) exibirValidacao(data.validacao);
            exibirDimensionamento(data.dimensionamento);
            if (data.salva) {
                composicaoId = data.frota.id;
                reconstruirLayout(data.frota);
                await carregarFrotasSalvas();
                document.getElementById('validacao-header').innerHTML += '<div class="text-emerald-300 font-bold">Frota salva e disponível para futuras edições.</div>';
            } else if (data.erro) {
                document.getElementById('validacao-header').innerHTML += `<div class="text-red-400">${data.erro}</div>`;
            }
        }

        async function excluirComposicaoSelecionada() {
            const id = document.getElementById('frotas-salvas-select').value;
            const frota = frotasSalvasCache.find(item => item.id === id);
            if (!frota || !window.confirm(`Excluir a frota salva “${frota.nome}”? A simulação ativa será preservada.`)) return;
            const r = await fetch(`/api/frotas-salvas/${encodeURIComponent(id)}`, { method: 'DELETE' });
            const data = await r.json();
            if (data.excluida) {
                if (composicaoId === id) composicaoId = '';
                await carregarFrotasSalvas();
                document.getElementById('validacao-header').innerHTML = '<div class="text-slate-300">Frota salva excluída; a simulação ativa foi preservada.</div>';
            }
        }

        async function carregarFrota(url = '/api/frota') {
            const r = await fetch(url);
            const data = await r.json();
            const total = data.total_unidades ?? data.painel.length;
            document.getElementById('cfg-ncomp').value = total;
            atualizarResumoTrem();
            document.getElementById('cnt-total').innerText = `${total} Compressores`;
            const grid = document.getElementById('frota-grid');
            grid.innerHTML = '';

            // Atualiza o selectbox da sidebar dinamicamente com os compressores gerados
            const selAtivo = document.getElementById('sel-ativo');
            if (selAtivo && data.painel.length > 0) {
                const curVal = selAtivo.value;
                selAtivo.innerHTML = '';
                data.painel.forEach(m => {
                    const opt = document.createElement('option');
                    opt.value = m.maquina_id;
                    opt.innerText = `${m.nome}`;
                    selAtivo.appendChild(opt);
                });
                if (data.painel.some(m => m.maquina_id === curVal)) {
                    selAtivo.value = curVal;
                } else {
                    selAtivo.value = data.painel[0].maquina_id;
                }
            }

            let cntOk = 0, cntWarn = 0, cntCrit = 0;
            const ids = [], his = [], ruls = [];

            data.painel.forEach(m => {
                ids.push(m.maquina_id);
                his.push((m.hi * 100).toFixed(1));
                ruls.push(m.rul_estimado_dias.toFixed(0));

                let cardBorder = 'fleet-card-ok', stTxt = '🟢 Normal', hiCls = 'text-emerald-400';
                if (m.hi < 0.60 || m.tem_alarmes) {
                    cardBorder = 'fleet-card-crit'; stTxt = '🔴 Crítico / Alarme'; hiCls = 'text-red-400'; cntCrit++;
                } else if (m.hi < 0.85) {
                    cardBorder = 'fleet-card-warn'; stTxt = '🟡 Atenção Requerida'; hiCls = 'text-amber-400'; cntWarn++;
                } else {
                    cntOk++;
                }

                const div = document.createElement('div');
                div.className = `fleet-card ${cardBorder}`;
                div.innerHTML = `
                    <div class="flex justify-between items-start mb-2">
                        <div>
                            <h4 class="font-bold text-white text-base">${m.nome}</h4>
                            <div class="text-xs text-slate-400 font-mono">${m.maquina_id} · ${m.t_operacao_dias.toFixed(0)} dias de operação</div>
                        </div>
                        <div class="flex flex-col items-end gap-1">
                            <span class="text-[10px] px-2 py-0.5 rounded font-bold ${m.em_servico ? 'bg-cyan-950 text-cyan-200 border border-cyan-700' : 'bg-slate-800 text-slate-300 border border-slate-600'}">${m.em_servico ? 'EM SERVIÇO' : 'RESERVA'}</span>
                            <span class="text-xs px-2.5 py-1 rounded font-bold bg-slate-800 text-slate-200 border border-slate-700">${stTxt}</span>
                        </div>
                    </div>
                    <div class="grid grid-cols-2 sm:grid-cols-4 gap-3 my-3 text-xs font-mono bg-slate-900/80 p-3 rounded border border-slate-800">
                        <div><span class="text-slate-400 block">Health Index:</span><span class="font-bold text-sm ${hiCls}">${(m.hi * 100).toFixed(1)}%</span></div>
                        <div title="Regra de Palmgren-Miner, Eq. 19.7/19.8"><span class="text-slate-400 block">Dano Acumulado (D):</span><span class="font-bold text-sm text-amber-400">${(m.dano_acumulado * 100).toFixed(1)}%</span></div>
                        <div title="Eq. 19.9, IC 95% via Processo Gaussiano (Eq. 19.10)"><span class="text-slate-400 block">RUL Estimado:</span><span class="font-bold text-sm text-blue-400">${m.rul_estimado_dias.toFixed(0)} dias</span></div>
                        <div><span class="text-slate-400 block">Auditoria NIS:</span><span class="font-bold ${m.nis <= 14.07 ? 'text-emerald-400' : 'text-red-400'}">${m.nis.toFixed(2)}</span></div>
                    </div>
                    <div class="flex justify-between items-center text-xs pt-1">
                        <span class="text-slate-400 font-mono">SPC: <b>${m.consumo_spc.toFixed(3)}</b> | Folga: <b>${m.folga_atual_um.toFixed(1)} µm</b></span>
                        <button onclick="selecionarAtivoFrota('${m.maquina_id}')" class="bg-blue-600 hover:bg-blue-500 text-white px-3 py-1 rounded font-bold text-xs transition">🔍 Analisar Ativo</button>
                    </div>
                `;
                grid.appendChild(div);
            });

            document.getElementById('cnt-ok').innerText = `${cntOk} Ativos`;
            document.getElementById('cnt-warn').innerText = `${cntWarn} Ativos`;
            document.getElementById('cnt-crit').innerText = `${cntCrit} Ativos`;

            // Gráfico Frota HI
            const ctxHi = document.getElementById('chart-frota-hi').getContext('2d');
            if (chartFrotaHi) chartFrotaHi.destroy();
            chartFrotaHi = new Chart(ctxHi, {
                type: 'bar',
                data: {
                    labels: ids,
                    datasets: [{ label: 'Health Index [%]', data: his, backgroundColor: his.map(h => h >= 85 ? '#059669' : (h >= 60 ? '#d97706' : '#dc2626')) }]
                },
                options: { responsive: true, scales: { y: { min: 0, max: 100 } } }
            });

            // Gráfico Frota RUL
            const ctxRul = document.getElementById('chart-frota-rul').getContext('2d');
            if (chartFrotaRul) chartFrotaRul.destroy();
            chartFrotaRul = new Chart(ctxRul, {
                type: 'bar',
                data: {
                    labels: ids,
                    datasets: [{ label: 'RUL Estimado [dias]', data: ruls, backgroundColor: '#3b82f6' }]
                },
                options: { responsive: true }
            });
        }

        function selecionarAtivoFrota(id) {
            document.getElementById('sel-ativo').value = id;
            setTab('dashboard');
        }

        async function carregarOpcoesCatalogo() {
            const r = await fetch('/api/treinamento/catalogo');
            const data = await r.json();
            
            const selTreino = document.getElementById('ans-mec');
            const selLab = document.getElementById('sel-lab-mec');
            selTreino.innerHTML = ''; selLab.innerHTML = '';

            data.catalogo.forEach(m => {
                const opt1 = document.createElement('option');
                opt1.value = m.id; opt1.innerText = `${m.nome} (${m.subsistema})`;
                selTreino.appendChild(opt1);

                const opt2 = document.createElement('option');
                opt2.value = m.id; opt2.innerText = `${m.nome} (${m.capitulo})`;
                selLab.appendChild(opt2);
            });
            executarClassificador();
        }

        async function novoCasoTreinamento() {
            const nivel = document.getElementById('treino-nivel').value;
            const r = await fetch('/api/treinamento/caso', { method: 'POST', headers: {'Content-Type': 'application/json'}, body: JSON.stringify({ nivel }) });
            casoAtual = await r.json();

            document.getElementById('treino-painel').classList.remove('hidden');
            document.getElementById('treino-resultado').classList.add('hidden');

            document.getElementById('t-plp').innerText = casoAtual.resultado_com_falha.nos[0].p_bar.toFixed(3) + ' bar';
            document.getElementById('t-tlp').innerText = casoAtual.resultado_com_falha.nos[1].t_c.toFixed(1) + ' °C';
            document.getElementById('t-php').innerText = casoAtual.resultado_com_falha.nos[3].p_bar.toFixed(2) + ' bar';
            document.getElementById('t-spc').innerText = casoAtual.resultado_com_falha.kpis.spc.toFixed(3) + ' kW·min/m³';
        }

        async function submeterTreinamento() {
            if (!casoAtual) {
                await novoCasoTreinamento();
            }
            const mec = document.getElementById('ans-mec').value;
            const sev = parseFloat(document.getElementById('ans-sev').value);

            const r = await fetch('/api/treinamento/avaliar', {
                method: 'POST',
                headers: {'Content-Type': 'application/json'},
                body: JSON.stringify({ caso: casoAtual, mecanismo_id: mec, severidade: sev, subsistema: "" })
            });
            const res = await r.json();

            const box = document.getElementById('treino-resultado');
            box.classList.remove('hidden');
            document.getElementById('tr-score-txt').innerText = `Pontuação: ${res.pontuacao} / 100 pts`;
            document.getElementById('tr-score-bar').style.width = `${res.pontuacao}%`;
            document.getElementById('tr-score-bar').style.backgroundColor = res.pontuacao >= 70 ? '#059669' : '#dc2626';
            document.getElementById('tr-badge-aprov').innerText = res.pontuacao >= 70 ? 'APROVADO' : 'REPROVADO';
            document.getElementById('tr-badge-aprov').className = `text-xs px-2 py-0.5 rounded font-bold ${res.pontuacao >= 70 ? 'bg-emerald-900 text-emerald-200' : 'bg-red-900 text-red-200'}`;
            document.getElementById('tr-parecer').innerText = res.parecer_tecnico;
            document.getElementById('tr-explicacao').innerText = res.explicacao_tecnica;
        }

        let labTimer = null;
        let labRequisicao = 0;

        function atualizarLabFalha() {
            const sev = parseFloat(document.getElementById('sl-lab-sev').value) / 100;
            document.getElementById('v-lab-sev').innerText = `${(sev * 100).toFixed(0)}%`;
            clearTimeout(labTimer);
            labTimer = setTimeout(executarClassificador, 120);
        }

        async function executarClassificador() {
            const requisicao = ++labRequisicao;
            const mecanismoId = document.getElementById('sel-lab-mec').value;
            if (!mecanismoId) return;
            const severidade = parseFloat(document.getElementById('sl-lab-sev').value) / 100;
            const paramsBase = getParametros();
            const status = document.getElementById('diag-top-status');
            const erroBox = document.getElementById('lab-erro');
            status.innerText = 'CALCULANDO RESÍDUOS...';
            erroBox.classList.add('hidden');

            try {
                const r = await fetch('/api/diagnostico/laboratorio', {
                    method: 'POST',
                    headers: {'Content-Type': 'application/json'},
                    body: JSON.stringify({ params_base: paramsBase, mecanismo_id: mecanismoId, severidade })
                });
                const data = await r.json();
                if (requisicao !== labRequisicao) return;
                if (!r.ok || data.erro || !data.hipoteses || data.hipoteses.length === 0) {
                    throw new Error(data.erro || 'O núcleo não devolveu hipóteses de diagnóstico.');
                }

                const top = data.hipoteses[0];
                const semFalha = data.severidade === 0;
                document.getElementById('diag-top-nome').innerText = semFalha ? 'Operação de referência' : top.mecanismo_nome;
                document.getElementById('diag-top-prob').innerText = semFalha ? '--' : `${(top.peso_relativo * 100).toFixed(1)} %`;
                status.innerText = semFalha
                    ? 'SEM FALHA INJETADA'
                    : data.diagnostico_confere
                        ? 'DIAGNÓSTICO COINCIDE COM O CENÁRIO'
                        : 'DIVERGÊNCIA — HIPÓTESE NÃO CONFIRMADA';
                status.className = `font-bold text-sm ${semFalha ? 'text-slate-300' : data.diagnostico_confere ? 'text-emerald-400' : 'text-amber-400'}`;

                const formatoKpi = valor => `${valor.toFixed(4)} ${data.kpi_unidade}`;
                document.getElementById('lab-kpi-nome').innerText = data.kpi_nome;
                document.getElementById('lab-kpi-base').innerText = formatoKpi(data.kpi_base);
                document.getElementById('lab-kpi-falha').innerText = formatoKpi(data.kpi_falha);
                document.getElementById('lab-kpi-delta').innerText = `${data.kpi_delta_pct >= 0 ? '+' : ''}${data.kpi_delta_pct.toFixed(2)} %`;

                const barsCont = document.getElementById('diag-ranking-bars');
                barsCont.innerHTML = '';
                data.hipoteses.slice(0, 5).forEach(hipotese => {
                    const d = document.createElement('div');
                    d.className = 'flex justify-between items-center p-2 rounded bg-slate-900 text-xs font-mono gap-2';
                    d.title = hipotese.mecanismo_nome;
                    d.innerHTML = `<span>${hipotese.mecanismo_id}</span><div class="flex items-center gap-2"><div class="w-28 bg-slate-800 rounded h-1.5"><div class="bg-blue-500 h-1.5 rounded" style="width:${(hipotese.peso_relativo*100).toFixed(1)}%"></div></div><span class="text-blue-400 font-bold w-12 text-right">${(hipotese.peso_relativo*100).toFixed(1)}%</span></div>`;
                    barsCont.appendChild(d);
                });

                const contribuicoes = top.contribuicoes.slice(0, 8);
                const ctxResiduo = document.getElementById('chart-residuo').getContext('2d');
                if (chartResiduo) chartResiduo.destroy();
                chartResiduo = new Chart(ctxResiduo, {
                    type: 'bar',
                    data: {
                        labels: contribuicoes.map(item => item.tag),
                        datasets: [{
                            label: 'Contribuição para J(m)',
                            data: contribuicoes.map(item => item.contribuicao_j),
                            backgroundColor: '#d97706'
                        }]
                    },
                    options: {
                        responsive: true,
                        plugins: {
                            tooltip: {
                                callbacks: {
                                    afterLabel: contexto => {
                                        const item = contribuicoes[contexto.dataIndex];
                                        return `Observado: ${item.observado.toFixed(4)} ${item.unidade}\nPrevisto: ${item.previsto.toFixed(4)} ${item.unidade}`;
                                    }
                                }
                            }
                        }
                    }
                });
            } catch (erro) {
                if (requisicao !== labRequisicao) return;
                status.innerText = 'ERRO NO CÁLCULO';
                status.className = 'font-bold text-red-400 text-sm';
                erroBox.innerText = erro.message;
                erroBox.classList.remove('hidden');
            }
        }

        async function rodarEkf() {
            const r = await fetch('/api/ekf/simular', { method: 'POST', headers: {'Content-Type': 'application/json'}, body: JSON.stringify({ n_passos: 50 }) });
            const data = await r.json();

            const ctx = document.getElementById('chart-ekf').getContext('2d');
            if (chartEkf) chartEkf.destroy();
            chartEkf = new Chart(ctx, {
                type: 'line',
                data: {
                    labels: data.x_hat.map((_, i) => `${i}d`),
                    datasets: [
                        { label: 'δ/L real', data: data.folga_true.map(v => v * 1000), borderColor: '#059669', borderDash: [4, 4] },
                        { label: 'δ/L EKF (estimado)', data: data.x_hat.map(v => v[0] * 1000), borderColor: '#3b82f6', fill: false }
                    ]
                },
                options: { responsive: true }
            });
        }

        async function rodarPso() {
            const r = await fetch('/api/pso/otimizar', { method: 'POST', headers: {'Content-Type': 'application/json'}, body: JSON.stringify({ n_particulas: 20, n_iter: 30 }) });
            const data = await r.json();

            document.getElementById('pso-res-box').innerText = `✅ Ótimo Global: π* = ${data.g_best[0].toFixed(2)} | SPC = ${data.g_best_custo.toFixed(4)} kW·m⁻³·min`;

            const ctx = document.getElementById('chart-pso').getContext('2d');
            if (chartPso) chartPso.destroy();
            chartPso = new Chart(ctx, {
                type: 'line',
                data: {
                    labels: data.historico_custo.map((_, i) => `It ${i+1}`),
                    datasets: [{ label: 'Convergência g_best (SPC)', data: data.historico_custo, borderColor: '#3b82f6', fill: false }]
                },
                options: { responsive: true }
            });
        }

        let modoDinamicaAtual = 'VSD';
        let chartDinVazao = null;

        function rodarDinamicaAtual() {
            rodarDinamica(modoDinamicaAtual);
        }

        async function rodarDinamica(modo) {
            modoDinamicaAtual = modo;
            document.getElementById('btn-din-vsd').className = modo === 'VSD' ? 'bg-blue-600 hover:bg-blue-500 text-xs px-3 py-1.5 rounded font-bold text-white shadow' : 'bg-slate-700 hover:bg-slate-600 text-xs px-3 py-1.5 rounded font-bold text-white shadow';
            document.getElementById('btn-din-ca').className = modo !== 'VSD' ? 'bg-blue-600 hover:bg-blue-500 text-xs px-3 py-1.5 rounded font-bold text-white shadow' : 'bg-slate-700 hover:bg-slate-600 text-xs px-3 py-1.5 rounded font-bold text-white shadow';

            const tSim = parseFloat(document.getElementById('din-sel-tsim') ? document.getElementById('din-sel-tsim').value : 30.0) || 30.0;
            const dt = parseFloat(document.getElementById('din-sel-dt') ? document.getElementById('din-sel-dt').value : 0.5) || 0.5;
            const vVaso = parseFloat(document.getElementById('din-sel-vvaso') ? document.getElementById('din-sel-vvaso').value : 2.0) || 2.0;

            const nPassos = Math.round((tSim * 60.0) / dt);
            const infoEl = document.getElementById('din-integracao-info');
            if (infoEl) {
                infoEl.innerText = `N = ${nPassos.toLocaleString('pt-BR')} passos de integração | Δt = ${dt}s | T = ${tSim.toFixed(1)} min`;
            }

            const r = await fetch('/api/dinamica/simular', {
                method: 'POST',
                headers: {'Content-Type': 'application/json'},
                body: JSON.stringify({ modo, horizonte_min: tSim, dt_s: dt, v_vaso: vVaso, dem_base: 0.15, dp_db_bar: 0.5 })
            });
            const data = await r.json();

            // Atualização de KPIs ASME VIII
            const asmeOk = data.kpis.integridade_asme_ok;
            const kpiAsme = document.getElementById('din-kpi-asme');
            kpiAsme.innerText = asmeOk ? '✅ DENTRO DOS LIMITES' : '🚨 ALÍVIO / PSV ATIVO';
            kpiAsme.className = asmeOk ? 'text-emerald-400 font-bold text-sm' : 'text-red-400 font-bold text-sm animate-pulse';

            document.getElementById('din-kpi-pmta').innerText = `${data.kpis.pmta_bar.toFixed(1)} bar abs`;
            document.getElementById('din-kpi-pmin').innerText = `${data.kpis.p_min_critica_bar.toFixed(1)} bar abs`;
            document.getElementById('din-kpi-dpdt').innerText = `${data.kpis.dp_dt_max_bar_min.toFixed(2)} bar/min`;
            document.getElementById('din-kpi-energia').innerText = `${data.kpis.energia_kwh.toFixed(1)} kWh`;

            // Gráfico 1: Pressão do Vaso, Descarga e Sucção com Limites ASME VIII
            const ctx = document.getElementById('chart-dinamica').getContext('2d');
            if (chartDin) chartDin.destroy();

            const pmtaLine = Array(data.t_min.length).fill(data.kpis.pmta_bar);
            const pminLine = Array(data.t_min.length).fill(data.kpis.p_min_critica_bar);

            chartDin = new Chart(ctx, {
                type: 'line',
                data: {
                    labels: data.t_min.map(t => t.toFixed(1) + 'm'),
                    datasets: [
                        { label: 'P_vaso (Vaso Pulmão) [bar abs]', data: data.p_bar, borderColor: '#2563eb', backgroundColor: 'rgba(37,99,235,0.12)', fill: true, tension: 0.2 },
                        { label: 'P_out (Descarga Compressor) [bar abs]', data: data.p_out_bar, borderColor: '#8b5cf6', borderDash: [2, 2], fill: false },
                        { label: 'P_in (Sucção LP / Vácuo) [bar abs]', data: data.p_in_bar, borderColor: '#06b6d4', fill: false },
                        { label: 'PMTA Máx. ASME VIII (10.0 bar)', data: pmtaLine, borderColor: '#dc2626', borderDash: [5, 5], pointRadius: 0, fill: false },
                        { label: 'P_mín Crítica de Rede (6.0 bar)', data: pminLine, borderColor: '#d97706', borderDash: [5, 5], pointRadius: 0, fill: false }
                    ]
                },
                options: {
                    responsive: true,
                    scales: {
                        y: { title: { display: true, text: 'Pressão Absoluta [bar]' }, min: 0.5, max: 11.5 }
                    }
                }
            });

            // Gráfico 2: Vazões Mássicas e Potência Elétrica
            const ctxVazao = document.getElementById('chart-dinamica-vazao').getContext('2d');
            if (chartDinVazao) chartDinVazao.destroy();
            chartDinVazao = new Chart(ctxVazao, {
                type: 'line',
                data: {
                    labels: data.t_min.map(t => t.toFixed(1) + 'm'),
                    datasets: [
                        { label: 'ṁ_comp (Gerada) [kg/s]', data: data.m_comp, borderColor: '#10b981', yAxisID: 'y' },
                        { label: 'ṁ_demanda (Consumo) [kg/s]', data: data.m_dem, borderColor: '#ef4444', borderDash: [3, 3], yAxisID: 'y' },
                        { label: 'Potência Elétrica [kW]', data: data.w_kw, borderColor: '#eab308', yAxisID: 'y1' }
                    ]
                },
                options: {
                    responsive: true,
                    scales: {
                        y: { position: 'left', title: { display: true, text: 'Vazão [kg/s]' } },
                        y1: { position: 'right', title: { display: true, text: 'Potência [kW]' }, grid: { drawOnChartArea: false } }
                    }
                }
            });
        }

        async function rodarPsa() {
            const r = await fetch('/api/psa/simular', { method: 'POST', headers: {'Content-Type': 'application/json'}, body: JSON.stringify({ horizonte_min: 180.0 }) });
            const data = await r.json();

            // Gantt
            const ctxG = document.getElementById('chart-psa-gantt').getContext('2d');
            if (chartPsaGantt) chartPsaGantt.destroy();
            chartPsaGantt = new Chart(ctxG, {
                type: 'line',
                data: {
                    labels: data.t_min.map(t => t.toFixed(0) + 'm'),
                    datasets: [
                        { label: 'Torre 1 (1=Ads, 2=Reg, 3=Resf)', data: data.estado[0].map(e => e === 'Adsorvendo' ? 1 : (e === 'Regenerando' ? 2 : 3)), borderColor: '#3b82f6', stepped: true },
                        { label: 'Torre 2 (1=Ads, 2=Reg, 3=Resf)', data: data.estado[1].map(e => e === 'Adsorvendo' ? 1 : (e === 'Regenerando' ? 2 : 3)), borderColor: '#10b981', stepped: true }
                    ]
                },
                options: { responsive: true, scales: { y: { min: 0, max: 4, ticks: { callback: v => v===1?'Ads':(v===2?'Reg':(v===3?'Resf':'')) } } } }
            });

            // Capacidade
            const ctxC = document.getElementById('chart-psa-cap').getContext('2d');
            if (chartPsaCap) chartPsaCap.destroy();
            chartPsaCap = new Chart(ctxC, {
                type: 'line',
                data: {
                    labels: data.t_min.map(t => t.toFixed(0) + 'm'),
                    datasets: [
                        { label: 'Torre 1 (q_d/q_eq)', data: data.q_norm[0], borderColor: '#3b82f6' },
                        { label: 'Torre 2 (q_d/q_eq)', data: data.q_norm[1], borderColor: '#10b981' }
                    ]
                },
                options: { responsive: true }
            });

            // PDP
            const ctxP = document.getElementById('chart-psa-pdp').getContext('2d');
            if (chartPsaPdp) chartPsaPdp.destroy();
            chartPsaPdp = new Chart(ctxP, {
                type: 'line',
                data: {
                    labels: data.t_min.map(t => t.toFixed(0) + 'm'),
                    datasets: [
                        { label: 'PDP Saída [°C]', data: data.pdp_saida_c, borderColor: '#8b5cf6' }
                    ]
                },
                options: { responsive: true }
            });
        }

        async function rodarMpc() {
            const r = await fetch('/api/mpc/simular', { method: 'POST', headers: {'Content-Type': 'application/json'}, body: JSON.stringify({ horizonte_min: 30.0, dem_base: 0.15 }) });
            const data = await r.json();

            const ctx = document.getElementById('chart-mpc').getContext('2d');
            if (chartMpc) chartMpc.destroy();
            chartMpc = new Chart(ctx, {
                type: 'line',
                data: {
                    labels: data.t_min.map(t => t.toFixed(1) + 'm'),
                    datasets: [
                        { label: 'Pressão MPC [bar]', data: data.p_bar, borderColor: '#3b82f6' },
                        { label: 'Demanda Antecipada [kg/s]', data: data.m_dem, borderColor: '#ef4444' }
                    ]
                },
                options: { responsive: true }
            });
        }

        function setTheme(mode) {
            localStorage.setItem('theme_preference', mode);
            const seletor = document.getElementById('sel-tema');
            if (seletor) seletor.value = mode;
            ['light', 'dark', 'soft-light', 'soft-dark', 'auto'].forEach(m => {
                const btn = document.getElementById(`btn-theme-${m}`);
                if (btn) btn.classList.toggle('active', m === mode);
            });
            const efetivo = mode === 'auto'
                ? (window.matchMedia && window.matchMedia('(prefers-color-scheme: light)').matches ? 'soft-light' : 'soft-dark')
                : mode;
            document.documentElement.classList.toggle('theme-light', efetivo === 'light' || efetivo === 'soft-light');
            document.documentElement.classList.toggle('theme-soft-light', efetivo === 'soft-light');
            document.documentElement.classList.toggle('theme-soft-dark', efetivo === 'soft-dark');
            if (chartNos) carregarDashboard();
            if (!document.getElementById('view-layout').classList.contains('hidden')) desenharLayout();
        }

        // Detecta preferência salva
        const savedTheme = localStorage.getItem('theme_preference') || 'auto';
        setTheme(savedTheme);

        const portaApi = document.getElementById('porta-api');
        if (portaApi) portaApi.textContent = location.port || '8080';

        // Rótulos acessíveis para os sliders da barra lateral
        document.querySelectorAll('#sidebar input[type="range"]').forEach((el) => {
            if (el.getAttribute('aria-label')) return;
            const rotulo = el.parentElement?.querySelector('span')?.textContent?.trim();
            if (rotulo) el.setAttribute('aria-label', rotulo.replace(/\s*:$/, ''));
        });

        // ── TRILHA DIDÁTICA ─────────────────────────────────────────────────
        let trilhaModulosCache = [];
        let trilhaModuloAtual = null;
        let trilhaRespostasAtuais = {};
        let trilhaRespostasPorModulo = {};

        async function carregarTrilha() {
            const topico = document.getElementById('trilha-filtro-topico').value;
            const url = topico ? `/api/trilha/modulos?topico=${encodeURIComponent(topico)}` : '/api/trilha/modulos';
            const r = await fetch(url);
            const data = await r.json();
            trilhaModulosCache = data.modulos || [];
            renderizarTrilha(trilhaModulosCache);
        }

        function filtrarTrilha() {
            carregarTrilha();
        }

        function renderizarTrilha(modulos) {
            const cont = document.getElementById('trilha-modulos-lista');
            cont.innerHTML = '';
            if (!modulos.length) {
                cont.innerHTML = '<div class="text-xs text-slate-400">Nenhum módulo encontrado.</div>';
                return;
            }
            modulos.forEach(m => {
                const cenario = m.cenario_relacionado_id ? `🔗 Cenário: ${m.cenario_relacionado_id}` : '';
                const card = document.createElement('div');
                card.className = 'card p-4 text-xs';
                card.innerHTML = `
                    <div class="flex justify-between items-start mb-2">
                        <div>
                            <div class="text-[10px] uppercase tracking-wider text-slate-400 font-bold">${m.topico}</div>
                            <h4 class="text-sm font-bold text-white">${m.titulo}</h4>
                        </div>
                        <div class="flex gap-2">
                            <button onclick="abrirSlidesTrilha('${m.id}')" class="bg-slate-700 hover:bg-slate-600 text-white px-3 py-1.5 rounded font-bold text-xs shadow">📽️ Apresentação</button>
                            <button onclick="abrirQuizTrilha('${m.id}')" class="bg-emerald-600 hover:bg-emerald-500 text-white px-3 py-1.5 rounded font-bold text-xs shadow">Iniciar Quiz</button>
                        </div>
                    </div>
                    <p class="text-slate-300 mb-2">${m.objetivo}</p>
                    <div class="text-[11px] text-slate-400 mb-2">${m.conceitos.length} conceitos · ${m.quiz.length} perguntas ${cenario ? '· ' + cenario : ''}</div>
                    <details class="text-xs">
                        <summary class="cursor-pointer text-slate-400 hover:text-white font-semibold">Ver conceitos</summary>
                        <ul class="mt-2 space-y-1 text-slate-300 list-disc list-inside">${m.conceitos.map(c => `<li>${c}</li>`).join('')}</ul>
                    </details>
                `;
                cont.appendChild(card);
            });
        }

        let trilhaSlides = [];
        let trilhaSlideIdx = 0;
        let trilhaSlidesModuloId = null;
        let narracaoTrilha = null;
        let narracaoAtiva = false;
        let audioNarracao = null;
        let narracaoToken = 0;
        let vozesPtBr = [];
        let vozEscolhida = null;
        let visemasTrilha = null;
        let visemasSlide = [];

        function suportaNarracao() {
            return 'speechSynthesis' in window && 'SpeechSynthesisUtterance' in window;
        }

        async function carregarNarracao() {
            if (narracaoTrilha) return narracaoTrilha;
            try {
                const r = await fetch('/slides/narracao.json');
                narracaoTrilha = r.ok ? await r.json() : {};
            } catch (erro) {
                narracaoTrilha = {};
            }
            return narracaoTrilha;
        }

        async function carregarVisemas() {
            if (visemasTrilha) return visemasTrilha;
            try {
                const r = await fetch('/slides/visemas.json');
                visemasTrilha = r.ok ? await r.json() : {};
            } catch (erro) {
                visemasTrilha = {};
            }
            return visemasTrilha;
        }

        function textoNarracaoAtual() {
            const lista = narracaoTrilha && narracaoTrilha[trilhaSlidesModuloId];
            return (lista && lista[trilhaSlideIdx]) || `Slide ${trilhaSlideIdx + 1} da apresentação.`;
        }

        function atualizarTextoNarracao() {
            const el = document.getElementById('trilha-narracao-texto');
            if (el) el.innerText = textoNarracaoAtual();
        }

        function popularVozes() {
            if (!suportaNarracao()) return;
            const todas = speechSynthesis.getVoices().filter(v => (v.lang || '').toLowerCase().startsWith('pt'));
            const peso = (v) => {
                const nome = (v.name || '').toLowerCase();
                if (nome.includes('google')) return 0;
                if (nome.includes('luciana') || nome.includes('joana') || nome.includes('francisca')) return 1;
                if ((v.lang || '').toLowerCase() === 'pt-br') return 2;
                return 3;
            };
            vozesPtBr = todas.sort((a, b) => peso(a) - peso(b));
            const sel = document.getElementById('narradora-voz');
            if (!sel) return;
            sel.innerHTML = '';
            if (!vozesPtBr.length) {
                const opt = document.createElement('option');
                opt.value = '';
                opt.textContent = 'Voz padrão do navegador';
                sel.appendChild(opt);
                vozEscolhida = null;
                return;
            }
            vozesPtBr.forEach((v, i) => {
                const opt = document.createElement('option');
                opt.value = String(i);
                opt.textContent = `${v.name} (${v.lang})`;
                sel.appendChild(opt);
            });
            vozEscolhida = vozesPtBr[0];
        }

        function selecionarVoz(indice) {
            const i = Number(indice);
            vozEscolhida = Number.isInteger(i) && vozesPtBr[i] ? vozesPtBr[i] : null;
        }

        function definirStatusNarradora(texto, falando) {
            const status = document.getElementById('narradora-status');
            const avatar = document.getElementById('narradora');
            if (status) status.innerText = texto;
            if (avatar) avatar.classList.toggle('falando', !!falando);
        }

        const BOCAS = {
            M: { aberto: 0.04, largura: 0.55, curva: 0.10 },
            A: { aberto: 1.00, largura: 0.95, curva: 0.00 },
            E: { aberto: 0.55, largura: 1.15, curva: 0.08 },
            I: { aberto: 0.28, largura: 1.10, curva: 0.05 },
            O: { aberto: 0.85, largura: 0.68, curva: 0.00 },
            U: { aberto: 0.55, largura: 0.52, curva: 0.00 },
            F: { aberto: 0.16, largura: 0.95, curva: 0.06 },
            L: { aberto: 0.60, largura: 0.88, curva: 0.05 },
            S: { aberto: 0.20, largura: 0.78, curva: 0.05 },
            R: { aberto: 0.32, largura: 0.82, curva: 0.04 },
            SH: { aberto: 0.42, largura: 0.90, curva: 0.00 },
            K: { aberto: 0.50, largura: 0.82, curva: 0.00 },
            G: { aberto: 0.50, largura: 0.82, curva: 0.00 }
        };

        let anguloAtual = 'frente';
        let piscando = false;
        let piscadaTimer = null;
        let viradaTimer = null;
        let viradaTimeout = null;
        let bocaTimer = null;

        function avatarSrc() {
            return `/slides/narradora/luma_${anguloAtual}${piscando ? '_piscando' : ''}.png`;
        }

        function atualizarAvatar() {
            const wrap = document.querySelector('#narradora .avatar-luma');
            const img = document.getElementById('luma-img');
            if (!wrap || !img) return;
            wrap.dataset.angulo = anguloAtual;
            img.src = avatarSrc();
        }

        function agendarPiscada() {
            piscadaTimer = setTimeout(() => {
                piscando = true;
                atualizarAvatar();
                setTimeout(() => {
                    piscando = false;
                    atualizarAvatar();
                    if (Math.random() < 0.16) {
                        setTimeout(() => {
                            piscando = true;
                            atualizarAvatar();
                            setTimeout(() => { piscando = false; atualizarAvatar(); }, 110);
                        }, 170);
                    }
                    agendarPiscada();
                }, 120);
            }, 2200 + Math.random() * 2200);
        }

        function iniciarPiscada() {
            if (piscadaTimer) return;
            agendarPiscada();
        }

        function pararPiscada() {
            if (piscadaTimer) clearTimeout(piscadaTimer);
            piscadaTimer = null;
            piscando = false;
            atualizarAvatar();
        }

        function iniciarViradas() {
            if (viradaTimer) return;
            viradaTimer = setInterval(() => {
                anguloAtual = Math.random() < 0.5 ? 'esquerda' : 'direita';
                atualizarAvatar();
                viradaTimeout = setTimeout(() => {
                    anguloAtual = 'frente';
                    atualizarAvatar();
                }, 2800);
            }, 9000);
        }

        function pararViradas() {
            if (viradaTimer) clearInterval(viradaTimer);
            if (viradaTimeout) clearTimeout(viradaTimeout);
            viradaTimer = null;
            viradaTimeout = null;
            anguloAtual = 'frente';
            atualizarAvatar();
        }

        let bocaAtual = { aberto: 0.04, largura: 0.55, curva: 0.10 };
        let bocaAlvo = { aberto: 0.04, largura: 0.55, curva: 0.10 };
        let bocaRaf = null;
        let bocaAtiva = false;

        function visemeAlvo(v) {
            return BOCAS[v] || BOCAS.M;
        }

        function desenharBoca(p) {
            const path = document.getElementById('boca-viseme');
            if (!path) return;
            const cx = 50, cy = 26;
            const meia = 11 + 16 * p.largura;
            const cima = 2 + 12 * p.aberto;
            const baixo = 3 + 17 * p.aberto;
            const d = [
                `M ${cx - meia} ${cy}`,
                `C ${cx - meia} ${cy - cima}, ${cx + meia} ${cy - cima}, ${cx + meia} ${cy}`,
                `C ${cx + meia} ${cy + baixo}, ${cx - meia} ${cy + baixo}, ${cx - meia} ${cy}`,
                'Z'
            ].join(' ');
            path.setAttribute('d', d);
        }

        function animarBoca() {
            if (!bocaAtiva) return;
            const suavidade = 0.22;
            for (const chave of ['aberto', 'largura', 'curva']) {
                bocaAtual[chave] += (bocaAlvo[chave] - bocaAtual[chave]) * suavidade;
            }
            desenharBoca(bocaAtual);
            bocaRaf = requestAnimationFrame(animarBoca);
        }

        function atualizarBoca(tempo) {
            let visema = 'M';
            for (const [ini, fim, v] of visemasSlide) {
                if (tempo >= ini && tempo < fim) { visema = v; break; }
                if (tempo < ini) break;
            }
            bocaAlvo = visemeAlvo(visema);
        }

        function iniciarBoca(audio) {
            pararBoca();
            const wrap = document.querySelector('#narradora .avatar-luma');
            if (wrap) wrap.classList.add('narrando');
            bocaAtiva = true;
            atualizarBoca(audio.currentTime || 0);
            bocaAtual = { ...bocaAlvo };
            desenharBoca(bocaAtual);
            bocaRaf = requestAnimationFrame(animarBoca);
        }

        function pararBoca() {
            bocaAtiva = false;
            if (bocaRaf) cancelAnimationFrame(bocaRaf);
            bocaRaf = null;
            const wrap = document.querySelector('#narradora .avatar-luma');
            if (wrap) wrap.classList.remove('narrando');
            bocaAlvo = { ...BOCAS.M };
            bocaAtual = { ...BOCAS.M };
            desenharBoca(bocaAtual);
        }

        function botaoNarracao(texto) {
            const botao = document.getElementById('btn-narrar');
            if (botao) botao.innerText = texto;
        }

        function pararAudioNarracao() {
            pararBoca();
            if (audioNarracao) {
                audioNarracao.pause();
                audioNarracao.currentTime = 0;
                audioNarracao = null;
                window.__audioNarradora = null;
            }
        }

        function concluirNarracao() {
            definirStatusNarradora('Narradora virtual', false);
            if (!narracaoAtiva) return;
            const automatico = document.getElementById('narracao-auto')?.checked;
            if (automatico && trilhaSlideIdx < trilhaSlides.length - 1) {
                trilhaSlideIdx += 1;
                renderizarSlideTrilha();
                setTimeout(() => { if (narracaoAtiva) narrarSlideAtual(); }, 450);
            } else {
                narracaoAtiva = false;
                pararAudioNarracao();
                botaoNarracao('▶ Ouvir narração');
                definirStatusNarradora('Fim da narração', false);
            }
        }

        function narrarComVozSintetica(token) {
            if (!suportaNarracao()) {
                definirStatusNarradora('Sem áudio disponível; leia o texto abaixo', false);
                narracaoAtiva = false;
                botaoNarracao('▶ Ouvir narração');
                return;
            }
            if (speechSynthesis.paused) speechSynthesis.resume();
            speechSynthesis.cancel();
            const fala = new SpeechSynthesisUtterance(textoNarracaoAtual());
            fala.lang = 'pt-BR';
            fala.rate = 0.98;
            fala.pitch = 1.06;
            fala.volume = 1.0;
            if (vozEscolhida) fala.voice = vozEscolhida;
            fala.onstart = () => {
                if (token !== narracaoToken) return;
                narracaoAtiva = true;
                definirStatusNarradora('Narrando…', true);
                botaoNarracao('⏸ Pausar');
            };
            fala.onend = () => {
                if (token !== narracaoToken) return;
                concluirNarracao();
            };
            fala.onerror = () => {
                if (token !== narracaoToken) return;
                definirStatusNarradora('Voz do navegador indisponível; use o texto abaixo', false);
                narracaoAtiva = false;
                botaoNarracao('▶ Ouvir narração');
            };
            window.__falaNarradora = fala;
            speechSynthesis.speak(fala);
        }

        function narrarSlideAtual() {
            if (!trilhaSlides.length) return;
            const token = ++narracaoToken;
            pararAudioNarracao();
            if (suportaNarracao()) speechSynthesis.cancel();
            atualizarTextoNarracao();
            const slide = trilhaSlides[trilhaSlideIdx];
            if (slide && slide.audio_url) {
                const audio = new Audio(slide.audio_url);
                audioNarracao = audio;
                window.__audioNarradora = audio;
                audio.preload = 'auto';
                audio.onplay = () => {
                    if (token !== narracaoToken) return;
                    narracaoAtiva = true;
                    definirStatusNarradora('Narrando…', true);
                    iniciarBoca(audio);
                    botaoNarracao('⏸ Pausar');
                };
                audio.onended = () => {
                    if (token !== narracaoToken) return;
                    pararBoca();
                    concluirNarracao();
                };
                audio.onerror = () => {
                    if (token !== narracaoToken) return;
                    pararBoca();
                    audioNarracao = null;
                    narrarComVozSintetica(token);
                };
                audio.play().catch(() => {
                    if (token !== narracaoToken) return;
                    audioNarracao = null;
                    narrarComVozSintetica(token);
                });
                return;
            }
            narrarComVozSintetica(token);
        }

        function alternarNarracao() {
            if (audioNarracao) {
                if (audioNarracao.paused) {
                    audioNarracao.play().then(() => {
                        definirStatusNarradora('Narrando…', true);
                        iniciarBoca(audioNarracao);
                        botaoNarracao('⏸ Pausar');
                    }).catch(() => narrarSlideAtual());
                } else {
                    audioNarracao.pause();
                    pararBoca();
                    botaoNarracao('▶ Continuar');
                    definirStatusNarradora('Narração pausada', false);
                }
                return;
            }
            if (!suportaNarracao() && !(trilhaSlides[trilhaSlideIdx] && trilhaSlides[trilhaSlideIdx].audio_url)) {
                definirStatusNarradora('Navegador sem suporte a voz', false);
                return;
            }
            if (suportaNarracao() && speechSynthesis.paused) {
                speechSynthesis.resume();
                botaoNarracao('⏸ Pausar');
                definirStatusNarradora('Narrando…', true);
                return;
            }
            if (suportaNarracao() && speechSynthesis.speaking) {
                speechSynthesis.pause();
                botaoNarracao('▶ Continuar');
                definirStatusNarradora('Narração pausada', false);
                return;
            }
            narracaoAtiva = true;
            narrarSlideAtual();
        }

        function pararNarracao() {
            narracaoToken += 1;
            narracaoAtiva = false;
            pararAudioNarracao();
            if (suportaNarracao()) speechSynthesis.cancel();
            botaoNarracao('▶ Ouvir narração');
            definirStatusNarradora('Narradora virtual', false);
        }

        async function abrirSlidesTrilha(moduloId) {
            const r = await fetch(`/api/trilha/modulos/${moduloId}/slides`);
            if (!r.ok) {
                alert('Não foi possível carregar a apresentação deste módulo.');
                return;
            }
            const data = await r.json();
            trilhaSlides = data.slides || [];
            trilhaSlideIdx = 0;
            trilhaSlidesModuloId = moduloId;
            await carregarNarracao();
            await carregarVisemas();
            document.getElementById('trilha-slides-titulo').innerText = `📽️ ${data.titulo} — apresentação`;
            document.getElementById('trilha-slides-painel').classList.remove('hidden');
            document.getElementById('narradora').classList.remove('oculta');
            atualizarAvatar();
            iniciarPiscada();
            iniciarViradas();
            fecharQuizTrilha();
            renderizarSlideTrilha();
            document.getElementById('trilha-slides-painel').scrollIntoView({ behavior: 'smooth' });
            if (suportaNarracao()) {
                popularVozes();
            }
            definirStatusNarradora('Pronta para narrar', false);
            botaoNarracao('▶ Ouvir narração');
        }

        function renderizarSlideTrilha() {
            if (!trilhaSlides.length) return;
            const slide = trilhaSlides[trilhaSlideIdx];
            const img = document.getElementById('trilha-slide-img');
            img.src = slide.url;
            img.alt = `Slide ${slide.pagina} de ${trilhaSlides.length}`;
            document.getElementById('trilha-slide-contador').innerText = `Slide ${slide.pagina} de ${trilhaSlides.length}`;
            document.getElementById('trilha-slide-link').href = slide.url;
            document.getElementById('trilha-slide-prev').disabled = trilhaSlideIdx === 0;
            document.getElementById('trilha-slide-next').disabled = trilhaSlideIdx === trilhaSlides.length - 1;
            const stem = (slide.arquivo || '').replace(/\.png$/i, '');
            visemasSlide = (visemasTrilha && visemasTrilha[trilhaSlidesModuloId] && visemasTrilha[trilhaSlidesModuloId][stem]) || [];
            pararBoca();
            atualizarTextoNarracao();
        }

        function slideTrilhaAnterior() {
            if (trilhaSlideIdx > 0) {
                trilhaSlideIdx -= 1;
                renderizarSlideTrilha();
                if (narracaoAtiva) narrarSlideAtual();
            }
        }

        function slideTrilhaProximo() {
            if (trilhaSlideIdx < trilhaSlides.length - 1) {
                trilhaSlideIdx += 1;
                renderizarSlideTrilha();
                if (narracaoAtiva) narrarSlideAtual();
            }
        }

        function fecharSlidesTrilha() {
            pararNarracao();
            document.getElementById('trilha-slides-painel').classList.add('hidden');
            document.getElementById('narradora').classList.add('oculta');
            pararBoca();
            pararPiscada();
            pararViradas();
            document.getElementById('trilha-slide-img').src = '';
            trilhaSlides = [];
            trilhaSlideIdx = 0;
            trilhaSlidesModuloId = null;
        }

        if (suportaNarracao()) {
            speechSynthesis.onvoiceschanged = popularVozes;
            popularVozes();
        }

        function abrirQuizTrilha(moduloId) {
            const m = trilhaModulosCache.find(x => x.id === moduloId);
            if (!m) return;
            fecharSlidesTrilha();
            trilhaModuloAtual = m;
            trilhaRespostasAtuais = { ...(trilhaRespostasPorModulo[moduloId] || {}) };

            document.getElementById('trilha-quiz-painel').classList.remove('hidden');
            document.getElementById('trilha-quiz-titulo').innerText = m.titulo;
            document.getElementById('trilha-quiz-resultado').classList.add('hidden');

            const cont = document.getElementById('trilha-quiz-conteudo');
            cont.innerHTML = '';
            m.quiz.forEach((q, idx) => {
                const div = document.createElement('div');
                div.className = 'bg-slate-900/60 p-3 rounded border border-slate-800';
                div.innerHTML = `
                    <div class="font-semibold text-slate-200 mb-2">${idx + 1}. ${q.pergunta}</div>
                    <div class="space-y-1">
                        ${q.opcoes.map((op, opIdx) => `
                            <label class="flex items-center gap-2 text-slate-300 cursor-pointer hover:text-white">
                                <input type="radio" name="trilha-q-${idx}" value="${opIdx}" onchange="trilhaRespostasAtuais[${idx}] = ${opIdx}" ${trilhaRespostasAtuais[idx] === opIdx ? 'checked' : ''} class="accent-emerald-500">
                                <span>${op}</span>
                            </label>
                        `).join('')}
                    </div>
                `;
                cont.appendChild(div);
            });
            document.getElementById('trilha-quiz-painel').scrollIntoView({ behavior: 'smooth' });
        }

        function fecharQuizTrilha() {
            document.getElementById('trilha-quiz-painel').classList.add('hidden');
            trilhaModuloAtual = null;
            trilhaRespostasAtuais = {};
        }

        async function submeterQuizTrilha() {
            if (!trilhaModuloAtual) return;
            trilhaRespostasPorModulo[trilhaModuloAtual.id] = { ...trilhaRespostasAtuais };
            const r = await fetch(`/api/trilha/modulos/${trilhaModuloAtual.id}/avaliar`, {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify({ respostas: trilhaRespostasAtuais })
            });
            const res = await r.json();
            const box = document.getElementById('trilha-quiz-resultado');
            box.classList.remove('hidden');
            box.className = `p-4 rounded-lg text-sm border space-y-2 ${res.aprovado ? 'bg-emerald-900/30 border-emerald-700' : 'bg-red-900/30 border-red-700'}`;
            box.innerHTML = `
                <div class="flex justify-between items-center">
                    <span class="font-bold text-white">Resultado: ${res.acertos}/${res.total} acertos (${res.score_pct.toFixed(1)}%)</span>
                    <span class="text-xs px-2 py-0.5 rounded font-bold ${res.aprovado ? 'bg-emerald-800 text-emerald-100' : 'bg-red-800 text-red-100'}">${res.aprovado ? 'APROVADO' : 'REPROVADO'}</span>
                </div>
                <div class="progress-bar-outer"><div class="progress-bar-inner ${res.aprovado ? 'bg-emerald-500' : 'bg-red-500'}" style="width:${res.score_pct}%;"></div></div>
                <div class="text-xs text-slate-300 mt-2 space-y-1">
                    ${res.detalhes.map(d => `<div><b>P${d.pergunta_idx + 1}:</b> ${d.acertou ? '✅' : '❌'} ${d.explicacao}</div>`).join('')}
                </div>
            `;
        }

        async function atualizarProgressoTrilha() {
            const r = await fetch('/api/trilha/progresso', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify({ respostas_por_modulo: trilhaRespostasPorModulo })
            });
            const p = await r.json();

            const card = document.getElementById('trilha-progresso-card');
            card.classList.remove('hidden');
            document.getElementById('tp-total').innerText = p.total_modulos;
            document.getElementById('tp-concluidos').innerText = p.concluidos;
            document.getElementById('tp-pct').innerText = p.pct_concluidos.toFixed(1) + '%';
            document.getElementById('tp-score').innerText = p.score_medio_pct.toFixed(1) + '%';
            document.getElementById('tp-bar').style.width = p.pct_concluidos + '%';
            document.getElementById('tp-modulos').innerHTML = p.modulos.map(m => {
                const iniciado = Object.prototype.hasOwnProperty.call(trilhaRespostasPorModulo, m.modulo_id);
                const status = iniciado ? `${m.score_pct.toFixed(0)}%` : 'Não iniciado';
                return `
                    <div class="flex justify-between p-2 bg-slate-800/60 rounded">
                        <span class="text-slate-300">${m.titulo}</span>
                        <span class="font-mono font-bold ${m.aprovado ? 'text-emerald-400' : 'text-slate-400'}">${m.aprovado ? '✅ ' : ''}${status}</span>
                    </div>
                `;
            }).join('');
        }

        // ── MODO AULA (Currículo) ───────────────────────────────────────────
        let curriculoCache = null;
        let aulaTrilhaAtual = localStorage.getItem('aula_trilha') || '';
        let aulaConcluidas = {};
        try {
            const salvas = JSON.parse(localStorage.getItem('aula_concluidas') || '{}');
            aulaConcluidas = (salvas && typeof salvas === 'object') ? salvas : {};
        } catch (erro) {
            aulaConcluidas = {};
        }

        async function carregarCurriculo() {
            if (curriculoCache) return curriculoCache;
            const r = await fetch('/api/curriculo');
            curriculoCache = await r.json();
            const ids = curriculoCache.trilhas.map(t => t.id);
            if (ids.indexOf(aulaTrilhaAtual) === -1) {
                aulaTrilhaAtual = ids.length ? ids[0] : '';
                localStorage.setItem('aula_trilha', aulaTrilhaAtual);
            }
            return curriculoCache;
        }

        async function alternarPainelAula() {
            const painel = document.getElementById('painel-aula');
            const backdrop = document.getElementById('aula-backdrop');
            const abrir = painel.classList.contains('hidden');
            painel.classList.toggle('hidden', !abrir);
            if (backdrop) backdrop.classList.toggle('hidden', !abrir);
            if (abrir) {
                await carregarCurriculo();
                renderizarPainelAula();
            }
        }

        function fecharPainelAula() {
            document.getElementById('painel-aula')?.classList.add('hidden');
            document.getElementById('aula-backdrop')?.classList.add('hidden');
        }

        function selecionarTrilhaAula(id) {
            aulaTrilhaAtual = id;
            localStorage.setItem('aula_trilha', id);
            renderizarPainelAula();
        }

        function atualizarProgressoAula() {
            if (!curriculoCache) return;
            const trilha = curriculoCache.trilhas.find(t => t.id === aulaTrilhaAtual);
            if (!trilha) return;
            const total = trilha.modulos.length;
            const concluidos = trilha.modulos.filter(m => aulaConcluidas[m.id]).length;
            document.getElementById('aula-progresso-texto').innerText = concluidos + '/' + total + ' módulos concluídos — ' + trilha.nome;
            document.getElementById('aula-progresso-barra').style.width = (total ? Math.round(100 * concluidos / total) : 0) + '%';
        }

        function renderizarPainelAula() {
            if (!curriculoCache) return;
            const contTrilhas = document.getElementById('aula-trilhas-botoes');
            contTrilhas.innerHTML = '';
            curriculoCache.trilhas.forEach(t => {
                const ativa = t.id === aulaTrilhaAtual;
                const corChip = t.estado === 'ativa' ? 'bg-emerald-800 text-emerald-100' : 'bg-amber-800 text-amber-100';
                const btn = document.createElement('button');
                btn.className = 'block w-full text-left p-2.5 rounded-lg border ' + (ativa ? 'border-emerald-500 bg-slate-800/90' : 'border-slate-700 bg-slate-800/60') + ' hover:border-slate-500 transition';
                btn.onclick = function() { selecionarTrilhaAula(t.id); };
                btn.innerHTML = '<div class="flex justify-between items-center gap-2">'
                    + '<span class="font-bold text-slate-200">' + t.id + ' · ' + t.nome + '</span>'
                    + '<span class="px-1.5 py-0.5 rounded text-[10px] font-bold shrink-0 ' + corChip + '">' + t.estado + '</span>'
                    + '</div>'
                    + '<div class="text-[11px] text-slate-400 mt-1">' + t.publico + ' · ' + t.carga_horas + 'h · ' + t.modulos.length + ' módulos</div>';
                contTrilhas.appendChild(btn);
            });

            const trilha = curriculoCache.trilhas.find(t => t.id === aulaTrilhaAtual);
            const cont = document.getElementById('aula-modulos-lista');
            cont.innerHTML = '';
            if (!trilha) return;
            trilha.modulos.forEach(m => {
                const concluido = !!aulaConcluidas[m.id];
                const planejado = !m.curso;
                const corChip = planejado ? 'bg-amber-800 text-amber-100' : 'bg-emerald-800 text-emerald-100';
                const chipEstado = planejado ? 'planejada' : 'ativa';

                let refs = '<div class="text-[11px] text-slate-400 mt-1">Livro: ' + m.livro + '</div>';
                refs += '<div class="text-[11px] text-slate-400">App Python: ' + m.app_python + '</div>';
                if (m.curso) refs += '<div class="text-[11px] text-slate-400">Curso: ' + m.curso + '</div>';
                if (m.app_rust_rotas && m.app_rust_rotas.length) {
                    refs += '<div class="text-[11px] text-slate-500 mt-1">Rotas: ' + m.app_rust_rotas.join(', ') + '</div>';
                }

                const btnAbrir = m.app_rust_aba
                    ? '<button onclick="abrirModuloNoApp(\'' + m.id + '\')" class="bg-emerald-600 hover:bg-emerald-500 text-white px-2 py-1 rounded font-bold text-[11px] shadow">Abrir no app</button>'
                    : '';

                const card = document.createElement('div');
                card.id = 'aula-card-' + m.id;
                card.className = 'p-3 rounded-lg border border-slate-700 bg-slate-800/60' + (concluido ? ' opacity-60' : '');
                card.innerHTML = '<div class="flex justify-between items-start gap-2">'
                    + '<h4 class="text-sm font-bold text-slate-200">' + m.titulo + '</h4>'
                    + '<span class="px-1.5 py-0.5 rounded text-[10px] font-bold shrink-0 ' + corChip + '">' + chipEstado + '</span>'
                    + '</div>'
                    + '<p class="text-slate-300 mt-1">' + m.resumo + '</p>'
                    + refs
                    + '<div class="flex items-center justify-between gap-2 mt-2 pt-2 border-t border-slate-700">'
                    + '<label class="flex items-center gap-1.5 text-slate-300 cursor-pointer hover:text-white">'
                    + '<input type="checkbox" ' + (concluido ? 'checked ' : '') + 'onchange="alternarModuloConcluido(\'' + m.id + '\', this)" class="accent-emerald-500"> Concluído'
                    + '</label>'
                    + btnAbrir
                    + '</div>'
                    + '<div class="text-[11px] text-slate-500 mt-1.5">Critério: ' + m.criterio + '</div>';
                cont.appendChild(card);
            });
            atualizarProgressoAula();
        }

        function alternarModuloConcluido(id, checkbox) {
            if (checkbox.checked) {
                aulaConcluidas[id] = true;
            } else {
                delete aulaConcluidas[id];
            }
            localStorage.setItem('aula_concluidas', JSON.stringify(aulaConcluidas));
            const cartao = document.getElementById('aula-card-' + id);
            if (cartao) cartao.classList.toggle('opacity-60', checkbox.checked);
            atualizarProgressoAula();
        }

        function abrirModuloNoApp(id) {
            if (!curriculoCache) return;
            let modulo = null;
            curriculoCache.trilhas.forEach(t => {
                const achado = t.modulos.find(m => m.id === id);
                if (achado) modulo = achado;
            });
            if (!modulo) return;
            if (modulo.app_rust_aba) setTab(modulo.app_rust_aba);
            if (modulo.app_rust_fase) irParaFase(modulo.app_rust_fase);
        }

        // Relógio e Inicialização
        const atualizarRelogio = () => {
            document.getElementById('clock-display').innerText = new Date().toLocaleString('pt-BR');
        };
        atualizarRelogio();
        setInterval(atualizarRelogio, 1000);

        setTab('dashboard');
        carregarOpcoesCatalogo();
    </script>
</body>
</html>
"#,
    )
}
