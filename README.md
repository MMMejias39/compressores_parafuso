# Gêmeo Digital de Sistemas de Compressão Offshore (Digital Twin & Industrial AI)

> **Revisão documental (02/12/2026):** documento sincronizado com BKA-12; registros históricos preservados.
> Para o estado atual do projeto, consultar `README.md`, `CONTEXTO_kimi.md` e `CHANGELOG.md` (BKA-12).

Este repositório reúne o ecossistema completo de engenharia, modelagem matemática, código-fonte e inteligência artificial industrial:

1. **O livro — Volume 0** — *Notações e Cálculo Básico* (`Volume_0_Notacoes_e_Calculo.tex`/`.pdf`). Pré-requisito matemático da coleção: notação e linguagem simbólica, análise dimensional, funções, vetores, cálculo diferencial e integral, equações diferenciais e séries/aproximações.
2. **O livro — Volume I** — *Fundamentos de Mecânica do Contínuo, Termofluidos e Sistemas de Medição: Bases Teóricas para Máquinas Rotodinâmicas* (`Volume_I_Fundamentos.tex`/`.pdf`). Reúne os fundamentos de mecânica dos sólidos e fluidos, termodinâmica aplicada, psicrometria, transferência de calor, eletricidade industrial, dinâmica de rotores e instrumentação.
3. **O livro — Volume II** — *Gêmeo Digital de Sistemas de Compressão Offshore: Diretrizes Técnicas, Modelagem e Implementação* (`compressores.tex`/`compressores.pdf`). Cobre a física rigorosa de um trem de compressão de ar de parafuso duplo *oil-free* em dois estágios, tratamento térmico/adsorção (PSA), armazenamento em vasos de pressão e a metodologia de Gêmeo Digital (EKF, VAE, PIML, MPC, PSO, identificação por problema inverso, catálogo de falhas causais e supervisório de frota).
4. **A edição completa** — *Enciclopédia de Máquinas Rotodinâmicas: Edição Completa* (`Enciclopedia_Completa.tex`/`.pdf`). Os três volumes reunidos num único documento de 346 páginas, com capa, dedicatória e prefácio próprios, sumário geral e bibliografia unificada (88 referências). **Os volumes avulsos continuam sendo os canônicos** — a edição completa é *gerada* a partir deles por `scripts/gerar_edicao_completa.py`, de modo que nunca divirja. A numeração de capítulos, equações, figuras e tabelas de cada volume é preservada exatamente como na edição avulsa: a Equação 5.5 do Volume II continua sendo a Equação 5.5 lá dentro, e toda citação externa — inclusive as do código dos simuladores — permanece válida.

   ```bash
   python3 scripts/gerar_edicao_completa.py   # monta o .tex a partir dos 3 volumes
   latexmk -pdf Enciclopedia_Completa.tex      # ou pdflatex 3x
   ```

   Três arquivos da edição completa são **editáveis à mão** (o gerador apenas os inclui, nunca os sobrescreve):
   `capa_edicao_completa.tex` — em TikZ vetorial puro, sem imagem externa (nada a licenciar, escala sem perda em qualquer formato de impressão);
   `dedicatoria_edicao_completa.tex` e `prefacio_edicao_completa.tex` — a dedicatória e o prefácio da edição reunida. Na edição completa, a dedicatória e o prefácio de cada volume dão lugar a estes dois; nos volumes avulsos eles continuam intactos.

5. **Plano de Aula e Apresentação (`Plano_de_Aula_Compressores.tex`/`.pdf` e `apresentacao_treinamento_compressores.tex`/`.pdf`)**: Treinamento para operadores e técnicos de manutenção com 17h10 de conteúdo e 2h50 de pausas, em três encontros. Reúne todos os elementos do pacote, comparação de fabricantes, compatibilidade de modelos no mesmo header, filosofia de operação “X de Y”, secadoras e vasos comuns ou por trem, exemplos comerciais licenciados, práticas nos simuladores, dez questões com gabarito, avaliação, rubrica e ficha de diagnóstico. A apresentação Beamer tem 113 slides, separados em módulos sob `treinamento/slides/`, e compartilha agenda, pesos e gabarito com o plano por meio de `treinamento_comum.tex`. O roteiro, as pausas e os créditos estão em `treinamento.md`.
6. **Aplicações de Simulação & Gêmeo Digital**:
   - **Versão Rust 2.0 (`compressor2/`)**: Implementação industrial de alta performance em Rust (Axum + Vanilla JS/Tailwind/Chart.js). Servidor assíncrono nativo, tempo de resposta sub-milissegundo, conformidade visual **WCAG 2.1 AA** (auditoria automatizada via Chrome Headless), arquitetura dinâmica de trens de compressores, catálogo com **22 modelos de 12 fabricantes** da Ásia, Europa e Américas, com validação de compatibilidade no header, editor visual de frotas com quantidades instalada/ativa e setpoint por modelo, filosofia “X de Y”, dimensionamento da demanda, secadoras e vasos comuns ou por trem, composições salvas e editáveis, layout 2D/3D com envelopes dimensionais e alternância **Esquemático/Realista**, cena GLB dinâmica da frota com 17 referências locais de equipamentos/acessórios, vasos posicionáveis, redes esquemáticas de água/ar e lubrificação local e exportação DXF para CAD, 7 nós termodinâmicos, 26+ tags industriais OSIsoft PI, arena de treinamento de operadores com parecer causal, trilha didática com cinco módulos e dez questões, e conformidade estrutural com **ASME VIII Div. 1**. As ilustrações 3D são paramétricas, não réplicas OEM.
   - **Versão Python (`aplicativo/`)**: Simulador analítico e exploratório em Python 3.10+ com interface Streamlit, o mesmo catálogo de **22 modelos de 12 fabricantes**, validação de frota mista no header, **cascata de exergia por componente** (Eqs. 17.7–17.10) e **130 casos de teste**, servindo de protótipo de pesquisa e validação física das equações. O Modo Treinamento reúne desafio cego, biblioteca de mecanismos e trilha didática de anatomia e diagnóstico.

