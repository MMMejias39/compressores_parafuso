# Alternativas Independentes de Jurisdição Americana para Software Livre

> **Revisão documental (21/11/2026):** documento sincronizado com BKA-07; registros históricos preservados.
> Para o estado atual do projeto, consultar `README.md`, `CONTEXTO_kimi.md` e `CHANGELOG.md` (BKA-07).

**Documento preparado para:** Marcelo Moreira Mejias, líder de suporte técnico
**Data:** 07 de julho de 2026
**Objetivo:** Apresentar alternativas de licenças, plataformas e modelos de governança que não dependem da jurisdição americana (especialmente da FSF/GNU)

---

## 1. Problema Identificado

A dependência de licenças e infraestrutura americana (como GNU/GPL e GitHub) expõe projetos open-source a riscos geopolíticos:

- **Bloqueios por sanções**: EUA pode bloquear acesso a tecnologias, dados e serviços
- **Apropriação de dados**: Jurisdição americana permite acesso governamental a dados
- **Vulnerabilidade de países em desenvolvimento**: Falta de autonomia tecnológica
- **Dependência de corporações**: GitHub (Microsoft), GitLab (corporativo)

---

## 2. Licenças Independentes de Jurisdição Americana

### 2.1 EUPL (European Union Public Licence) - RECOMENDADO

**Origem:** Comissão Europeia (2007)
**Jurisdição:** Lei europeia (não americana)
**Versão atual:** 1.2 (2017)
**Status:** OSI Certified desde 2009

#### Características Principais

| Aspecto | Detalhes |
|--------|----------|
| **Independência** | Criada especificamente para não depender de lei americana |
| **Multilíngue** | Disponível em 22 idiomas europeus (incluindo português) |
| **Copyleft** | Força compartilhamento de modificações (similar a GPL) |
| **Compatibilidade** | Compatível com GPL v3 (pode combinar código EUPL + GPL) |
| **Proteção** | Limitações de responsabilidade precisas conforme lei europeia |
| **Terminologia** | Terminologia de propriedade intelectual conforme lei europeia |

#### Por Que EUPL é Superior para Seu Caso

1. **Não depende dos EUA**: Criada pela Comissão Europeia, não pela FSF americana
2. **Proteção contra bloqueios**: Jurisdição europeia oferece proteção legal diferente
3. **Reconhecimento oficial**: Usada por instituições públicas europeias
4. **Compatibilidade com GPL**: Você pode combinar código EUPL com GPL se necessário
5. **Multilíngue**: Texto legal em português disponível

#### Comparação: EUPL vs GPL v3

| Critério | EUPL | GPL v3 |
|----------|------|--------|
| **Origem** | Comissão Europeia | FSF (EUA) |
| **Jurisdição** | Lei europeia | Lei americana (Delaware) |
| **Idiomas** | 22 idiomas | Principalmente inglês |
| **Copyleft** | Sim | Sim |
| **Compatibilidade** | Compatível com GPL | Compatível com EUPL |
| **Proteção geopolítica** | ✓ Sim | ✗ Não |

#### Como Usar EUPL

```markdown
## Licença

Este projeto é licenciado sob a European Union Public Licence (EUPL) v1.2.

Você pode usar, modificar e distribuir este software livremente,
desde que:
1. Mantenha a licença EUPL em derivados
2. Publique o código-fonte modificado
3. Respeite os direitos dos autores originais

Veja o arquivo LICENSE para o texto completo em português.

Mais informações: https://eupl.eu/
```

---

### 2.2 Outras Alternativas Não-Americana

#### CERN Open Hardware Licence (OHL)
- **Origem**: CERN (Organização Europeia de Pesquisa Nuclear)
- **Foco**: Hardware e software científico
- **Vantagem**: Reconhecida internacionalmente, não depende de EUA

#### Licenças Brasileiras Emergentes
- **Lei 14.063/2021**: Estabelece que software desenvolvido pela administração pública deve ser open-source
- **Iniciativa**: Criar licença brasileira de software livre (em discussão)

---

## 3. Plataformas Descentralizadas (Não Dependem de Servidores Centralizados)

### 3.1 Radicle - Plataforma P2P Descentralizada

**O que é:** Plataforma peer-to-peer (P2P) para desenvolvimento colaborativo, similar a GitHub mas completamente descentralizada.

**Características:**

| Aspecto | Detalhes |
|--------|----------|
| **Arquitetura** | Peer-to-peer (P2P), sem servidor central |
| **Controle** | Usuários controlam seus dados completamente |
| **Replicação** | Repositórios replicados entre pares |
| **Criptografia** | Assinatura digital de todos os commits |
| **Offline-first** | Funciona sem internet (dados locais) |
| **Licença** | GPLv3 + Apache 2.0 |
| **Linguagem** | Rust (backend), TypeScript (frontend) |

