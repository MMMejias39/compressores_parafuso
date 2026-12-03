# Digital Twin Compressor 2.0 (Rust & Axum Web Stack)

> **Revisão documental (21/11/2026):** documento sincronizado com BKA-07; registros históricos preservados.
> Para o estado atual do projeto, consultar `README.md`, `CONTEXTO_kimi.md` e `CHANGELOG.md` (BKA-07).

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
│       ├── exergia.rs     # Cascata de exergia por componente (Eqs. 17.7–17.10) e η_ex
    │       ├── mpc.rs         # Controle Preditivo Baseado em Modelo
    │       ├── pso.rs         # Otimização por Enxame de Partículas (π*)
    │       ├── calib_lm.rs    # Calibração em lote via Levenberg-Marquardt
    │       ├── ekf.rs         # Filtro de Kalman Estendido com teste NIS
    │       ├── pi_telemetry.rs# Catálogo de 26+ tags industriais OSIsoft PI (ISA 18.2)
    │       ├── pi_import.rs   # Importação offline CSV/JSON, aliases, unidades e alinhamento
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
*Garante a aprovação dos 114 testes físicos, matemáticos, de API, de convergência dos algoritmos e da cascata de exergia (com paridade bit a bit contra o Python no cenário de referência).*

### Execução do Servidor Web
```bash
cargo run --bin compressor2
```
Acesse: **`http://localhost:8080`**

### Launcher local
```bash
./iniciar.sh                    # sobe, espera o health check e abre o navegador
./iniciar.sh --status           # confirma se está no ar
./iniciar.sh --restart          # encerra qualquer instância e sobe de novo
./iniciar.sh --stop             # encerra o servidor iniciado pelo script
./iniciar.sh --instalar-atalho  # cria o atalho no menu do GNOME
./iniciar.sh --instalar-servico # instala e ativa o serviço systemd de usuário
./iniciar.sh --remover-servico  # desativa e remove o serviço
```
O script usa `target/release/compressor2` ou `target/debug/compressor2`; se
nenhum existir, compila com `cargo build --bin compressor2`. Log e PID ficam em
`target/`. O arquivo `Compressor2.desktop` tem caminho absoluto e é específico
desta máquina, por isso fica fora do git (mesma convenção de
`aplicativo/iniciar_simulador.desktop`); `--instalar-atalho` gera a versão
correta em `~/.local/share/applications/`.

`--instalar-servico` grava `~/.config/systemd/user/compressor2.service` com o
binário e o diretório atuais, habilita o serviço para subir com a sessão e o
reinicia em caso de falha. Acompanhe com
`journalctl --user -u compressor2.service -f`. Se o binário for movido ou
recompilado noutro caminho, rode `--instalar-servico` de novo para atualizar a
unidade.

Para subir numa porta alternativa (útil para testar uma versão sem parar a que
já está no ar):

```bash
COMPRESSOR2_PORT=8081 ./target/debug/compressor2
```

### Interface e acessibilidade

A SPA usa cinco temas (Claro, Escuro, Areia, Grafite e Auto) e layout
responsivo de 768 px a 1920 px: a barra lateral vira gaveta abaixo de 1280 px,
a navegação compacta cabe em uma linha a partir de 1024 px e os cartões de KPI
refluem em duas colunas no tablet. O tema é escolhido por um seletor único no
cabeçalho. Há link “Pular para o conteúdo”, foco visível, `aria-current` nas
abas, rótulos nos sliders e o painel Modo Aula fecha por `Esc` ou clique fora.
O Modo Treinamento segue a sequência 1 (observação) → 2 (leitura e hipótese) →
3 (formulário e parecer).

---

## 📡 Endpoints REST da API

| Rota | Método | Descrição |
| :--- | :---: | :--- |
| `/` | `GET` | SPA Web Industrial completa (HTML5 / Tailwind / Chart.js) |
| `/api/health` | `GET` | Health check da aplicação e versão |
| `/api/simular` | `POST` | Executa o balanço estático dos 7 nós termodinâmicos e a cascata de exergia por componente (campo `exergia`: nós A–G, 8 destruições İ, η_ex e İ_total) |
| `/api/frota` | `GET` | Retorna o painel da frota de compressores (`?n_compressores=N&fad_unitario=X`) |
| `/api/modelos-comerciais` | `GET` | Retorna compressores, secadoras, filtros e equipamentos padrão do editor |
| `/api/frota/composicao` | `POST` | Valida requisitos, quantidades, setpoints, secagem, filtragem e vasos e aplica a filosofia “X de Y” à simulação |
| `/api/layout/dxf` | `POST` | Valida máquinas, vasos, posições e colisões e exporta planta e utilidades em DXF, em metros |
| `/api/frotas-salvas` | `GET`, `POST` | Lista, cria ou atualiza composições persistentes de frota |
| `/api/frotas-salvas/:id` | `GET`, `DELETE` | Consulta ou exclui uma composição salva, sem alterar a frota ativa |
| `/api/pi/snapshot` | `GET` | Snapshot instantâneo das tags OSIsoft PI do ponto de operação atual |
| `/api/pi/importar/analisar` | `POST` | Importa CSV/JSON longo ou largo, normaliza aliases/unidades/qualidade, alinha observações e executa EKF e diagnóstico compatível |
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

