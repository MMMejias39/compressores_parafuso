# Digital Twin Compressor 2.0 (Rust & Axum Web Stack)

Implementação de alta performance e rigor normativo do **Gêmeo Digital de Compressores de Parafuso Duplo Oil-Free em Dois Estágios**.

---

## 🏛️ Arquitetura do Workspace Cargo

O projeto é estruturado como um workspace Rust modular:

```
compressor2/
├── Cargo.toml
├── README.md
└── crates/
    ├── sim_core/              # Biblioteca pura de simulação e algoritmos de IA
    │   ├── Cargo.toml
    │   └── src/
    │       ├── constantes.rs  # Constantes físicas universais e propriedades do ar úmido
    │       ├── nucleo.rs      # Termodinâmica dos estágios LP/HP e psicrometria
    │       ├── subsistemas.rs # Intercooler, aftercooler, separador, vaso pulmão
    │       ├── sistema.rs     # Cascata completa dos 7 nós (Pontos A a G)
    │       ├── dinamica.rs    # Balanço diferencial contínuo dP/dt e limites ASME VIII
    │       ├── psa_ciclo.rs   # Adsorção por modulação de pressão (PSA)
    │       ├── mpc.rs         # Controle Preditivo Baseado em Modelo
    │       ├── pso.rs         # Otimização por Enxame de Partículas (π*)
    │       ├── calib_lm.rs    # Calibração em lote via Levenberg-Marquardt
    │       ├── ekf.rs         # Filtro de Kalman Estendido com teste NIS
    │       ├── pi_telemetry.rs# Catálogo de 26+ tags industriais OSIsoft PI (ISA 18.2)
    │       ├── frota.rs       # Supervisório de frota offshore com RUL probabilístico (IC 95%)
    │       └── treinamento.rs # Diagnóstico causal de falhas e arena de treinamento
    └── app/                   # Aplicação servidora Axum e Single-Page Application (SPA)
        ├── Cargo.toml
        └── src/
            ├── main.rs        # Servidor assíncrono Tokio/Axum, rotas REST e interface industrial
            └── bin/benchmark.rs # Benchmark de tempo de resposta das rotas
```

---

## 🔬 Normas Técnicas Atendidas

- **ISO 1217**: Medição de vazão FAD e cálculo de Consumo Específico de Energia (SPC em $\text{kW}\cdot\text{min}/\text{m}^3$).
- **API 619**: Parâmetros de compressores de deslocamento positivo, folgas relativas e limites de vibração.
- **ISO 8573-1**: Monitoramento contínuo de Ponto de Orvalho sob Pressão (PDP Classe 2 $\le -40^\circ\text{C}$).
- **ASME VIII Div. 1**: Rastreamento estrutural de vasos de pressão, PMTA ($10.0\text{ bar}$), $P_{min}$ ($6.0\text{ bar}$) e taxa de variação $\frac{dP}{dt}$.
- **ISA 18.2 / OSIsoft PI**: Mapeamento completo de telemetria industrial com tags analógicas e calculadas.
- **WCAG 2.1 AA**: Conformidade de acessibilidade e alto contraste auditada no Google Chrome.

---

## 🚀 Como Compilar e Executar

### Testes Unitários
```bash
cargo test --workspace
```
*Garante a aprovação dos 77 testes físicos, matemáticos, de API e de convergência dos algoritmos.*

### Execução do Servidor Web
```bash
cargo run --bin compressor2
```
Acesse: **`http://localhost:8080`**

---

## 📡 Endpoints REST da API