#### Como Funciona

```
Desenvolvedor A (máquina local)
    ↓
Protocolo Radicle Link (P2P)
    ↓
Desenvolvedor B (máquina local)
    ↓
Desenvolvedor C (máquina local)

Sem servidor central, sem GitHub, sem Microsoft
```

#### Vantagens para Seu Projeto

1. ✓ **Sem dependência de servidor central**: Funciona com nós distribuídos
2. ✓ **Sem bloqueios geopolíticos**: Não pode ser censurado por nenhum país
3. ✓ **Dados sempre locais**: Você controla tudo
4. ✓ **Criptografia nativa**: Assinatura digital de commits
5. ✓ **Offline-first**: Funciona sem internet
6. ✓ **Open-source**: Código aberto (GPLv3 + Apache 2.0)

#### Desvantagens

1. ✗ Ainda em desenvolvimento (versão 1.9.1 em maio 2026)
2. ✗ Comunidade menor que GitHub
3. ✗ Menos ferramentas integradas (CI/CD ainda em desenvolvimento)
4. ✗ Curva de aprendizado maior

#### Quando Usar Radicle

- Projetos que valorizam **máxima descentralização e privacidade**
- Equipes distribuídas que querem **independência de plataformas centralizadas**
- Projetos críticos que precisam de **resiliência contra censura**

---

### 3.2 Forgejo (Auto-hospedável) + VPS Brasileiro

**Alternativa mais prática** que Radicle para começar:

- Hospede Forgejo em VPS brasileiro (Audaks, Locaweb)
- Você controla a infraestrutura
- Sem dependência de GitHub/Microsoft
- Compatível com Git padrão

**Vantagens:**
- ✓ Mais maduro que Radicle
- ✓ Fácil de instalar e gerenciar
- ✓ Compatível com ferramentas existentes
- ✓ Suporte técnico disponível

---

## 4. Modelos de Governança Descentralizados

### 4.1 Cooperativas de Tecnologia (Modelo Brasileiro)

**Exemplos no Brasil:**

#### LibreCode
- **Modelo**: Cooperativa digital de desenvolvimento de software livre
- **Foco**: Soluções de software livre com impacto social
- **Produtos**: LibreSign (assinatura digital)
- **Governança**: Democrática entre cooperados
- **Financiamento**: Venda de serviços, suporte, consultoria

#### EITA! (Cooperativa de Trabalho)
- **Modelo**: Cooperativa de educação, informação e tecnologia para autogestão
- **Foco**: Tecnologia solidária, software livre
- **Projetos**: Aplicativos para comunidades extrativistas
- **Governança**: Coletiva, decisões democráticas
- **Financiamento**: Projetos comunitários, doações

#### Vantagens do Modelo Cooperativo

1. ✓ **Governança democrática**: Decisões coletivas, não corporativas
2. ✓ **Sustentabilidade**: Financiamento por serviços, não por venture capital
3. ✓ **Proteção contra apropriação**: Estrutura legal impede privatização
4. ✓ **Alinhamento com valores**: Impacto social, não lucro máximo
5. ✓ **Independência**: Não depende de investidores externos

#### Como Estruturar Uma Cooperativa

```
Passo 1: Registrar como cooperativa (CNPJ)
    ↓
Passo 2: Definir estatuto social
    ↓
Passo 3: Estabelecer governança (assembleias, votações)
    ↓
Passo 4: Criar fluxo de receita (serviços, doações)
    ↓
Passo 5: Distribuir lucros entre cooperados
```

---

### 4.2 Blockchain para Governança (Futuro)

**Conceito:** Usar blockchain para votações descentralizadas e transparentes.

**Exemplo:** Arweave (blockchain permanente para dados)

**Vantagens:**
- ✓ Imutabilidade: Decisões registradas permanentemente
- ✓ Transparência: Todos veem as votações
- ✓ Descentralização: Sem autoridade central
- ✓ Resistência a censura: Dados replicados globalmente

**Desvantagens:**
- ✗ Complexidade técnica alta
- ✗ Custos de transação
- ✗ Ainda experimental para governança

**Recomendação:** Considerar para futuro, não para início do projeto.

---

## 5. Sustentabilidade Financeira Descentralizada

### 5.1 Modelos de Financiamento

| Modelo | Descrição | Exemplo |
|--------|-----------|---------|
| **Liberapay** | Doações recorrentes de apoiadores | Forgejo usa Liberapay |
| **Open Collective** | Plataforma de financiamento comunitário | Muitos projetos open-source |
| **Patreon** | Apoio mensal de fãs/usuários | Criadores de conteúdo |
| **Crowdfunding** | Financiamento de projetos específicos | Kickstarter |
| **Grants** | Bolsas de fundações/governos | Linux Foundation, Mozilla |
| **Serviços** | Venda de suporte, consultoria, treinamento | LibreCode, EITA |
| **Cooperativa** | Distribuição de lucros entre membros | EITA, LibreCode |

