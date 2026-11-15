//! Trilha didática de anatomia e diagnóstico causal para compressores de parafuso oil-free.
//!
//! Conteúdo educativo e quizzes de múltipla escolha voltados a operadores e técnicos de
//! manutenção. Não simula física nova: a parte prática usa os cenários de falha já
//! implementados em `treinamento`.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Pergunta de múltipla escolha de um módulo didático.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PerguntaQuiz {
    pub pergunta: String,
    pub opcoes: Vec<String>,
    /// Índice da opção correta em `opcoes`.
    pub resposta_correta: usize,
    pub explicacao: String,
}

/// Módulo didático da trilha de anatomia e diagnóstico.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ModuloDidatico {
    pub id: String,
    pub titulo: String,
    pub topico: String,
    pub objetivo: String,
    pub conceitos: Vec<String>,
    /// Id do cenário relacionado em `treinamento::catalogo_falhas`.
    pub cenario_relacionado_id: Option<String>,
    pub quiz: Vec<PerguntaQuiz>,
}

fn build_trilha() -> Vec<ModuloDidatico> {
    vec![
        ModuloDidatico {
            id: "anatomia_rotores".to_string(),
            titulo: "Anatomia dos Rotores de Parafuso Oil-Free".to_string(),
            topico: "anatomia".to_string(),
            objetivo: (
                "Reconhecer o par de rotores macho-fêmea, a função do envelope conjugado \
                 e a diferença entre compressão por volumes escalonados em parafuso duplo."
            ).to_string(),
            conceitos: vec![
                "O rotor macho (masculino) tem lóbulos convexos e é tipicamente acionado pelo motor.".to_string(),
                "O rotor fêmea (feminino) tem cavidades correspondentes e gira em sentido oposto, sincronizado por engrenagens de sincronismo — não há contato metal-metal entre os rotores.".to_string(),
                "A câmara de compressão é delimitada pelo perfil dos rotores e pela carcaça; o selo é feito por folgas projetadas, não por óleo de lubrificação.".to_string(),
                "No estágio LP o ar é comprimido da pressão atmosférica até uma pressão intermediária; no estágio HP a compressão prossegue até a pressão final da rede.".to_string(),
                "A folga relativa δ/L é o parâmetro-chave de desgaste: quando cresce, aumenta a recirculação interna e cai a eficiência volumétrica (Eq. 9.3).".to_string(),
            ],
            cenario_relacionado_id: Some("folga_lp".to_string()),
            quiz: vec![
                PerguntaQuiz {
                    pergunta: "Por que o compressor de parafuso oil-free não usa óleo para selar os rotores?".to_string(),
                    opcoes: vec![
                        "Porque o óleo aquece demais e queima no contato.".to_string(),
                        "Porque o selo é feito por folgas geométricas projetadas entre os perfis conjugados.".to_string(),
                        "Porque os rotores giram a velocidade muito baixa para formar filme de óleo.".to_string(),
                        "Porque o ar comprimido dissolveria o óleo e contaminaria o sistema.".to_string(),
                    ],
                    resposta_correta: 1,
                    explicacao: (
                        "Em oil-free o selo é geométrico: as folgas entre macho, fêmea e carcaça são \
                         suficientemente pequenas para limitar a fuga interna, mas grandes o bastante \
                         para evitar contato. Óleo só existe na gearbox/mancais, isolado do ar processo."
                    ).to_string(),
                },
                PerguntaQuiz {
                    pergunta: "O que acontece com a eficiência volumétrica quando as folgas dos rotores aumentam?".to_string(),
                    opcoes: vec![
                        "Aumenta, porque o ar circula melhor entre as câmaras.".to_string(),
                        "Diminui, porque parte do ar comprimido recircula para a sucção (Eq. 9.3).".to_string(),
                        "Não muda, pois a folga é compensada pela rotação do rotor.".to_string(),
                        "Diminui apenas no estágio HP, porque o LP trabalha com baixa pressão.".to_string(),
                    ],
                    resposta_correta: 1,
                    explicacao: (
                        "A Eq. 9.3 diz η_v = 1 − K·(δ/L)·√(P2/P1). Folgas maiores aumentam a recirculação \
                         de ar quente da descarga para a sucção, reduzindo a vazão efetiva e aquecendo a admissão."
                    ).to_string(),
                },
            ],
        },
        ModuloDidatico {
            id: "sincronismo_engrenagens".to_string(),
            titulo: "Engrenagens de Sincronismo e Transmissão".to_string(),
            topico: "anatomia".to_string(),
            objetivo: (
                "Entender a função das engrenagens de sincronismo, os riscos de folga/backlash \
                 e como a vibração e a temperatura de óleo indicam degradação mecânica."
            ).to_string(),
            conceitos: vec![
                "As engrenagens de sincronismo mantêm a relação de fase entre macho e fêmea; qualquer desgaste ou quebra de dente gera impacto e desalinhamento de perfil.".to_string(),
                "O atrito parasita nos mancais e engrenagens consome potência sem produzir ar comprimido, elevando o SPC e a temperatura de retorno de óleo.".to_string(),
                "O simulador não decompõe a gearbox em cada dente, mas representa o efeito agregado pela eficiência mecânica η_mec e pela perda combinada VSD+gearbox no hood.".to_string(),
                "A tensão de flexão na raiz do dente (σ_b) é usada no prognóstico de fadiga (Cap. 19).".to_string(),
            ],
            cenario_relacionado_id: Some("desgaste_mancais".to_string()),
            quiz: vec![
                PerguntaQuiz {
                    pergunta: "Qual é a principal função das engrenagens de sincronismo no compressor de parafuso?".to_string(),
                    opcoes: vec![
                        "Aumentar a razão de compressão total do trem.".to_string(),
                        "Manter o rotor macho e o rotor fêmea em fase angular fixa, sem contato entre eles.".to_string(),
                        "Resfriar o óleo da caixa de engrenagens durante a partida.".to_string(),
                        "Compensar folgas térmicas do rotor em regime permanente.".to_string(),
                    ],
                    resposta_correta: 1,
                    explicacao: (
                        "A sincronização angular garante que os perfis dos rotores escorreguem um sobre o \
                         outro sem encostar. Se uma engrenagem perde dentes ou folga excessiva, o perfil \
                         sai de fase e pode haver contato catastrófico."
                    ).to_string(),
                },
                PerguntaQuiz {
                    pergunta: "Quais sintomas costumam indicar desgaste de mancais/engrenagens no dia a dia?".to_string(),
                    opcoes: vec![
                        "Queda da temperatura de descarga do LP e redução da corrente elétrica.".to_string(),
                        "Aumento do SPC, temperatura de óleo de retorno e severidade vibratória global.".to_string(),
                        "Queda do ponto de orvalho do secador PSA e aumento da vazão de purga.".to_string(),
                        "Redução da pressão no vaso pulmão mesmo com a unidade parada.".to_string(),
                    ],
                    resposta_correta: 1,
                    explicacao: (
                        "Perdas mecânicas aumentam o torque necessário para a mesma vazão (mais corrente), \
                         aquecem o óleo e elevam a vibração. São indicadores agregados, já que o app não \
                         resolve cada dente individualmente."
                    ).to_string(),
                },
            ],
        },
        ModuloDidatico {
            id: "estagios_lp_hp".to_string(),
            titulo: "Estágios LP e HP: Caminho do Ar".to_string(),
            topico: "operacao".to_string(),
            objetivo: (
                "Acompanhar o ar desde a admissão filtrada, passando pela compressão LP, \
                 resfriamento intermediário e compressão HP, até a entrega à rede."
            ).to_string(),
            conceitos: vec![
                "Ponto A: painel elétrico/MCC (tensão, corrente, frequência VSD).".to_string(),
                "Ponto B: transmissão/gearbox (RPM, torque, vibração, tensão no dente).".to_string(),
                "Ponto C: estágio LP — admissão atmosférica pós-filtro e primeira compressão.".to_string(),
                "Ponto D/E: intercooler — resfriamento intermediário que reduz o trabalho do HP.".to_string(),
                "Ponto F: estágio HP — compressão até a pressão final da planta.".to_string(),
                "Ponto G/H: aftercooler, separador e secador PSA — tratamento e qualidade do ar.".to_string(),
                "Ponto I: vaso pulmão/rede — acumulação e distribuição para os consumidores.".to_string(),
            ],
            cenario_relacionado_id: Some("fouling_intercooler".to_string()),
            quiz: vec![
                PerguntaQuiz {
                    pergunta: "Por que o intercooler entre o LP e o HP é essencial para a eficiência?".to_string(),
                    opcoes: vec![
                        "Porque aumenta a pressão de sucção do HP sem consumir energia.".to_string(),
                        "Porque resfria o ar entre os estágios, reduzindo o volume específico e o trabalho do HP.".to_string(),
                        "Porque remove 100% da umidade do ar antes do HP.".to_string(),
                        "Porque evita que o filtro de admissão seja aspirado pelo LP.".to_string(),
                    ],
                    resposta_correta: 1,
                    explicacao: (
                        "Quanto menor a temperatura de admissão do HP, menor o volume específico do ar \
                         e menor o trabalho de compressão. Fouling no intercooler eleva T_HP,in e penaliza \
                         o consumo de energia (Eq. 10.4)."
                    ).to_string(),
                },
                PerguntaQuiz {
                    pergunta: "Como diferenciar, na prática, fouling do intercooler de offloading térmico da água?".to_string(),
                    opcoes: vec![
                        "No fouling a efetividade térmica cai mesmo com T_w,in normal; no offloading T_w,in sobe e ε se mantém.".to_string(),
                        "Não há diferença prática: ambos elevam T_HP,in da mesma forma.".to_string(),
                        "O offloading sempre reduz a pressão de sucção do LP, enquanto o fouling não.".to_string(),
                        "Fouling é detectado pela vibração do ventilador; offloading pelo ponto de orvalho.".to_string(),
                    ],
                    resposta_correta: 0,
                    explicacao: (
                        "Fouling acrescenta resistência térmica no trocador, logo ε cai com T_w,in estável. \
                         Offloading eleva T_w,in pela rede externa, mas a efetividade do próprio trocador \
                         permanece a mesma."
                    ).to_string(),
                },
            ],
        },
        ModuloDidatico {
            id: "secador_psa".to_string(),
            titulo: "Secador PSA e Qualidade do Ar Comprimido".to_string(),
            topico: "operacao".to_string(),
            objetivo: (
                "Compreender o funcionamento do secador por adsorção (PSA) com torres em rodízio, \
                 o significado do ponto de orvalho sob pressão (PDP) e os limites da ISO 8573-1."
            ).to_string(),
            conceitos: vec![
                "O secador PSA usa adsorção em leito dessecante para remover vapor d'água do ar comprimido.".to_string(),
                "Torres alternam entre adsorção (produção de ar seco), regeneração (aquecimento + purga) e resfriamento (standby térmico).".to_string(),
                "O PDP é a temperatura em que o vapor começa a condensar à pressão de trabalho; Classe 2 da ISO 8573-1 exige PDP ≤ −40 °C.".to_string(),
                "Breakthrough ocorre quando o leito satura e o vapor passa sem ser adsorvido; aumenta o erro de reconstrução do VAE e eleva o PDP.".to_string(),
                "Colmatagem do leito eleva a perda de carga e reduz o HI_des (Eq. 15.14).".to_string(),
            ],
            cenario_relacionado_id: Some("psa_breakthrough".to_string()),
            quiz: vec![
                PerguntaQuiz {
                    pergunta: "O que indica que o leito dessecante está em breakthrough?".to_string(),
                    opcoes: vec![
                        "Queda da pressão de descarga do HP abaixo do nominal.".to_string(),
                        "Elevação do PDP acima do limite de classe e aumento do erro de reconstrução do VAE.".to_string(),
                        "Aumento da rotação do motor e redução da corrente elétrica.".to_string(),
                        "Queda da temperatura ambiente ao redor do secador.".to_string(),
                    ],
                    resposta_correta: 1,
                    explicacao: (
                        "Breakthrough é saturação do dessecante: o vapor escapa e o PDP sobe. Como a \
                         máquina mecânica pode estar normal, o VAE é útil para detectar o padrão gradual."
                    ).to_string(),
                },
                PerguntaQuiz {
                    pergunta: "Qual ação correta ao identificar colmatagem excessiva do leito PSA?".to_string(),
                    opcoes: vec![
                        "Aumentar a vazão de purga para compensar a perda de carga.".to_string(),
                        "Despressurizar a torre, tamisar o dessecante e substituir cargas pulverizadas.".to_string(),
                        "Elevar a temperatura de regeneração até queimar os contaminantes.".to_string(),
                        "Reduzir a pressão de trabalho da planta para diminuir o ΔP.".to_string(),
                    ],
                    resposta_correta: 1,
                    explicacao: (
                        "Colmatagem por poeira/finos aumenta ΔP e pode canalizar o fluxo. A ação prescritiva \
                         é manutenção do leito, não compensação operacional que pode agravar o problema."
                    ).to_string(),
                },
            ],
        },
        ModuloDidatico {
            id: "diagnostico_causal".to_string(),
            titulo: "Diagnóstico Causal: Ligando Sintomas a Causas".to_string(),
            topico: "diagnostico".to_string(),
            objetivo: (
                "Treinar a leitura cruzada de tags PI para separar causa-raiz de efeitos em cascata, \
                 usando os mecanismos de falha já catalogados."
            ).to_string(),
            conceitos: vec![
                "Um único sintoma raramente é suficiente: é preciso cruzar tags de subsistemas diferentes.".to_string(),
                "Folga LP: T_d,LP sobe suavemente, corrente sobe, eficiência volumétrica cai — mas a vibração pode permanecer subliminar.".to_string(),
                "Fouling intercooler: T_HP,in sobe com T_w,in normal; ε cai e SPC aumenta.".to_string(),
                "Filtro obstruído: ΔP_filtro sobe, P_sucção cai, vazão cai e π efetivo aumenta.".to_string(),
                "PSV vazando: dP/dt do vaso cai, SPC sobe e a unidade não mantém pressão de pico.".to_string(),
            ],
            cenario_relacionado_id: None,
            quiz: vec![
                PerguntaQuiz {
                    pergunta: (
                        "Um operador observa: LP_TDISC subindo, ELE_I subindo, mas MEC_VIB_RMS quase normal. \
                         Qual causa-raiz é mais consistente?"
                    ).to_string(),
                    opcoes: vec![
                        "Quebra de dente de engrenagem de sincronismo.".to_string(),
                        "Desgaste de folgas nos rotores do estágio LP.".to_string(),
                        "Vazamento crítico no header de distribuição.".to_string(),
                        "Breakthrough do secador PSA.".to_string(),
                    ],
                    resposta_correta: 1,
                    explicacao: (
                        "Folga LP aumenta a recirculação interna (mais corrente para a mesma vazão) e \
                         aquece a admissão por pré-aquecimento. Nos estágios iniciais a vibração mecânica \
                         pode não ser expressiva, exigindo EKF para detectar δ/L."
                    ).to_string(),
                },
                PerguntaQuiz {
                    pergunta: (
                        "A pressão do vaso pulmão cai mesmo com o compressor carregado, o SPC está alto \
                         e há ruído contínuo no ramal de alívio. Qual a causa mais provável?"
                    ).to_string(),
                    opcoes: vec![
                        "PSV parcialmente aberta/vazando.".to_string(),
                        "Filtro de admissão saturado.".to_string(),
                        "Offloading térmico da água de resfriamento.".to_string(),
                        "Motor com escorregamento elevado.".to_string(),
                    ],
                    resposta_correta: 0,
                    explicacao: (
                        "PSV vazando descarrega ar comprimido para a atmosfera (ruído no alívio), aumenta \
                         o consumo específico e impede que o vaso atinja a pressão de corte."
                    ).to_string(),
                },
            ],
        },
    ]
}

