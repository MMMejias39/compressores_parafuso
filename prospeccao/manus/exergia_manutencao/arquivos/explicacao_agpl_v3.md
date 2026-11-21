# O que é AGPL v3? Explicação Prática

> **Revisão documental (21/11/2026):** documento sincronizado com BKA-07; registros históricos preservados.
> Para o estado atual do projeto, consultar `README.md`, `CONTEXTO_kimi.md` e `CHANGELOG.md` (BKA-07).

## Resumo Executivo

**AGPL v3** (Affero General Public License versão 3) é uma licença de software livre que **força qualquer pessoa ou empresa que modifique seu código E o use como serviço online a publicar o código-fonte modificado**. É a proteção máxima contra apropriação comercial.

---

## Comparação: GPL vs AGPL

### GPL v3 (Licença Tradicional)
A GPL v3 é a licença do Linux e da maioria dos softwares livres. Ela funciona assim:

**Regra Principal:** Se você modificar o código e **distribuir o software** (vender, dar para alguém, publicar), você é obrigado a publicar o código-fonte modificado.

**Exemplo 1 - GPL v3 (Funciona bem):**
```
Você cria um software de análise de exergia (GPL v3)
    ↓
Uma empresa baixa, modifica e vende para seus clientes
    ↓
A GPL força a empresa a publicar o código modificado
    ↓
✓ Funciona! O código volta para a comunidade
```

**Exemplo 2 - GPL v3 (Brecha perigosa):**
```
Você cria um software de análise de exergia (GPL v3)
    ↓
Uma empresa baixa, modifica e cria um SERVIÇO ONLINE
(ex: plataforma SaaS na nuvem)
    ↓
A empresa NÃO distribui o software, apenas oferece acesso online
    ↓
A GPL v3 NÃO força publicação do código!
    ↓
✗ A empresa lucra com seu código sem compartilhar as modificações
```

Essa brecha é chamada de **"Tivoization"** - a empresa oferece o serviço online mas não publica o código modificado.

---

### AGPL v3 (Proteção Máxima)
A AGPL v3 fecha essa brecha. Ela funciona assim:

**Regra Principal:** Se você modificar o código E **oferecê-lo como serviço online** (mesmo sem distribuir), você é obrigado a publicar o código-fonte modificado.

**Exemplo - AGPL v3 (Proteção total):**
```
Você cria um software de análise de exergia (AGPL v3)
    ↓
Uma empresa baixa, modifica e cria um SERVIÇO ONLINE
(ex: plataforma SaaS na nuvem)
    ↓
Qualquer usuário que acessa o serviço online pode solicitar o código
    ↓
A AGPL força a empresa a publicar o código modificado
    ↓
✓ Funciona! O código volta para a comunidade
```

---

## Os 4 Direitos do Software Livre

Toda licença de software livre garante 4 direitos fundamentais:

| Direito | O que significa | Exemplo |
|--------|---|---|
| **Usar** | Você pode usar o software para qualquer finalidade | Usar seu software de análise de exergia em uma planta industrial |
| **Estudar** | Você pode ver como o código funciona | Um engenheiro estuda o algoritmo de cálculo de exergia |
| **Modificar** | Você pode mudar o código para suas necessidades | Adaptar o software para um tipo específico de equipamento |
| **Distribuir** | Você pode compartilhar o software modificado | Publicar uma versão melhorada no repositório |

**A diferença entre GPL e AGPL é QUANDO você é obrigado a compartilhar as modificações:**
- **GPL v3**: Quando você distribui (vende, dá, publica)
- **AGPL v3**: Quando você distribui OU oferece como serviço online

---

## Cenários Práticos para Seu Projeto

### Cenário 1: Empresa Usa Seu Software Internamente (Ambas as licenças)

```
Sua plataforma: AGPL v3
    ↓
Empresa Petrobras baixa seu software
    ↓
Modifica para seus equipamentos específicos
    ↓
Usa internamente (não publica online, não vende)
    ↓
Resultado: Petrobras NÃO precisa publicar o código modificado
```

**Por quê?** Ambas as licenças (GPL e AGPL) permitem uso privado. A obrigação de publicar só surge quando você distribui ou oferece como serviço.

---

### Cenário 2: Empresa Cria um Serviço SaaS (Aqui AGPL Protege)

#### Com GPL v3 (Brecha perigosa):
```
Sua plataforma: GPL v3
    ↓
Empresa X baixa seu software
    ↓
Modifica para adicionar análise de CO2e
    ↓
Cria um serviço online: "plataforma.com.br/analise-exergia"
    ↓
Cobra dos clientes para usar online
    ↓
Resultado: GPL v3 NÃO força publicação (porque não distribuiu o software)
    ↓
✗ Empresa lucra com seu código sem compartilhar as modificações
```