### 5.2 Estratégia Recomendada para Seu Projeto

```
Fase 1 (Início - Meses 1-6):
├─ Financiamento: Doações via Liberapay + Open Collective
├─ Modelo: Voluntariado + pequenas doações
└─ Meta: Cobrir custos de infraestrutura (VPS)

Fase 2 (Crescimento - Meses 6-12):
├─ Financiamento: Serviços de suporte + consultoria
├─ Modelo: Cooperativa informal de desenvolvedores
└─ Meta: Sustentabilidade básica

Fase 3 (Maturidade - Ano 2+):
├─ Financiamento: Cooperativa formal + grants + serviços
├─ Modelo: Estrutura legal de cooperativa
└─ Meta: Equipe dedicada, desenvolvimento contínuo
```

---

## 6. Arquitetura Final Recomendada

### Stack Tecnológico

```
┌─────────────────────────────────────────────────────────┐
│        PLATAFORMA INDUSTRIAL OPEN-SOURCE BRASIL         │
│                                                         │
│  Licença: EUPL v1.2 (não americana)                    │
│  Governança: Cooperativa digital brasileira            │
│  Hospedagem: VPS em São Paulo (Audaks/Locaweb)        │
│  Repositório: Forgejo (auto-hospedável)               │
│  Backup: Radicle (P2P descentralizado)                │
│  Financiamento: Liberapay + Open Collective + Serviços│
└─────────────────────────────────────────────────────────┘
```

### Componentes

1. **Licença**: EUPL v1.2
   - Independente de jurisdição americana
   - Proteção contra apropriação comercial
   - Compatível com GPL se necessário

2. **Plataforma de Código**: Forgejo
   - Auto-hospedável em VPS brasileiro
   - Controle total dos dados
   - Sem dependência de GitHub/Microsoft

3. **Descentralização**: Radicle (futuro)
   - Espelhamento P2P do repositório
   - Resiliência contra censura
   - Backup automático

4. **Governança**: Cooperativa Digital
   - Decisões democráticas
   - Transparência radical
   - Sustentabilidade financeira

5. **Financiamento**: Múltiplas Fontes
   - Liberapay (doações)
   - Open Collective (financiamento comunitário)
   - Serviços (suporte, consultoria, treinamento)
   - Grants (fundações, governo)

---

## 7. Próximos Passos Concretos

### Mês 1-2: Preparação
- [ ] Registrar cooperativa (CNPJ)
- [ ] Escolher EUPL v1.2 como licença
- [ ] Contratar VPS Audaks (R$ 39,90/mês)
- [ ] Instalar Forgejo no VPS

### Mês 2-3: Lançamento
- [ ] Criar repositório inicial em Forgejo
- [ ] Publicar documentação (README, CONTRIBUTING, GOVERNANCE)
- [ ] Configurar Liberapay para doações
- [ ] Criar Open Collective

### Mês 3-6: Comunidade
- [ ] Recrutar primeiros desenvolvedores
- [ ] Estabelecer governança (assembleias mensais)
- [ ] Documentar decisões publicamente
- [ ] Criar roadmap comunitário

### Mês 6+: Escalabilidade
- [ ] Avaliar Radicle para descentralização
- [ ] Formalizar cooperativa
- [ ] Oferecer serviços (suporte, treinamento)
- [ ] Buscar grants de fundações

---

## 8. Conclusão

Para criar uma plataforma verdadeiramente independente de bloqueios geopolíticos e apropriação comercial:

**Recomendações Finais:**

1. ✓ **Licença**: EUPL v1.2 (não americana, reconhecida internacionalmente)
2. ✓ **Plataforma**: Forgejo em VPS brasileiro (controle total)
3. ✓ **Governança**: Cooperativa digital (democrática, sustentável)
4. ✓ **Financiamento**: Múltiplas fontes (doações + serviços)
5. ✓ **Descentralização**: Radicle como backup futuro (P2P resiliente)

Esse modelo garante:
- ✓ Soberania de dados (Brasil)
- ✓ Independência geopolítica (não americana)
- ✓ Proteção contra apropriação (EUPL + cooperativa)
- ✓ Sustentabilidade (múltiplas receitas)
- ✓ Resiliência (descentralização)

---

## Referências

[1] European Commission. "European Union Public Licence". https://eupl.eu/
[2] Radicle. "The sovereign forge". https://radicle.dev/
[3] LibreCode. "Cooperativismo e Tecnologia". https://librecode.coop/
[4] EITA. "Artigo analisa cooperativas de software livre". https://eita.coop.br/
[5] Open Collective. "Raise, manage and disburse money". https://opencollective.com/
[6] Liberapay. "Receba apoio financeiro". https://en.liberapay.com/