/// Trilha completa de anatomia e diagnóstico.
///
/// Usa `lazy_static` não é necessário: a trilha é construída uma vez por chamada,
/// mas como é uma constante de dados estáticos, mantemos a referência estática.
pub fn trilha_anatomia_diagnostico() -> &'static [ModuloDidatico] {
    use std::sync::OnceLock;
    static TRILHA: OnceLock<Vec<ModuloDidatico>> = OnceLock::new();
    TRILHA.get_or_init(build_trilha)
}

/// Erros do módulo de trilha didática.
#[derive(Debug, Clone, thiserror::Error)]
pub enum TrilhaError {
    #[error("Módulo '{0}' não encontrado.")]
    ModuloNaoEncontrado(String),
}

/// Detalhamento de uma resposta de quiz.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DetalheResposta {
    pub pergunta_idx: usize,
    pub escolha: i32,
    pub correta: usize,
    pub acertou: bool,
    pub explicacao: String,
}

/// Resultado da avaliação de um quiz de módulo.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AvaliacaoQuiz {
    pub modulo_id: String,
    pub titulo: String,
    pub score_pct: f64,
    pub acertos: usize,
    pub total: usize,
    pub aprovado: bool,
    pub detalhes: Vec<DetalheResposta>,
}

/// Progresso de um módulo individual.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ResultadoModuloProgresso {
    pub modulo_id: String,
    pub titulo: String,
    pub score_pct: f64,
    pub acertos: usize,
    pub total: usize,
    pub aprovado: bool,
}