**Versão e histórico.** A versão semântica global do repositório está em `VERSION`. O arquivo `CHANGELOG.md` reúne as correções e funcionalidades entregues, suas verificações e os commits de cada marco; os `Backlog_*.md` contêm apenas trabalho aberto. Os contextos cronológicos continuam em `CONTEXTO.md` e `CONTEXTO_app.md`.

---

## 🏭 Arquitetura do Sistema Físico e Nós Termodinâmicos

O simulador modela o trem contínuo de ar comprimido para instalações offshore (FPSO / Plataformas Fixas) e plantas de processo:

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

### Normas Técnicas e Critérios de Engenharia Atendidos:
- **ISO 1217 (Anexo C/E)**: Cálculo de vazão efetiva (FAD), consumo específico de energia (SPC) e rendimento isentrópico/isotérmico.
- **API 619**: Compressores rotativos de deslocamento positivo para serviços de petróleo e gás (limites de vibração RMS, temperaturas máximas de carcaça e folgas).
- **ISO 8573-1 (Classe 2)**: Monitoramento contínuo do Ponto de Orvalho sob Pressão (PDP $\le -40^\circ\text{C}$).
- **ASME VIII Div. 1**: Rastreamento estrutural de vasos de pressão, Pressão Máxima de Trabalho Admissível ($\text{PMTA} = 10.0\text{ bar}$), pressão mínima crítica de rede ($P_{mín} = 6.0\text{ bar}$) e taxa máxima de despressurização $\frac{dP}{dt}$.
- **ISA 18.2**: Gestão de alarmes industriais (Normal, Alerta High/Low, Trip HH/LL).
- **OSIsoft PI System**: Catálogo e exportador/importador de telemetria com mais de 26 tags industriais (Tabela 18.1).

---

## 🚀 Funcionalidades do Gêmeo Digital (Rust 2.0 & Python)

| Módulo / Tela | Descrição Física e Funcional | Algoritmos e Equações |
| :--- | :--- | :--- |
| **🚢 Supervisório de Frota** | Monitoramento de frota com $N$ compressores em paralelo, Health Index composto (HI) bilateral e prognóstico de Vida Útil Restante (RUL) com intervalo de confiança de 95%. | Eq. 26.4 (HI), Eq. 19.10 (RUL IC 95%), Eq. 21.7 (NIS $\chi^2$) |
| **📊 Dashboard do Ativo** | Visualização em tempo real dos 7 nós termodinâmicos, balanço exergético, emissões de $\text{CO}_2$, telemetria PI expansível e gráficos dinâmicos. | ISO 1217, Eq. 17.3 (Exergia Destruída), Eq. 11.11 (SPC) |
| **📡 Telemetria PI & Dados** | Geração e exportação de telemetria sintética; importação offline CSV/JSON com aliases, unidades, qualidade e alinhamento temporal; EKF e diagnóstico calculados a partir das observações importadas, sem conexão ou SDK do PI. | Tabela 18.1 (26+ tags ISA 18.2), EKF NIS Test |
| **🔬 Diagnóstico & IA** | Classificador de falhas por resíduo mínimo ponderado ($\hat{m}_{falha}$), contribuições das tags ao resíduo, EKF de estado aumentado, PSO para setpoint ótimo $\pi^*$ e controle preditivo MPC. | Eq. 29.2 (Classificador), EKF (Cap. 28), PSO (Eq. 24.3), MPC (Cap. 14) |
| **🛠️ Sistema & Dinâmica** | Visão transiente do vaso pulmão ($P_{vaso}, P_{in}, P_{out}$) frente a perturbações de demanda, modos VSD vs Carga/Alívio, secador PSA (Gantt) e controle de parâmetros de integração ($T_{sim}, \Delta t$). | $\frac{dP}{dt} = \frac{RT}{V}(\dot{m}_{in} - \dot{m}_{out})$, Rampa VSD ($\tau=5s$), Limites ASME VIII |
| **🎯 Arena de Treinamento** | Simulador de casos cegos operacionais para operadores e engenheiros, avaliando hipótese causal, subsistema e severidade com parecer técnico fundamentado; inclui biblioteca de mecanismos e trilha didática de anatomia e diagnóstico. | 11 mecanismos de falha do livro |
| **⚙️ Configurações & Trens** | Parametrização dinâmica de trens de compressores ($N=1\dots 12$), capacidade FAD unitária ($5\dots 80\text{ m}^3/\text{min}$), filosofias de redundância ($N+0, N+1, 2N$) e constantes construtivas. | API 619 / ISO 1217 |

