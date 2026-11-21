# Pesquisa: Iniciativas Governamentais Brasileiras de Software Livre

> **Revisão documental (21/11/2026):** documento sincronizado com BKA-07; registros históricos preservados.
> Para o estado atual do projeto, consultar `README.md`, `CONTEXTO_kimi.md` e `CHANGELOG.md` (BKA-07).

## 1. Software Público Brasileiro

### O que é
O **Software Público Brasileiro** é um tipo específico de software livre que atende às necessidades de modernização da administração pública de qualquer dos Poderes da União, dos Estados, do Distrito Federal e dos Municípios.

### Portal
- **URL**: https://softwarepublico.gov.br/
- **Criação**: 12 de abril de 2007
- **Softwares catalogados**: 81 soluções (conforme informações mais recentes)
- **Categorias**: Administração, Educação, Saúde, Energia, Infraestrutura, Saneamento, etc.

### Características
- ✓ Ambiente de compartilhamento de software
- ✓ Foco em gestão de recursos e gastos de TI racionalizada
- ✓ Amplificação de parcerias entre órgãos públicos
- ✓ Reforço da política de software livre no setor público
- ✓ Acesso por outros países (Uruguai, Argentina, Portugal, Venezuela, Chile, Paraguai)

### Legislação
- **Portaria STI/MP nº 46** (28/09/2016, alterada pela Portaria SGD/ME nº 3 de 27/06/2019): dispõe sobre disponibilização de Software Público Brasileiro
- **Lei nº 14.063** (23/09/2021): Art. 16 estabelece que sistemas desenvolvidos exclusivamente pela administração pública são regidos por licença de código aberto

### Benefícios
1. **Economia de recursos**: Redução de custos em contratações de TI
2. **Independência de fornecedores**: Evita aprisionamento tecnológico
3. **Segurança**: Código aberto permite auditoria completa
4. **Compartilhamento de conhecimento**: Inovações compartilhadas entre todos

### Processo de Disponibilização
1. Ler a Portaria Nº 46
2. Ler o Manual do Ofertante
3. Encaminhar email para deopc@economia.gov.br com:
   - Objetivo do software
   - Modelo de licenciamento
   - Endereço do repositório atual

### Exemplos de Softwares Catalogados
- SIMEC: Sistema Integrado de Planejamento Orçamento e Finanças
- GSAN: Sistema Integrado de Gestão de Serviços de Saneamento
- Guarux: Sistema operacional baseado em Linux para educação especial
- Noosfero Gov: Plataforma web para redes de colaboração
- Jaguar: Framework Java EE

---

## 2. GitHub Oficial do Governo Eletrônico Federal

### Informações
- **URL**: https://github.com/govbr
- **Organização**: Governo Eletrônico Federal Brasileiro
- **Repositórios**: 17 repositórios públicos
- **Seguidores**: 74
- **Contato**: govbr@planejamento.gov.br

### Repositórios Principais
1. **wsin.govbr**: Biblioteca Java para acessar serviços de publicação do Diário Oficial da União
2. **barra.govbr**: Barra dinâmica do governo brasileiro (migrada para GitLab)
3. **suindara.govbr**: Gerenciador de conteúdos acessível e open source
4. **catalogo-govbr**: Catálogo de Interoperabilidade do Governo Federal
5. **conectagov-interface**: Interface para http://conecta.gov.br