/// Progresso geral da trilha.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProgressoTrilha {
    pub total_modulos: usize,
    pub concluidos: usize,
    pub pct_concluidos: f64,
    pub score_medio_pct: f64,
    pub modulos: Vec<ResultadoModuloProgresso>,
}

/// Retorna os módulos da trilha, opcionalmente filtrados por tópico.
pub fn listar_modulos(topico: Option<&str>) -> Vec<&'static ModuloDidatico> {
    let trilha = trilha_anatomia_diagnostico();
    match topico {
        Some(t) => trilha.iter().filter(|m| m.topico == t).collect(),
        None => trilha.iter().collect(),
    }
}

/// Localiza um módulo pelo id.
pub fn obter_modulo(modulo_id: &str) -> Option<&'static ModuloDidatico> {
    trilha_anatomia_diagnostico().iter().find(|m| m.id == modulo_id)
}

/// Avalia as respostas de um módulo.
///
/// `respostas` é um mapa `{indice_pergunta: indice_opcao_escolhida}`.
pub fn avaliar_respostas(
    modulo_id: &str,
    respostas: &HashMap<usize, usize>,
) -> Result<AvaliacaoQuiz, TrilhaError> {
    let modulo = obter_modulo(modulo_id)
        .ok_or_else(|| TrilhaError::ModuloNaoEncontrado(modulo_id.to_string()))?;

    let mut acertos = 0;
    let mut detalhes = Vec::new();

    for (idx, pergunta) in modulo.quiz.iter().enumerate() {
        let escolha = respostas.get(&idx).copied().unwrap_or(usize::MAX);
        let correta = pergunta.resposta_correta;
        let acertou = escolha == correta;
        if acertou {
            acertos += 1;
        }
        detalhes.push(DetalheResposta {
            pergunta_idx: idx,
            escolha: if escolha == usize::MAX { -1 } else { escolha as i32 },
            correta,
            acertou,
            explicacao: pergunta.explicacao.clone(),
        });
    }

    let total = modulo.quiz.len();
    let score = if total > 0 { (acertos as f64 / total as f64) * 100.0 } else { 0.0 };
    let aprovado = score >= 70.0;

    Ok(AvaliacaoQuiz {
        modulo_id: modulo_id.to_string(),
        titulo: modulo.titulo.clone(),
        score_pct: score,
        acertos,
        total,
        aprovado,
        detalhes,
    })
}

