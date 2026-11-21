# Relatório de Infraestrutura para Plataforma Industrial Open-Source no Brasil

> **Revisão documental (21/11/2026):** documento sincronizado com BKA-07; registros históricos preservados.
> Para o estado atual do projeto, consultar `README.md`, `CONTEXTO_kimi.md` e `CHANGELOG.md` (BKA-07).

**Autor:** Marcelo Moreira Mejias, líder da equipe de suporte técnico
**Data:** 07 de julho de 2026

Este documento apresenta uma análise detalhada sobre o ecossistema brasileiro de hospedagem de código aberto, incluindo iniciativas governamentais, ferramentas disponíveis e provedores de infraestrutura (VPS) locais. O objetivo é fornecer embasamento técnico para a criação de um ambiente de avaliação de processos e exergia de plantas industriais, garantindo soberania de dados, proteção contra apropriação comercial e conformidade com as leis de segurança da informação, como a LGPD.

## 1. O Ecossistema Governamental Brasileiro de Código Aberto

Atualmente, o governo federal brasileiro **não possui uma plataforma centralizada e pública (como um "GitHub estatal") aberta para hospedagem de projetos da sociedade civil** [1]. No entanto, existem iniciativas importantes de incentivo ao software livre na administração pública.

### O Software Público Brasileiro (SPB)
O Portal do Software Público Brasileiro foi criado em 2007 para promover o compartilhamento de soluções entre os poderes da União, Estados e Municípios [2]. A iniciativa visa racionalizar gastos com TI, evitar o aprisionamento tecnológico (vendor lock-in) e aumentar a segurança por meio da transparência do código.

Segundo a legislação vigente (Portaria STI/MP nº 46/2016 e Lei nº 14.063/2021), sistemas desenvolvidos exclusivamente pela administração pública devem ser regidos por licenças de código aberto [2]. O catálogo do SPB conta com dezenas de soluções, como o SIMEC (planejamento orçamentário) e o GSAN (gestão de saneamento) [3].

### Repositórios Governamentais Atuais
O Governo Eletrônico Federal mantém seus projetos públicos principalmente em plataformas estrangeiras. O perfil oficial `@govbr` no GitHub (empresa americana) hospeda projetos como a biblioteca `wsin.govbr` e o `catalogo-govbr` [4]. Algumas ferramentas, como a barra dinâmica do governo, foram migradas para instâncias privadas de GitLab mantidas pelo próprio portal do Software Público [4].

Instituições acadêmicas, como a Universidade Federal de Goiás (UFG), mantêm suas próprias instâncias auto-hospedadas de plataformas como o GitLab para controle de versão interno [5].

## 2. Ferramentas de Hospedagem: Gitea vs. Forgejo

Para criar uma plataforma colaborativa similar ao Linux, independente de grandes corporações estrangeiras, a auto-hospedagem é o caminho ideal. Duas ferramentas se destacam nesse cenário: Gitea e Forgejo.

### Contexto da Separação
O Gitea nasceu como um *fork* do projeto Gogs em 2016. Em outubro de 2022, a gestão do Gitea foi transferida para uma entidade comercial, o que gerou preocupações na comunidade sobre o futuro do projeto [6]. Como resposta, um grupo de desenvolvedores criou o **Forgejo**, um *fork* do Gitea, sob a governança da Codeberg e.V., uma associação sem fins lucrativos sediada na Alemanha [7].

### Comparativo Técnico e de Governança

A tabela abaixo detalha as diferenças cruciais entre as duas plataformas:

| Característica | Gitea | Forgejo |
| :--- | :--- | :--- |
| **Governança** | Empresa comercial (*company-backed*) [6] | Associação sem fins lucrativos (Codeberg e.V.) [7] |
| **Licenciamento** | MIT / Modelo *Open Core* [8] | GPL v3+ / Foco 100% Software Livre [9] |
| **Tomada de Decisão** | Corporativa | Democrática e transparente [8] |
| **Leveza e Desempenho** | Alto (escrito em Go) | Alto (escrito em Go) |
| **Recursos de CI/CD** | Gitea Actions | Forgejo Actions (nativo) |
| **Federação (ActivityPub)** | Não prioritário | Em desenvolvimento ativo [9] |

### Recomendação para a Plataforma Industrial
Para o seu objetivo de criar uma plataforma protegida contra exploração comercial, o **Forgejo é a escolha superior**. A licença GPL v3+ adotada pelo Forgejo a partir da versão 9.0 garante que qualquer software derivado também seja de código aberto [9]. Além disso, a governança por uma associação sem fins lucrativos garante que o projeto não será privatizado no futuro, alinhando-se perfeitamente com a filosofia do GNU/Linux que você busca.