### Observação Importante
O GitHub é uma plataforma **americana**, não brasileira. Alguns projetos já foram migrados para GitLab (ex: barra.govbr migrou para https://portal.softwarepublico.gov.br/gitlab/govbr/barra-govbr)

---

## 3. Plataformas Brasileiras de Hospedagem de Código

### Gitea
- **Tipo**: Auto-hospedável, open-source
- **Licença**: MIT
- **Características**: Leve, fácil de instalar, roda em qualquer servidor
- **Vantagem**: Você controla todos os dados e infraestrutura
- **Documentação**: https://docs.gitea.com/

### Forgejo
- **Tipo**: Fork comunitário do Gitea
- **Licença**: AGPL v3
- **Foco**: Privacidade e descentralização
- **Vantagem**: Mais proteção contra apropriação comercial

### GitLab Community Edition
- **Tipo**: Auto-hospedável, open-source
- **Licença**: AGPL v3
- **Características**: Mais robusta, mas mais pesada que Gitea
- **Documentação**: https://about.gitlab.com/

### Exemplos de Gitea Institucional no Brasil
- **git.cercomp.ufg.br**: Plataforma de hospedagem de código-fonte da Universidade Federal de Goiás

---

## 4. Provedores VPS Brasileiros

### Opções Recomendadas
1. **Locaweb**: Hospedagem VPS com datacenter no Brasil
2. **KingHost**: VPS confiável a partir de R$ 34/mês
3. **Hostinger Brasil**: VPS KVM gerenciado, com descontos
4. **Masterhost**: Oferece GitLab auto-hospedado em VPS

### Características Desejáveis
- ✓ Datacenter no Brasil
- ✓ Acesso root completo
- ✓ SSD NVMe
- ✓ Backup automático
- ✓ Suporte técnico em português

---

## 5. Recomendação para o Projeto

### Arquitetura Sugerida
1. **Repositório Principal**: Gitea ou Forgejo em VPS brasileiro
2. **Espelhamento**: GitHub como backup/visibilidade pública (opcional)
3. **Licença**: AGPL v3 para máxima proteção contra apropriação comercial
4. **Governança**: Associação/Cooperativa brasileira para gerenciar o projeto

### Vantagens
- ✓ Dados sob jurisdição brasileira
- ✓ Independência de plataformas estrangeiras
- ✓ Proteção contra bloqueios geopolíticos
- ✓ Modelo comunitário similar ao Linux
- ✓ Financiamento por doações e interesse de empresas

---

## 6. Próximos Passos

1. Escolher entre Gitea ou Forgejo
2. Selecionar provedor VPS brasileiro
3. Instalar e configurar plataforma
4. Estruturar repositório com boas práticas open-source
5. Documentar licença AGPL v3
6. Criar guia de contribuição
7. Estabelecer governança comunitária


---

## 7. Comparação Detalhada: Gitea vs Forgejo

### Contexto da Divergência
- **Gitea**: Projeto original (forked de Gogs em 2016), **company-backed**
- **Forgejo**: Fork comunitário criado em outubro de 2022 por contribuidores preocupados com o controle corporativo
- **Razão do fork**: Transferência do Gitea para uma entidade comercial levou à criação de Forgejo sob a non-profit **Codeberg e.V.** (Berlim, Alemanha)

### Governança e Licença

| Aspecto | Gitea | Forgejo |
|--------|-------|---------|
| **Governança** | Company-backed | Community-governed (Codeberg e.V.) |
| **Licença** | MIT (v9.0+) / Open Core | GPL v3+ (v9.0+) / FOSS-first |
| **Transparência** | Limitada | Radical transparency |
| **Decisões** | Corporativa | Democrática (votação comunitária) |
| **Funding** | Unclear | Transparently documented |
| **Controle de domínios** | Empresa | Non-profit Codeberg e.V. |

### Características Técnicas

| Característica | Gitea | Forgejo |
|---|---|---|
| **Linguagem** | Go | Go |
| **Peso** | Leve | Leve |
| **Compatibilidade** | — | Altamente compatível com Gitea |
| **Migração** | Possível em ambos os sentidos | Documentada |
| **Suporte a Raspberry Pi** | Sim | Sim |
| **Imagens container** | Sim | Sim |
| **Pacotes distribuição** | Sim | Sim |

### Roadmap e Direcionalidade

**Gitea:**
- Foco em amplo ecossistema
- Adoção corporativa
- Integração com ferramentas enterprise

**Forgejo:**
- **Forge Federation** (ActivityPub) - em desenvolvimento
- **Forgejo Actions** - CI/CD nativa
- Foco em privacidade e descentralização
- Comunidade-driven improvements

### Recomendação para o Projeto

**Recomendação: FORGEJO**

**Razões:**
1. ✓ **Proteção contra apropriação comercial**: GPL v3+ força derivados a serem open-source
2. ✓ **Governança comunitária**: Alinhado com modelo Linux/GNU
3. ✓ **Non-profit steward**: Codeberg e.V. garante longevidade
4. ✓ **Transparência radical**: Decisões públicas, financiamento documentado
5. ✓ **Foco FOSS**: Prioriza software livre puro (sem Open Core)
6. ✓ **Compatibilidade**: Drop-in replacement para Gitea se necessário

---

## 8. Provedores VPS Brasileiros - Análise Comparativa 2026

### Ranking Top 5 para Hospedagem de Plataforma Open-Source

#### 1. **Audaks Cloud** ⭐ RECOMENDADO
**Foco:** Cloud B2B brasileira para software house, ERP, PME técnica

**Características:**
- Preço: a partir de **R$ 39,90/mês**
- Datacenter: Tier III em São Paulo
- Disco: **NVMe enterprise** (padrão em todos os planos)
- CPU: **Dedicada** (não compartilhada)
- Suporte: 24h via WhatsApp em português
- Marketplace: 1-clique com Gitea, GitLab, n8n, PostgreSQL, Redis, Portainer, Grafana, NextCloud, MinIO
- LGPD: Nativa
- Migração: Assistida gratuita

**Vantagens para seu projeto:**
- ✓ Suporte técnico que entende open-source
- ✓ Marketplace com Gitea/Forgejo pré-configurado
- ✓ Infraestrutura 100% brasileira
- ✓ Preço transparente em Real
- ✓ NVMe enterprise garante performance

**Desvantagens:**
- Marca menos conhecida globalmente (vantagem para foco BR)

**Quando escolher:** Ideal para hospedagem de Forgejo/Gitea com suporte técnico especializado

---

#### 2. **Locaweb**
**Foco:** Hospedagem tradicional + cloud generalista

**Características:**
- Preço: a partir de **R$ 15,90/mês** (promoção) / R$ 25,90/mês (renovação)
- Datacenter: São Paulo
- Disco: SSD (não especifica se NVMe)
- CPU: 2-8 vCPUs conforme plano
- Suporte: 24h em português (via WhatsApp, chat, telefone)
- Marca: Consolidada desde 1998
- LGPD: Sim

**Vantagens:**
- ✓ Marca tradicional e confiável
- ✓ Preços competitivos
- ✓ Infraestrutura no Brasil
- ✓ Suporte 24h

**Desvantagens:**
- ✗ Oferta confusa (mistura compartilhada + VPS + dedicado)
- ✗ Suporte considerado lento para B2B técnico
- ✗ Não especifica tipo de disco (SSD vs NVMe)

**Quando escolher:** Se preferir marca consolidada com preço mais agressivo

---

#### 3. **KingHost**
**Foco:** Hospedagem WordPress + VPS para PME

**Características:**
- Preço: a partir de **R$ 34/mês**
- Datacenter: Brasil
- Suporte: Bom em português
- Painel: Próprio, fácil de usar

**Vantagens:**
- ✓ Bom suporte em português
- ✓ Painel intuitivo
- ✓ Foco no mercado BR

**Desvantagens:**
- ✗ Catálogo cloud limitado
- ✗ Preços mais altos que concorrentes
- ✗ Sem DBaaS, K8s gerenciado, GPU

**Quando escolher:** Se quiser suporte BR tradicional

---

#### 4. **Hostinger Brasil**
**Foco:** Hospedagem barata global + VPS B2C/SMB

**Características:**
- Preço: Muito agressivo
- Datacenter: Lituânia/EUA (NÃO Brasil)
- Latência: Alta para Brasil (200ms+)
- Suporte: Não nativo BR

**Desvantagens para seu projeto:**
- ✗ Datacenter fora do Brasil
- ✗ Latência alta
- ✗ Não atende requisito de soberania de dados
- ✗ Suporte não em português nativo

**Quando escolher:** NÃO RECOMENDADO para seu projeto

---

#### 5. **HostDime Brasil**
**Foco:** Servidor dedicado + cloud para enterprise e setor público

**Características:**
- Datacenter: Tier III em João Pessoa-PB
- Certificações: 10+ ISO/SOC
- Clientes: Tribunal de Justiça PB, Unimed
- Preço: Consultivo (não publicado)

**Vantagens:**
- ✓ Certificações específicas
- ✓ Foco em compliance

**Desvantagens:**
- ✗ Datacenter geograficamente distante de SP/RJ
- ✗ Venda consultiva (sem transparência de preço)
- ✗ Foco enterprise (pode ser caro para PME)

**Quando escolher:** Se tiver requisitos regulatórios específicos

---

### Tabela Comparativa Final

| Critério | Audaks | Locaweb | KingHost | Hostinger | HostDime |
|----------|--------|---------|----------|-----------|----------|
| **Preço transparente** | ✓ R$ 39,90+ | ✓ R$ 15,90+ | ✓ R$ 34+ | ✓ | ✗ |
| **Datacenter BR** | ✓ SP Tier III | ✓ SP | ✓ | ✗ | ✓ PB |
| **NVMe enterprise** | ✓ | Parcial | Parcial | ✓ | ✓ |
| **CPU dedicada** | ✓ | Parcial | Parcial | Parcial | ✓ |
| **Suporte 24h PT** | ✓ WhatsApp | ✓ | ✓ | Parcial | ✓ |
| **LGPD nativa** | ✓ | ✓ | ✓ | Parcial | ✓ |
| **Marketplace open-source** | ✓ Gitea/GitLab | ✗ | ✗ | ✗ | ✗ |
| **Foco B2B técnico** | ✓ | Parcial | Parcial | ✗ | ✓ |

---

## 9. Recomendação Final para seu Projeto

### Arquitetura Recomendada

```
┌─────────────────────────────────────────────────────┐
│         PLATAFORMA DE MONITORAMENTO INDUSTRIAL      │
│              (Código Aberto - Brasil)               │
└─────────────────────────────────────────────────────┘
                          │
        ┌─────────────────┼─────────────────┐
        │                 │                 │
    ┌───▼───┐         ┌───▼───┐        ┌───▼────┐
    │Forgejo│         │Gitea  │        │Backup  │
    │(Repo) │         │Mirror │        │GitHub  │
    └───┬───┘         └───┬───┘        └────────┘
        │                 │
        └─────────────────┼─────────────────┐
                          │                 │
                    ┌─────▼──────┐   ┌─────▼──────┐
                    │ Audaks VPS │   │ Locaweb VPS│
                    │ (Principal)│   │  (Backup)  │
                    └────────────┘   └────────────┘

                    Ambos em São Paulo
```

### Stack Técnico Recomendado

1. **Repositório**: **Forgejo** em VPS Audaks Cloud
   - Licença: GPL v3+
   - Governança: Comunitária
   - Hosting: Brasil (São Paulo)

2. **Backup/Espelhamento**: GitHub como mirror público
   - Visibilidade global
   - Backup automático
   - Comunidade internacional

3. **Infraestrutura**: **Audaks Cloud VPS**
   - Plano: Mínimo R$ 39,90/mês (2 vCPU, 2GB RAM, NVMe)
   - Escalável conforme crescimento
   - Suporte técnico 24h em português

4. **Backup de Dados**: Snapshot automático + Locaweb como failover
   - Redundância geográfica (ambos em SP)
   - RTO/RPO baixos

### Próximos Passos Concretos

1. **Contrate VPS Audaks** (R$ 39,90/mês)
   - Escolha plano com 2GB RAM mínimo
   - Solicite instalação de Forgejo via marketplace

2. **Configure Forgejo**
   - Defina licença AGPL v3 no repositório
   - Configure backup automático

3. **Crie repositório inicial**
   - Estrutura de pastas para módulos VI
   - README com guia de contribuição
   - CONTRIBUTING.md com processo de PR

4. **Configure espelhamento GitHub** (opcional)
   - Push automático para backup público
   - Visibilidade para comunidade global

5. **Documente governança**
   - Crie GOVERNANCE.md
   - Defina processo de votação comunitária
   - Estabeleça Code of Conduct

6. **Lance programa de doações**
   - Liberapay (como Forgejo)
   - Patreon
   - Contatos com empresas interessadas

---

## 10. Conclusão

**O governo brasileiro NÃO possui uma plataforma tipo Gitea centralizada**, mas há:

✓ **Software Público Brasileiro** - repositório de softwares livres para administração pública
✓ **GitHub oficial do Governo** (@govbr) - mas é americano
✓ **Iniciativas descentralizadas** - universidades com Gitea próprio (ex: UFG)

**Para seu projeto, a melhor estratégia é:**

1. Usar **Forgejo** (não Gitea) para máxima proteção contra apropriação comercial
2. Hospedar em **VPS brasileiro** (Audaks recomendado)
3. Manter **espelhamento GitHub** para visibilidade global
4. Estruturar como **projeto comunitário open-source** com governança democrática
5. Financiar via **doações + interesse de empresas** (modelo Linux)

Isso garante:
- ✓ Soberania de dados (Brasil)
- ✓ Independência tecnológica
- ✓ Proteção contra apropriação comercial
- ✓ Modelo sustentável comunitário
- ✓ Conformidade LGPD
- ✓ Segurança contra bloqueios geopolíticos