/// Calcula progresso acumulado da trilha a partir das respostas já submetidas.
pub fn progresso_geral(
    respostas_por_modulo: &HashMap<String, HashMap<usize, usize>>,
) -> ProgressoTrilha {
    let trilha = trilha_anatomia_diagnostico();
    let total_modulos = trilha.len();
    let mut concluidos = 0;
    let mut modulos_respondidos = 0;
    let mut score_medio = 0.0;
    let mut modulos = Vec::new();

    for modulo in trilha {
        let resultado = if let Some(resp) = respostas_por_modulo.get(&modulo.id) {
            modulos_respondidos += 1;
            let aval = avaliar_respostas(&modulo.id, resp).unwrap_or_else(|_| AvaliacaoQuiz {
                modulo_id: modulo.id.clone(),
                titulo: modulo.titulo.clone(),
                score_pct: 0.0,
                acertos: 0,
                total: modulo.quiz.len(),
                aprovado: false,
                detalhes: Vec::new(),
            });
            if aval.aprovado {
                concluidos += 1;
            }
            score_medio += aval.score_pct;
            ResultadoModuloProgresso {
                modulo_id: modulo.id.clone(),
                titulo: modulo.titulo.clone(),
                score_pct: aval.score_pct,
                acertos: aval.acertos,
                total: aval.total,
                aprovado: aval.aprovado,
            }
        } else {
            ResultadoModuloProgresso {
                modulo_id: modulo.id.clone(),
                titulo: modulo.titulo.clone(),
                score_pct: 0.0,
                acertos: 0,
                total: modulo.quiz.len(),
                aprovado: false,
            }
        };
        modulos.push(resultado);
    }

    let score_medio = if modulos_respondidos > 0 {
        score_medio / modulos_respondidos as f64
    } else {
        0.0
    };

    ProgressoTrilha {
        total_modulos,
        concluidos,
        pct_concluidos: if total_modulos > 0 {
            100.0 * concluidos as f64 / total_modulos as f64
        } else {
            0.0
        },
        score_medio_pct: score_medio,
        modulos,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_trilha_tem_cinco_modulos() {
        let trilha = trilha_anatomia_diagnostico();
        assert_eq!(trilha.len(), 5);
    }

    #[test]
    fn test_listar_todos_os_modulos() {
        let todos = listar_modulos(None);
        assert_eq!(todos.len(), 5);
    }

    #[test]
    fn test_listar_modulos_por_topico() {
        let anatomia = listar_modulos(Some("anatomia"));
        assert_eq!(anatomia.len(), 2);
        assert!(anatomia.iter().all(|m| m.topico == "anatomia"));

        let operacao = listar_modulos(Some("operacao"));
        assert_eq!(operacao.len(), 2);

        let diagnostico = listar_modulos(Some("diagnostico"));
        assert_eq!(diagnostico.len(), 1);
    }

    #[test]
    fn test_obter_modulo_por_id() {
        let m = obter_modulo("anatomia_rotores").expect("módulo deve existir");
        assert_eq!(m.id, "anatomia_rotores");
        assert_eq!(m.topico, "anatomia");
        assert_eq!(m.cenario_relacionado_id.as_deref(), Some("folga_lp"));
    }

    #[test]
    fn test_obter_modulo_inexistente() {
        assert!(obter_modulo("nao_existe").is_none());
    }

    #[test]
    fn test_avaliar_respostas_corretas() {
        let mut respostas = HashMap::new();
        respostas.insert(0, 1);
        respostas.insert(1, 1);

        let aval = avaliar_respostas("anatomia_rotores", &respostas).unwrap();
        assert_eq!(aval.acertos, 2);
        assert_eq!(aval.total, 2);
        assert!((aval.score_pct - 100.0).abs() < 1e-9);
        assert!(aval.aprovado);
        assert!(aval.detalhes.iter().all(|d| d.acertou));
    }

    #[test]
    fn test_avaliar_respostas_incorretas() {
        let mut respostas = HashMap::new();
        respostas.insert(0, 0);
        respostas.insert(1, 0);

        let aval = avaliar_respostas("anatomia_rotores", &respostas).unwrap();
        assert_eq!(aval.acertos, 0);
        assert!(!aval.aprovado);
        assert_eq!(aval.detalhes[0].escolha, 0);
        assert_eq!(aval.detalhes[0].correta, 1);
    }

    #[test]
    fn test_avaliar_respostas_parciais() {
        let mut respostas = HashMap::new();
        respostas.insert(0, 1);
        respostas.insert(1, 0);

        let aval = avaliar_respostas("anatomia_rotores", &respostas).unwrap();
        assert_eq!(aval.acertos, 1);
        assert_eq!(aval.score_pct, 50.0);
        assert!(!aval.aprovado);
    }

    #[test]
    fn test_avaliar_respostas_modulo_inexistente() {
        let respostas = HashMap::new();
        let err = avaliar_respostas("inexistente", &respostas).unwrap_err();
        assert!(matches!(err, TrilhaError::ModuloNaoEncontrado(_)));
    }

    #[test]
    fn test_progresso_geral_vazio() {
        let vazio: HashMap<String, HashMap<usize, usize>> = HashMap::new();
        let prog = progresso_geral(&vazio);
        assert_eq!(prog.total_modulos, 5);
        assert_eq!(prog.concluidos, 0);
        assert_eq!(prog.pct_concluidos, 0.0);
        assert_eq!(prog.score_medio_pct, 0.0);
        assert!(prog.modulos.iter().all(|m| !m.aprovado));
    }

    #[test]
    fn test_progresso_geral_com_aprovacao() {
        let mut respostas = HashMap::new();
        let mut mod1 = HashMap::new();
        mod1.insert(0, 1);
        mod1.insert(1, 1);
        respostas.insert("anatomia_rotores".to_string(), mod1);

        let mut mod2 = HashMap::new();
        mod2.insert(0, 1);
        mod2.insert(1, 1);
        respostas.insert("sincronismo_engrenagens".to_string(), mod2);

        let prog = progresso_geral(&respostas);
        assert_eq!(prog.concluidos, 2);
        assert_eq!(prog.pct_concluidos, 40.0);
        assert!(prog.score_medio_pct > 0.0);
    }

    #[test]
    fn test_progresso_geral_score_medio_apenas_respondidos() {
        let mut respostas = HashMap::new();
        let mut mod1 = HashMap::new();
        mod1.insert(0, 1);
        mod1.insert(1, 0);
        respostas.insert("anatomia_rotores".to_string(), mod1);

        let prog = progresso_geral(&respostas);
        assert!((prog.score_medio_pct - 50.0).abs() < 1e-9);
    }

    #[test]
    fn test_progresso_geral_score_medio_inclui_zero_acertos() {
        let mut respostas = HashMap::new();
        let mut corretas = HashMap::new();
        corretas.insert(0, 1);
        corretas.insert(1, 1);
        respostas.insert("anatomia_rotores".to_string(), corretas);
        respostas.insert("secador_psa".to_string(), HashMap::new());

        let prog = progresso_geral(&respostas);
        assert!((prog.score_medio_pct - 50.0).abs() < 1e-9);
        assert_eq!(prog.concluidos, 1);
    }

    #[test]
    fn test_ids_cenarios_relacionados_existem_no_catalogo() {
        use crate::treinamento::catalogo_falhas;

        let catalogo = catalogo_falhas();
        let ids: std::collections::HashSet<_> = catalogo.iter().map(|m| m.id.clone()).collect();

        for modulo in trilha_anatomia_diagnostico() {
            if let Some(ref cenario_id) = modulo.cenario_relacionado_id {
                assert!(
                    ids.contains(cenario_id),
                    "Módulo {} referencia cenário inexistente: {}",
                    modulo.id,
                    cenario_id
                );
            }
        }
    }

    #[test]
    fn test_todos_os_modulos_tem_quiz_com_resposta_valida() {
        for modulo in trilha_anatomia_diagnostico() {
            assert!(!modulo.quiz.is_empty(), "{} deve ter quiz", modulo.id);
            for pergunta in &modulo.quiz {
                assert!(
                    pergunta.resposta_correta < pergunta.opcoes.len(),
                    "Resposta correta fora do intervalo em {}",
                    modulo.id
                );
            }
        }
    }
}