#### Com AGPL v3 (Proteção total):
```
Sua plataforma: AGPL v3
    ↓
Empresa X baixa seu software
    ↓
Modifica para adicionar análise de CO2e
    ↓
Cria um serviço online: "plataforma.com.br/analise-exergia"
    ↓
Cobra dos clientes para usar online
    ↓
Resultado: AGPL v3 FORÇA publicação do código modificado
    ↓
✓ Comunidade recebe as melhorias (análise de CO2e)
```

---

### Cenário 3: Empresa Vende Seu Software (Ambas as licenças)

```
Sua plataforma: AGPL v3 (ou GPL v3)
    ↓
Empresa Y baixa seu software
    ↓
Modifica para adicionar suporte a mais tipos de equipamento
    ↓
Vende cópias para outras empresas
    ↓
Resultado: Ambas as licenças FORÇAM publicação do código modificado
    ↓
✓ Comunidade recebe as melhorias
```

---

## Comparação Visual: GPL v3 vs AGPL v3

```
┌─────────────────────────────────────────────────────────────┐
│                    SEU SOFTWARE ORIGINAL                     │
│                   (GPL v3 ou AGPL v3)                       │
└─────────────────────────────────────────────────────────────┘
                              │
                ┌─────────────┼─────────────┐
                │             │             │
         ┌──────▼──────┐ ┌───▼────┐ ┌────▼─────┐
         │   Uso       │ │Vendido │ │ SaaS    │
         │  Privado    │ │/Distri │ │ Online  │
         │             │ │buído   │ │         │
         └──────┬──────┘ └───┬────┘ └────┬────┘
                │            │           │
         ┌──────▼──────┐ ┌───▼────┐ ┌───▼─────┐
         │GPL: OK      │ │GPL:    │ │GPL:     │
         │AGPL: OK     │ │Publica │ │BRECHA!  │
         │             │ │AGPL:   │ │AGPL:    │
         │Sem obrig.   │ │Publica │ │Publica  │
         │             │ │        │ │         │
         └─────────────┘ └────────┘ └─────────┘
```

---

## Por Que AGPL v3 é Ideal para Seu Projeto?

Você quer criar uma plataforma **comunitária, como o Linux**, onde:

1. ✓ Qualquer pessoa pode usar e modificar
2. ✓ Ninguém pode "fechar" o código e lucrar sem compartilhar
3. ✓ Melhorias voltam para a comunidade
4. ✓ Empresas podem usar, mas devem contribuir de volta

**AGPL v3 garante exatamente isso**, especialmente contra o cenário mais perigoso: uma empresa criar um serviço SaaS lucrativo baseado no seu código sem compartilhar as modificações.

---

## Alternativas de Licença

| Licença | Proteção | Uso |
|---------|----------|-----|
| **MIT** | Mínima | Qualquer um pode usar, modificar e lucrar sem compartilhar |
| **Apache 2.0** | Baixa | Parecida com MIT, mas com proteção de patentes |
| **GPL v3** | Média | Força compartilhamento se distribuir, mas não se for SaaS |
| **AGPL v3** | Máxima | Força compartilhamento em qualquer cenário (recomendado) |
| **EUPL** | Máxima | Similar a AGPL, mas com compatibilidade com leis europeias |

---

## Exemplo Real: MongoDB vs Elasticsearch

**MongoDB** usava AGPL v3 inicialmente, mas mudou para **SSPL** (Server Side Public License) porque empresas estavam criando serviços SaaS lucrativos sem compartilhar o código.

**Elasticsearch** usa **Elastic License** (proprietária) + **AGPL v3** para o core, garantindo que qualquer SaaS baseado nele publique o código.

Ambas as empresas perceberam que **GPL v3 não era suficiente** para proteger contra empresas que oferecem serviços online.

---

## Conclusão: AGPL v3 para Sua Plataforma

Para seu projeto de avaliação de processos e exergia industrial:

**Recomendação: Use AGPL v3**

**Razões:**
- ✓ Máxima proteção contra apropriação comercial
- ✓ Força empresas a contribuir de volta (modelo Linux)
- ✓ Compatível com financiamento por doações
- ✓ Reconhecida internacionalmente
- ✓ Alinhada com a filosofia GNU

**Texto da licença:**
Você simplesmente adiciona um arquivo `LICENSE` no seu repositório com o texto completo da AGPL v3 (disponível em https://www.gnu.org/licenses/agpl-3.0.html) e menciona no `README.md`:

```markdown
## Licença

Este projeto é licenciado sob a GNU Affero General Public License v3.0 (AGPL v3).
Veja o arquivo LICENSE para detalhes.

Resumo: Você pode usar, modificar e distribuir este software livremente,
mas qualquer modificação ou uso como serviço online deve ter o código-fonte
disponível para os usuários.
```

Isso garante que sua plataforma permaneça livre, comunitária e protegida contra exploração comercial indefinidamente.
