# Simulador de Sistema de Ar Comprimido — Compressor de Parafuso

> **Revisão documental (02/12/2026):** documento sincronizado com BKA-12; registros históricos preservados.
> Para o estado atual do projeto, consultar `README.md`, `CONTEXTO_kimi.md` e `CHANGELOG.md` (BKA-12).

Aplicativo web (Streamlit) que simula o trem completo de ar comprimido offshore
descrito no livro **"Gêmeo Digital de Sistemas de Compressão Offshore"**
(`../compressores.tex`):

filtro de admissão → estágio LP → intercooler → estágio HP → aftercooler →
separador de condensado → secador PSA → vaso pulmão/rede.

Todas as equações vêm do livro — o número de cada uma está citado no código
(ex.: `# Eq. 5.5 — trabalho politrópico por estágio`).

O supervisório também seleciona modelos do catálogo compartilhado com o app Rust:
**22 compressores de 12 fabricantes**, com país de origem, fontes, dimensões e
validação preliminar de compatibilidade no mesmo header. A seleção ajusta
identificação, pressão e FAD; não infere a geometria específica dos airends.

O **Modo Treinamento**, ativado pela barra lateral, abre três sub-abas:
desafio cego em quatro níveis de dificuldade, biblioteca técnica de mecanismos
e trilha didática de anatomia e diagnóstico (módulos com quiz e progresso).

## Instalação

**Linux / macOS:**
```bash
cd aplicativo
python3 -m venv venv
venv/bin/pip install -r requirements.txt
```

**Windows (PowerShell):**
```powershell
cd aplicativo
python -m venv venv
venv\Scripts\pip install -r requirements.txt
```

## Execução

**Linux / macOS:**
```bash
cd aplicativo
venv/bin/streamlit run app.py
```

**Windows (PowerShell):**
```powershell
cd aplicativo
venv\Scripts\streamlit run app.py
```

**Windows (um clique):** dê duplo clique em `iniciar_simulador.bat`, dentro
desta pasta. Na primeira execução ele cria o ambiente virtual e instala as
dependências sozinho (pode levar alguns minutos, o torch é grande); nas
execuções seguintes só abre o servidor direto. Não precisa abrir terminal
nem digitar comando nenhum.

**Linux (um clique):** `iniciar_simulador.sh` faz o mesmo (portável — não
precisa editar nada, funciona em qualquer clone). Para rodar direto do
terminal: `./iniciar_simulador.sh`. Para um ícone clicável de verdade no
GNOME/KDE/etc., há também `iniciar_simulador.desktop` — mas esse arquivo
tem o caminho absoluto do `Exec=` fixado para esta máquina (por isso não
está versionado no git); se clonar o repositório num caminho diferente,
edite as linhas `Exec=`/`Path=` desse arquivo antes de usá-lo. Para
instalá-lo no menu de aplicativos do GNOME:
```bash
ln -sf "$(pwd)/iniciar_simulador.desktop" ~/.local/share/applications/
update-desktop-database ~/.local/share/applications
```

Abre no navegador em <http://localhost:8501>.

## Testes

A suíte atual contém **130 casos aprovados**, cobrindo física, algoritmos,
telemetria, supervisão, fadiga, a cascata de exergia (Eqs. 17.7–17.10) e o
catálogo comercial internacional.

**Linux / macOS:**
```bash
cd aplicativo
venv/bin/pytest tests/
```

**Windows (PowerShell):**
```powershell
cd aplicativo
venv\Scripts\pytest tests/
```

## Documentação

- **`IMPLEMENTACAO.md`** — arquitetura, filosofia de projeto, decisões e o porquê delas.
- **`GUIA_CODIGO.md`** — o que cada arquivo faz, módulo por módulo.
- **`MANUTENCAO.md`** — como estender, testar e manter o projeto.
- **`../CONTEXTO_app.md`** — histórico cronológico de sessões de desenvolvimento (achados, bugs, decisões — o "diário" por trás dos três documentos acima).

## Estrutura

```
aplicativo/
├── compressor_sim/
│   ├── constantes.py       # propriedades do ar e defaults (origem citada)
│   ├── nucleo.py           # estágios de compressão, motor, hood, carcaça, psicrometria
│   ├── subsistemas.py      # intercooler, separador, secador PSA, vaso/rede
│   ├── sistema.py          # cascata completa: simular(params) -> resultados
│   ├── dinamica.py         # simulação transiente do vaso/rede (VSD ou carga/alívio)
│   ├── psa_ciclo.py        # rodízio de N torres do secador PSA
│   ├── exergia.py          # cascata de exergia por componente (Eqs. 17.7–17.10), η_ex e İ
│   ├── pi_telemetry.py     # telemetria OSIsoft PI, 26+ tags industriais (Tabela 18.1)
│   ├── treinamento_falhas.py # classificador m̂_falha (Eq. 29.2), arena de treinamento operacional
│   ├── trilha_didatica.py  # trilha de anatomia e diagnóstico: módulos, quizzes e progresso
│   ├── frota_supervisorio.py # supervisório de frota offshore (N_frota), HI composto e RUL
│   ├── fadiga.py           # fadiga do dente (Miner/Basquin, Eqs. 19.6–19.10), RUL por GP e EHI
│   ├── modelos_comerciais.py # catálogo internacional e compatibilidade de frota mista no header
│   ├── ekf.py              # Filtro de Kalman Estendido (+ estado aumentado, Cap. 28.1)
│   ├── vae.py              # Autoencoder Variacional (detecção de anomalia)
│   ├── piml.py             # Physics-Informed ML (+ problema inverso, Cap. 23.8)
│   ├── mpc.py              # Controle Preditivo Baseado em Modelo
│   ├── pso.py              # Otimização por Enxame de Partículas
│   ├── torch_device.py     # seleção de device (CUDA/CPU) para VAE e PIML
│   ├── calib_lm.py         # Calibração via Levenberg-Marquardt
│   └── cenarios_falha.py   # 10 cenários de falha isolada (Cap. 28.3)
├── tests/
│   ├── test_simulador.py   # testes de sanidade da física e dos algoritmos de IA
│   ├── test_pi_treinamento.py # telemetria PI, diagnóstico e supervisório
│   ├── test_fadiga.py      # fadiga, RUL e EHI
│   └── test_modelos_comerciais.py # catálogo internacional e compatibilidade no header
└── exemplos/
    └── instrumentacao_exemplo.csv # exemplo dos 9 pontos de medição da Tabela 18.1
```

Ver `GUIA_CODIGO.md` para o que cada módulo faz em detalhe.

## Convenções

- SI; pressões **absolutas** (Pa/bar), temperaturas em K no cálculo e °C na UI.
- Forma canônica de potência de estágio: **politrópica (Eq. 5.5)**.
- Parâmetros que o livro não fecha numericamente (vazão FAD, UA, volume do
  vaso etc.) estão marcados como "assumido" em `constantes.py` e na interface.

## Uso como biblioteca

```python
from compressor_sim import parametros_default, simular

res = simular(parametros_default() | {"pi_total": 9.0})
print(res["kpis"]["spc"], res["potencias"]["w_total"])
```