---

## 💻 Como Executar

### 1. Versão Rust 2.0 (Axum + Web Industrial) — Recomendada

```bash
# Navegar até o diretório do projeto Rust
cd compressor2

# Executar a suíte de 114 testes unitários e de API
cargo test --workspace

# Iniciar o servidor web
cargo run --bin compressor2

# Ou usar o launcher local (sobe e abre o navegador)
./iniciar.sh
```
Acesse no navegador: **[http://localhost:8080](http://localhost:8080)**

### 2. Versão Python (Streamlit)

```bash
cd aplicativo

# Ativar ambiente virtual e instalar dependências
source venv/bin/activate  # ou venv\Scripts\activate no Windows
pip install -r requirements.txt

# Executar a suíte de 130 casos de teste
pytest tests/

# Iniciar o Streamlit
streamlit run app.py
```
Acesse no navegador: **[http://localhost:8501](http://localhost:8501)**

---

## 🎨 Acessibilidade e Auditoria Visual (WCAG 2.1 AA)

A aplicação oferece **Claro**, **Escuro**, **Areia**, **Grafite** e **Auto**, com persistência da preferência e contraste compatível com WCAG 2.1 AA (mínimo de 4,5:1 para texto normal). As telas e controles são auditados no Google Chrome Headless; o modo Auto escolhe as variantes suavizadas conforme a preferência do sistema.

---

## 📂 Estrutura do Repositório

```
Compressores/
├── README.md                      # Visão geral do ecossistema
├── VERSION                        # Versão semântica global do repositório
├── CHANGELOG.md                   # Entregas, verificações, commits e marcos de versão
├── Backlog_*.md                   # Somente trabalho aberto e decisões pendentes
├── CONTEXTO.md                    # Fundamentação técnica e normas de engenharia (livro)
├── CONTEXTO_app.md                # Histórico cronológico de sessões de desenvolvimento (livro + interface)
├── CONTEXTO_kimi.md               # Ponto de entrada, convenções e estado atual para agentes
├── Volume_0_Notacoes_e_Calculo.tex/.pdf  # Volume 0 — pré-requisitos matemáticos
├── Volume_I_Fundamentos.tex/.pdf  # Volume I — fundamentos teóricos
├── compressores.tex/.pdf          # Volume II — gêmeo digital (documento principal)
├── Plano_de_Aula_Compressores.tex/.pdf # Treinamento com 17h10 de conteúdo e 2h50 de pausas
├── apresentacao_treinamento_compressores.tex/.pdf # Beamer modular, 113 slides e 17 pausas
├── treinamento_comum.tex           # Agenda, avaliação e gabarito compartilhados
├── treinamento.md                  # Roteiro, pausas e créditos das imagens comerciais
├── treinamento/slides/             # Fontes Beamer separadas por módulo
├── figuras/comerciais/             # Imagens reais com licença verificada
├── catalogo/compressores_comerciais.json # 22 modelos/12 fabricantes, fontes e compatibilidade
├── prospeccao/manus/               # Materiais Manus centralizados e limite da coleta
├── compressor2/                   # Implementação em Rust 2.0
│   ├── Cargo.toml                 # Workspace Cargo
│   ├── README.md                  # Documentação detalhada da stack Rust
│   ├── assets/                    # Model-viewer local e montagem dinâmica da frota GLB
│   └── crates/
│       ├── sim_core/              # Núcleo termodinâmico e algoritmos de IA em Rust
│       │   └── src/               # nucleo, sistema, dinamica, frota, pi_telemetry, etc.
│       └── app/                   # Servidor Axum, rotas REST e SPA Web
│           └── src/main.rs        # Frontend industrial de alto contraste e APIs
├── aplicativo/                    # Implementação em Python
│   ├── app.py                     # Dashboard Streamlit
│   ├── requirements.txt           # Dependências Python
│   ├── GUIA_CODIGO.md             # Documentação dos módulos Python
│   ├── IMPLEMENTACAO.md           # Detalhes de implementação
│   ├── MANUTENCAO.md              # Plano de manutenção e extensão
│   └── compressor_sim/            # Módulos analíticos Python
├── figuras/                       # Diagramas e esquemáticos técnicos
├── figuras_blender/compressores/  # PNGs Full HD, cenas .blend, GLB de referência e modelos/ da frota
└── scripts/                       # Scripts auxiliares e de geração gráfica
```
