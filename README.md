# Gêmeo Digital de Sistemas de Compressão Offshore

**Livro técnico + simuladores + gêmeo digital** de um trem de ar comprimido *oil-free* de dois estágios para plantas offshore (FPSO e plataformas fixas).

[![Licença: MIT](https://img.shields.io/badge/licen%C3%A7a-MIT-2ea44f)](LICENSE)
![Versão](https://img.shields.io/badge/vers%C3%A3o-2.0.0-blue)
![Testes](https://img.shields.io/badge/testes-31-brightgreen)
![WCAG](https://img.shields.io/badge/WCAG-2.1%20AA-blueviolet)
![Execução](https://img.shields.io/badge/execu%C3%A7%C3%A3o-offline%20%2F%20on--premise-informational)

> **Em uma frase:** da termodinâmica de primeiros princípios ao supervisório de frota com EKF, PIML e MPC — o mesmo sistema físico descrito no livro, implementado em Rust e Python.

## Sumário

- [O que é](#o-que-é)
- [Comece em 3 comandos](#comece-em-3-comandos)
- [Galeria](#galeria)
- [Como funciona](#como-funciona)
- [Funcionalidades](#funcionalidades)
- [Números do projeto](#números-do-projeto)
- [Estrutura do repositório](#estrutura-do-repositório)
- [Status e escopo](#status-e-escopo)
- [Como citar](#como-citar)
- [Licença](#licença)
- [Contribuindo](#contribuindo)

## O que é

O repositório reúne três camadas que evoluem juntas:

- **O livro** — três volumes canônicos em LaTeX (Volume 0: notações e cálculo; Volume I: fundamentos de mecânica, termofluidos e medição; Volume II: o gêmeo digital) e a **Edição Completa** de 321 páginas. PDFs: [Volume 0](Volume_0_Notacoes_e_Calculo.pdf) · [Volume I](Volume_I_Fundamentos.pdf) · [Volume II](compressores.pdf) · [Edição Completa](Enciclopedia_Completa.pdf), gerada a partir deles com 86 referências unificadas. A numeração de capítulos, equações, figuras e tabelas é preservada — a Equação 5.5 do Volume II continua sendo a 5.5 na edição reunida, e as citações do código permanecem válidas.
- **Os simuladores** — a mesma física em duas implementações: **Rust 2.0** (`compressor2/`, Axum + SPA, foco industrial) e **Python/Streamlit** (`aplicativo/`, análise exploratória e validação das equações).
- **O gêmeo digital** — 7 nós termodinâmicos, diagnóstico bayesiano, EKF de estado aumentado, PIML, MPC, PSO, prognóstico de RUL e supervisório de frota, com telemetria sintética no padrão PI.

Documentação detalhada: [`compressor2/README.md`](compressor2/README.md) e [`aplicativo/README.md`](aplicativo/README.md).

## Comece em 3 comandos

**Rust (recomendado):**

```bash
cd compressor2
cargo test --workspace        # 31 testes
cargo run --bin compressor2   # http://localhost:8080
```

**Python/Streamlit:**

```bash
cd aplicativo
python3 -m venv venv && source venv/bin/activate   # Windows: venv\Scripts\activate
pip install -r requirements.txt
streamlit run app.py                                # http://localhost:8501
```

Pré-requisitos: Rust estável (edition 2021) e Python 3.10+. LaTeX é necessário apenas para regerar os PDFs.

## Galeria

### O parafuso

<a href="docs/img/parafuso-rotores.jpg"><img src="docs/img/parafuso-rotores.jpg" alt="Par de rotores do compressor de parafuso duplo" width="720"></a>

*Par de rotores do compressor de parafuso duplo: admissão, redução de volume ao longo do engrenamento e descarga, com o gêmeo digital acoplado ao modelo físico.*

<a href="docs/img/estagio-compressor.png"><img src="docs/img/estagio-compressor.png" alt="Estágio de compressão modelado em 3D" width="620"></a>

*Estágio de compressão (carcaça, flanges e bocais) modelado em 3D a partir das equações do Volume II.*

### A enciclopédia

<a href="docs/img/capa-enciclopedia.png"><img src="docs/img/capa-enciclopedia.png" alt="Capa da Enciclopédia de Máquinas Rotodinâmicas — Edição Completa" width="420"></a>

*Capa da Edição Completa, em TikZ vetorial: os três volumes reunidos, com a numeração original preservada.*

### O aplicativo

<a href="docs/img/aplicativo-streamlit.png"><img src="docs/img/aplicativo-streamlit.png" alt="Interface do simulador Python/Streamlit com o supervisório de frota" width="860"></a>

*Interface do simulador Python/Streamlit: supervisório de frota com Health Index, NIS, RUL e alarmes ISA 18.2.*

<a href="docs/img/aplicativo-conjunto-3d.png"><img src="docs/img/aplicativo-conjunto-3d.png" alt="Vista 3D do conjunto com pontos de medição no aplicativo Rust" width="860"></a>

*Vista 3D do conjunto com pontos de medição, exibida pelo aplicativo Rust (model-viewer + GLB local).*

<a href="docs/img/aplicativo-conjunto-pontos.png"><img src="docs/img/aplicativo-conjunto-pontos.png" alt="Vista explodida do conjunto no aplicativo" width="860"></a>

*Vista explodida do conjunto, usada na inspeção de montagem e no treinamento de operadores.*

## Como funciona

O simulador modela o trem contínuo de ar comprimido para instalações offshore (FPSO / plataformas fixas) e plantas de processo:

```
[Nó A: Atmosfera] ──> [Filtro de Admissão] ──> [Nó B: Sucção LP (Sub-atmosférica)]
       │
       ├──> [Estágio LP (Compressor Parafuso)] ──> [Nó C: Descarga LP]
       │
       ├──> [Intercooler Ar-Água] ──> [Nó D: Sucção HP]
       │
       ├──> [Estágio HP (Compressor Parafuso)] ──> [Nó E: Descarga HP]
       │
       ├──> [Aftercooler Ar-Água] ──> [Nó F: Saída Aftercooler]
       │
       ├──> [Separador Centrífugo] ──> [Secador por Adsorção PSA]
       │
       └──> [Nó G: Vaso Pulmão (Air Receiver)] ──> [Rede de Distribuição / Consumidores]
```

### Normas e critérios de engenharia

- **ISO 1217 (Anexo C/E)** — vazão efetiva (FAD), consumo específico (SPC) e rendimento isentrópico/isotérmico.
- **API 619** — compressores rotativos de deslocamento positivo para petróleo e gás: vibração RMS, temperaturas de carcaça e folgas.
- **ISO 8573-1 (Classe 2)** — ponto de orvalho sob pressão (PDP $\le -40\,^\circ\text{C}$).
- **ASME VIII Div. 1** — rastreamento estrutural dos vasos, PMTA de 10,0 bar, pressão mínima de rede de 6,0 bar e taxa de despressurização $\mathrm{d}P/\mathrm{d}t$.
- **ISA 18.2** — gestão de alarmes (Normal, Alerta High/Low, Trip HH/LL).
- **OSIsoft PI** — catálogo e exportador/importador de telemetria com 26+ tags (Tabela 18.1).

## Funcionalidades

| Módulo / tela | O que faz | Física e algoritmos |
| :--- | :--- | :--- |
| **Supervisório de frota** | Frota com $N$ compressores em paralelo, Health Index composto e prognóstico de RUL com IC 95%. | Eq. 26.4 (HI), Eq. 19.10 (RUL), Eq. 21.7 (NIS $\chi^2$) |
| **Dashboard do ativo** | 7 nós em tempo real, balanço exergético, emissões de $\text{CO}_2$ e telemetria PI. | ISO 1217, Eq. 17.3 (exergia destruída), Eq. 11.11 (SPC) |
| **Telemetria PI e dados** | Telemetria sintética com ruído calibrado, exportação CSV para PI DataLink e ingestão validada por EKF. | Tabela 18.1 (26+ tags ISA 18.2), teste NIS |
| **Diagnóstico e IA** | Classificador bayesiano de falhas, explicabilidade SHAP, EKF, PSO para setpoint ótimo e MPC. | Eq. 29.2, Cap. 28 (EKF), Eq. 24.3 (PSO), Cap. 14 (MPC) |
| **Sistema e dinâmica** | Vaso pulmão ($P_{vaso}$, $P_{in}$, $P_{out}$), modos VSD × carga/alívio, PSA em Gantt e integração. | $\frac{\mathrm{d}P}{\mathrm{d}t} = \frac{RT}{V}(\dot{m}_{in} - \dot{m}_{out})$, rampa VSD ($\tau = 5$ s) |
| **Arena de treinamento** | Casos cegos com hipótese causal, subsistema e severidade, avaliados por parecer técnico. | Catálogo de mecanismos de falha do livro (Cap. 28) |
| **Configurações e trens** | Trens de $N = 1 \ldots 12$, FAD unitária de 5 a 80 m³/min, redundância $N+0$, $N+1$ e $2N$. | API 619 / ISO 1217 |

## Números do projeto

| Métrica | Valor |
| :--- | :--- |
| Edição Completa | **321 páginas**, 86 referências |
| Volumes avulsos | 42 (Vol. 0) + 94 (Vol. I) + 204 (Vol. II) páginas |
| Testes Rust | **31** (`cargo test --workspace`) |
| Nós termodinâmicos | **7** (A–G) |
| Tags de telemetria | **26+** no padrão PI |
| Aplicações | **2** — Rust (Axum) e Python (Streamlit) |
| Licença | **MIT** |

## Estrutura do repositório

```
compressores_parafuso/
├── README.md · LICENSE
├── Volume_0_Notacoes_e_Calculo.tex/.pdf      # Volume 0 — pré-requisitos matemáticos
├── Volume_I_Fundamentos.tex/.pdf             # Volume I — fundamentos teóricos
├── compressores.tex/.pdf                     # Volume II — gêmeo digital
├── Enciclopedia_Completa.tex/.pdf            # Edição Completa (321 p.)
├── capa_edicao_completa.tex                  # capa editável (TikZ)
├── dedicatoria_edicao_completa.tex           # dedicatória da edição reunida
├── prefacio_edicao_completa.tex              # prefácio da edição reunida
├── compressor2/                              # Rust 2.0: Axum, SPA e núcleo de simulação
│   ├── Cargo.toml
│   ├── README.md
│   └── crates/{sim_core,app}/
├── aplicativo/                               # Python: Streamlit e módulos analíticos
│   ├── app.py
│   ├── requirements.txt
│   ├── GUIA_CODIGO.md · IMPLEMENTACAO.md · MANUTENCAO.md
│   └── compressor_sim/
├── figuras/                                  # diagramas e esquemáticos 2D
├── figuras_blender/                          # renders 3D das figuras do livro
├── docs/img/                                 # imagens usadas neste README
├── scripts/                                  # geração da edição completa e figuras
├── arquivos_apoio/                           # material de apoio e referências
└── CONTEXTO*.md · Backlog_*.md               # contexto e trabalho aberto
```

## Status e escopo

- **Versão 2.0.0** (`compressor2/Cargo.toml`); Edição Completa revisada em 27/09/2026.
- Os **volumes avulsos são canônicos**; a Edição Completa é sempre gerada a partir deles por `scripts/gerar_edicao_completa.py` — nunca é editada à mão.
- A interface tem temas **claro, escuro e automático**, com contraste auditado para **WCAG 2.1 AA**.
- **Escopo:** material didático e de pesquisa. Os dados de telemetria são **sintéticos**, os modelos são didáticos e o conjunto **não substitui** projeto, certificação ou operação de planta real por engenheiro habilitado.

## Como citar

```bibtex
@book{mejias2026enciclopedia,
  author = {Marcelo Moreira Mejias},
  title  = {Enciclopédia de Máquinas Rotodinâmicas: Edição Completa},
  year   = {2026},
  note   = {Compressores de parafuso oil-free para plantas offshore:
            fundamentos, modelagem e gêmeo digital}
}
```

## Licença

MIT — código, textos e figuras autorais deste repositório podem ser usados, copiados, modificados e redistribuídos, com atribuição. O texto integral está em [`LICENSE`](LICENSE). Figuras comerciais de fabricantes em `figuras/comerciais/` são reproduzidas para fins técnicos e pertencem aos respectivos titulares.

## Contribuindo

Contribuições são bem-vindas na forma de issues e pull requests: descreva o problema com a equação, o capítulo ou a rota afetada, cite a fonte técnica e mantenha o texto em português. Não envie dados de cliente, credenciais ou trechos de norma protegidos.
