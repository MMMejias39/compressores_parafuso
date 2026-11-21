# Prospecção Manus — compressores de parafuso

> **Revisão documental (21/11/2026):** documento sincronizado com BKA-07; registros históricos preservados.
> Para o estado atual do projeto, consultar `README.md`, `CONTEXTO_kimi.md` e `CHANGELOG.md` (BKA-07).

Esta pasta centraliza os materiais obtidos nas tarefas do Manus relacionadas ao livro, à manutenção e à análise exergética. Os originais anteriormente preservados em `arquivos_apoio/` não foram alterados.

## Coleta concluída em 15/11/2026

A sessão autenticada do Chrome passou a oferecer acesso pelo Chrome DevTools Protocol (CDP). A integração foi feita diretamente por essa interface, com efeito equivalente ao de um MCP de navegador já conectado. Foram recuperadas as conversas e as listas de arquivos das duas tarefas pertinentes encontradas na lista disponível:

- `qualidade_documento/` — https://manus.im/app/98embbWF0UPHz8vzOJtgAV
- `exergia_manutencao/` — https://manus.im/app/fi3pOqQTLNe13XunTqywxF

A conversa inicialmente aberta pertencia a outro projeto e não foi copiada. Não foram lidos cookies, tokens ou cabeçalhos de autenticação. As respostas temporárias da API, com identificadores internos e URLs assinadas, foram descartadas depois da extração. Permanecem somente as conversas normalizadas, os anexos e as URLs estáveis das tarefas.

## 1. Revisão técnico-editorial do livro

`qualidade_documento/conversa.md` contém as quatro interações da tarefa, com 11 mensagens, planos e sínteses intermediárias. A pasta `qualidade_documento/arquivos/` contém:

- `parecer_final_compressores.md` — parecer final sobre a edição histórica de 105 páginas;
- `achados_fase1.md` — observações iniciais de escopo, apresentação e posicionamento;
- `avaliacao_editorial_amostral.md` — avaliação editorial e didática por amostragem;
- `resumo_metricas.md` — métricas aproximadas dos 27 capítulos da edição analisada;
- `analisar_documento.py` — script usado na análise, com caminhos do ambiente Manus; exige adaptação antes de execução local;
- `amostra_capitulos.txt` e `compressores.txt` — amostras e texto extraído do PDF histórico;
- `compressores.pdf` — documento de 105 páginas efetivamente analisado, com autoria de Marcelo Moreira Mejias.

`parecer_final_compressores.md`, na raiz desta pasta, é a versão de acompanhamento do projeto: acrescenta o estado de verificação das cinco recomendações prioritárias e deve ser usada antes da versão histórica.

## 2. Exergia, manutenção e arquitetura da plataforma

`exergia_manutencao/conversa.md` contém sete interações e 17 mensagens sobre módulos de equipamentos, dados operacionais, exergia, emissões, manutenção, riscos e governança do software. A pasta `exergia_manutencao/arquivos/` reúne:

- `alternativas_independentes_eua.md`;
- `explicacao_agpl_v3.md`;
- `pesquisa_governo_brasil.md`;
- `relatorio_infraestrutura_brasil.md`.

Esse material é contexto histórico para a arquitetura modular e para os requisitos de soberania e governança. Não contém um modelo novo de compressor de parafuso nem deve ser tratado como validação das equações já implementadas. Afirmações sobre licenças, origem de projetos, fornecedores, preços, legislação e infraestrutura precisam de conferência atual na fonte primária antes de orientar uma decisão ou entrar no livro.

## Calibração dos achados

As mensagens intermediárias não têm o mesmo peso do parecer final:

- A afirmação intermediária de que a ISO 10440-1 trataria de lubrificação está incorreta. A norma trata de compressores rotativos de deslocamento positivo para processo; essa correção não deve ser revertida ao reutilizar a conversa.
- A menção intermediária à ISO 20816-3 sem ressalva foi corrigida no parecer final: a parte 3 exclui compressores rotativos de deslocamento positivo. Os critérios do projeto vêm de API 619, OEM e linha de base da máquina.
- As recomendações sobre ISO 8573-1, ISO 1217/Amd 1:2016 e completude bibliográfica já foram verificadas e tratadas no projeto.
- A alteração do título “Enciclopédia” foi deliberadamente recusada pelo autor e não deve ser reaberta por esta fonte.
- As métricas e os números de capítulos descrevem somente o PDF histórico de 105 páginas, não o estado atual da coleção.

Nenhuma recomendação externa deve ser copiada diretamente para o livro, o treinamento ou o aplicativo sem reproduzir o achado e verificar sua causa na fonte primária. As assinaturas de coautoria foram retiradas das cópias incorporadas; a identificação do Manus permanece apenas como fonte e histórico da prospecção.