O editor define quantidades instalada e em serviço por modelo, permitindo filosofias
“X de Y”, como 2 de 3 e 3 de 3. A API devolve FAD instalada e ativa, reserva,
menor quantidade em serviço capaz de atender à demanda e total instalado com a
reserva atual. Somente as máquinas ativas entram na FAD de serviço e acumulam horas
e dano de operação. Frotas antigas sem esses campos são lidas com todas as unidades
em serviço.

A navegação superior organiza o trabalho em seis fases: requisitos e consumos,
frota e filosofia, tratamento de ar, layout, controle e monitoramento. A mesma
composição alimenta todas as fases e pode ser salva para edição posterior.

Os catálogos versionados em `catalogo/` contêm **22 compressores de 12
fabricantes** da Ásia, Europa e Américas, com vazões de 0,24 a 50,70 m³/min,
11 secadoras e 7 filtros. Cada compressor tem país de origem, fonte dos dados,
fonte das dimensões e link de manual/documentação; distribuidores são
identificados como tais. A busca filtra por fabricante, pressão, qualidade e
vazão unitária. A coluna em Nm³/h usa apenas a conversão FAD ×60 e lembra que
as condições de referência precisam ser confirmadas na fonte.

Os requisitos incluem demanda e pico, pressão, qualidade, ponto de orvalho,
perdas, margem e autonomia. A demanda de tratamento considera perdas e margem;
na PSA, a purga editável também entra na vazão requerida dos compressores. As
secadoras comerciais são validadas por tecnologia, capacidade, pressão e PDP:
PSA gera duas torres, tambor rotativo e refrigeração geram um pacote. Tambor por
calor da compressão exige compressores isentos de óleo compatíveis. Modelos
personalizados continuam disponíveis com dados explícitos.

A filtragem oferece linhas comuns ou por trem, pré-filtro coalescente, filtro final
e carvão ativado. A capacidade nominal UD+ é corrigida pela pressão com a tabela
do fabricante, incluindo interpolação. Vasos têm quantidade, volume e distribuição;
quando autonomia e pressão mínima são informadas, a API calcula o volume total por
balanço isotérmico explícito, sem margem adicional. Sem esses dados, apresenta
somente volume geométrico.

A planta e o 3D incluem todos os equipamentos. A axonométrica apresenta
ilustrações paramétricas próprias: pacotes com skid, painéis, venezianas e
controlador; vasos com cabeçotes arredondados e suportes; manifolds PSA;
secadoras e filtros diferenciados por forma. Os envelopes continuam sendo os
dados de catálogo; cores e detalhes são ilustrativos, não réplicas OEM nem
posições documentadas de portas/bocais. Posições são ajustáveis por arrasto,
coordenadas X/Y, botões e setas do teclado, com passo configurável, encaixe
opcional e rotação de máquinas em múltiplos de 90°. O botão de renderização
gera um PNG de 2400×1600 com todo o modelo e as utilidades.
Há temas claro, escuro, Areia e Grafite suavizados, persistidos no navegador; o modo
automático escolhe as variantes suaves conforme a preferência do sistema.

O painel superior do layout alterna **Esquemático/Realista**. O modo realista
monta a cena da frota editável com os 17 GLBs locais de
`figuras_blender/compressores/modelos/`: 12 referências de fabricante e cinco
tipos de acessórios. Posições, rotações e tecnologia de secagem alimentam o GLB
combinado, disponível para download. As referências são ajustadas ao envelope
do modelo selecionado; não são réplicas OEM nem desenhos de montagem.

A área também oferece três renders Full HD e os arquivos `.blend`/GLB de
referência. O servidor entrega os artefatos em `/renders` e o componente local
`@google/model-viewer` 4.4.0 em `/vendor`, sem depender de CDN para a cena 3D.
A montagem usa um único buffer binário com offsets absolutos e alinhamento de
4 bytes. `scripts/validar_glb_realista.mjs` valida as referências do GLB e
`scripts/validar_layout_realista_chrome.mjs` exercita a cena real no Chrome.

O DXF contém camadas para máquinas, vasos, secagem, filtragem, afastamentos, ar
úmido, ar seco, alimentação/retorno de água, lubrificação e textos. As rotas ligam
compressores, secadoras e vasos conforme a distribuição comum ou por trem; coletores
comuns só aparecem quando participam da filosofia selecionada. A água usa coletores
com ramais por máquina. A lubrificação é um circuito local fechado de cada pacote —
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