| Rota | Método | Descrição |
| :--- | :---: | :--- |
| `/` | `GET` | SPA Web Industrial completa (HTML5 / Tailwind / Chart.js) |
| `/api/health` | `GET` | Health check da aplicação e versão |
| `/api/simular` | `POST` | Executa o balanço estático dos 7 nós termodinâmicos |
| `/api/frota` | `GET` | Retorna o painel da frota de compressores (`?n_compressores=N&fad_unitario=X`) |
| `/api/modelos-comerciais` | `GET` | Retorna o catálogo comercial usado pelo editor de frota |
| `/api/frota/composicao` | `POST` | Valida quantidades e setpoints por modelo e aplica a composição à simulação |
| `/api/layout/dxf` | `POST` | Valida máquinas, vasos, posições e colisões e exporta planta e utilidades em DXF, em metros |
| `/api/frotas-salvas` | `GET`, `POST` | Lista, cria ou atualiza composições persistentes de frota |
| `/api/frotas-salvas/:id` | `GET`, `DELETE` | Consulta ou exclui uma composição salva, sem alterar a frota ativa |
| `/api/pi/snapshot` | `GET` | Snapshot instantâneo das tags OSIsoft PI do ponto de operação atual |
| `/api/telemetria` | `POST` | Gera snapshot de telemetria multivariável OSIsoft PI com ruído calibrado |
| `/api/dinamica/simular` | `POST` | Simulação transiente contínua ($P_{vaso}, P_{in}, P_{out}$) com $T_{sim}$ e $\Delta t$ |
| `/api/treinamento/caso` | `POST` | Sorteia caso operacional cego com mecanismo de falha |
| `/api/treinamento/catalogo` | `GET` | Retorna o catálogo de mecanismos de falha da arena de treinamento |
| `/api/treinamento/avaliar` | `POST` | Avalia hipótese causal do operador e emite parecer técnico |
| `/api/diagnostico/classificar` | `POST` | Classificador de resíduo mínimo ponderado $\hat{m}_{falha}$ |
| `/api/diagnostico/laboratorio` | `POST` | Injeta mecanismo/severidade, compara o KPI e retorna ranking e contribuições das tags |
| `/api/psa/simular` | `POST` | Simulação de ciclagem e Gantt das torres adsortivas PSA |
| `/api/mpc/simular` | `POST` | Controle preditivo de pressão e antecipação de carga |
| `/api/pso/otimizar` | `POST` | Otimização estocástica de setpoint via enxame de partículas |
| `/api/ekf/simular` | `POST` | Filtro de Kalman Estendido com estimação de folgas e fouling |

---

## 🏭 Layout de máquinas, vasos e utilidades

A consulta `/api/frota` apenas lê a frota ativa e informa `total_unidades`;
alterações de quantidade ficam restritas aos fluxos explícitos de composição ou
preset. O contador, os cartões, o seletor de ativos e a configuração usam o mesmo
total devolvido pela API.

A planta e o 3D incluem compressores, um vaso pulmão e duas torres PSA. Os vasos
podem ser arrastados e têm diâmetro, altura e posição persistidos; o volume do
vaso pulmão é 2 m³. As dimensões padrão dos vasos são premissas preliminares de
alocação, não desenhos ASME: TK-AR-01 com Ø 1,20 m × 2,40 m e torres PSA com
Ø 0,30 m × 2,80 m. Todos são editáveis.

O DXF contém camadas para máquinas, vasos, afastamentos, ar úmido, ar seco,
alimentação/retorno de água, lubrificação e textos. A sequência representada é
compressores → ar úmido → PSA-A/B em paralelo → ar seco → vaso pulmão. A água
usa coletores com ramais por máquina. A lubrificação é um circuito local fechado de cada pacote —
reservatório, bomba, filtro, resfriador, mancais/engrenagens e retorno devem ser
detalhados no P&ID do OEM — e não um coletor compartilhado. As rotas são
esquemáticas, não isométricos de fabricação.

---

## 🧪 Laboratório de diagnóstico

Os oito mecanismos oferecidos na tela alteram efetivamente seus parâmetros físicos
no `sim_core`, com severidade interpolada entre o ponto de operação de referência
e o valor severo catalogado. A API devolve o KPI antes/depois, o ranking por
$J(m)$ e as contribuições das 32 tags para o resíduo da hipótese líder. Essas
contribuições não são apresentadas como SHAP.

As hipóteses são comparadas em severidade máxima e seus pesos relativos não são
probabilidades calibradas. A interface informa se o diagnóstico coincide ou
diverge do mecanismo injetado; divergências fazem parte da auditoria do
classificador e não devem ser ocultadas. A discriminação multicausal continua
sem validação abrangente.