## 3. Infraestrutura Nacional (VPS)

Para garantir a segurança contra bloqueios geopolíticos e manter os dados em território nacional, é imprescindível hospedar o Forgejo em um *Virtual Private Server* (VPS) com *datacenter* no Brasil.

### Análise de Provedores em 2026

Uma análise recente do mercado de VPS no Brasil destaca provedores que oferecem cobrança em Real, baixa latência e conformidade com a LGPD [10].

1. **Audaks Cloud**: Focada no mercado B2B, oferece VPS a partir de R$ 39,90 mensais com discos NVMe *enterprise* e recursos dedicados. Possui *datacenter* Tier III em São Paulo e suporte técnico especializado, sendo ideal para aplicações críticas como a plataforma industrial [10].
2. **Locaweb**: Empresa tradicional que oferece planos agressivos (a partir de R$ 15,90 mensais em promoções) com infraestrutura em São Paulo. É uma opção sólida, embora o suporte possa ser menos especializado em arquiteturas *open-source* complexas [11].
3. **KingHost**: Focada em PMEs, oferece bons recursos e suporte nacional, mas com um catálogo de nuvem mais restrito [10].
4. **HostDime Brasil**: Possui *datacenter* Tier III na Paraíba e certificações ISO de segurança. É focada em clientes *enterprise* (como tribunais e Unimed), operando com vendas consultivas [10].

Provedores internacionais como a Hostinger, apesar de oferecerem preços baixos, frequentemente alocam clientes brasileiros em *datacenters* nos EUA ou Europa, o que contraria o requisito de soberania de dados [10].

## 4. Arquitetura e Governança Propostas

Com base nas informações levantadas, proponho a seguinte estrutura para o seu projeto de avaliação de processos industriais:

### Arquitetura Tecnológica
*   **Hospedagem Base**: Contratação de um VPS na Audaks Cloud ou Locaweb (ambas com *datacenter* no Brasil).
*   **Plataforma de Código**: Instalação do Forgejo para gerenciar os módulos de equipamentos (VIs).
*   **Espelhamento (Opcional)**: Configuração de um espelho automático para o GitHub ou Codeberg, garantindo visibilidade global para atrair desenvolvedores, mas mantendo o repositório mestre no Brasil.

### Governança e Proteção
*   **Licenciamento AGPL v3**: Ao licenciar seus módulos VIs sob a *Affero General Public License* (AGPL), você garante que qualquer empresa que modifique e ofereça a plataforma como serviço (SaaS) seja obrigada a publicar o código-fonte modificado. Isso impede a criação de versões proprietárias pagas a partir do seu trabalho.
*   **Financiamento Coletivo**: Utilização de plataformas como Liberapay ou Open Collective para receber doações de entusiastas e empresas que se beneficiam da plataforma, garantindo a sustentabilidade financeira do projeto sem a necessidade de fechar o código.
*   **Privacidade e LGPD**: A plataforma deve ser desenvolvida com *Privacy by Design*, incluindo avisos explícitos de *cookies* e garantindo que dados operacionais de plantas industriais (que podem ser sensíveis) não sejam expostos publicamente sem anonimização.

## Referências

[1] Governo Federal do Brasil. "Software Público". Disponível em: https://www.gov.br/governodigital/pt-br/plataformas-e-servicos-digitais/software-publico
[2] Governo Federal do Brasil. "O que é o Software Público Brasileiro". Disponível em: https://www.gov.br/governodigital/pt-br/plataformas-e-servicos-digitais/software-publico
[3] Portal do Software Público Brasileiro. "Catálogo de Software". Disponível em: https://softwarepublico.gov.br/social/search/software_infos
[4] Governo Eletrônico. "GitHub - govbr". Disponível em: https://github.com/govbr
[5] Universidade Federal de Goiás. "Plataforma de Hospedagem de Código-fonte". Disponível em: https://git.cercomp.ufg.br/
[6] Contabo. "Gitea vs Forgejo 2026: What’s the Difference and Which to Self-Host?". Disponível em: https://contabo.com/blog/gitea-vs-forgejo/
[7] Forgejo. "Comparison with other Forges". Disponível em: https://forgejo.org/compare/
[8] Codeberg. "Governance and transparency". Disponível em: https://codeberg.org/forgejo/governance/
[9] Forgejo. "Forgejo FAQ". Disponível em: https://forgejo.org/faq/
[10] Audaks. "Melhores VPS Brasil 2026: Ranking + Comparativo Real". Disponível em: https://audaks.com.br/blog/melhores-vps-brasil-2026-comparativo-honesto
[11] Locaweb. "Servidor VPS". Disponível em: https://www.locaweb.com.br/servidor-vps/
