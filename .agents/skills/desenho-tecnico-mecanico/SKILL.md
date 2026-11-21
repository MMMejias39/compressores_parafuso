---
name: desenho-tecnico-mecanico
description: Engenharia mecânica e desenho técnico para criar, auditar ou melhorar figuras, esquemas, cortes, vistas, diagramas e renders 2D/3D deste repositório — correção física, escolha de representação, projeção, hachura, cotas e tolerâncias, hierarquia de linhas, legibilidade na escala final, acessibilidade e validação no PDF. Carregar ANTES de alterar scripts/gen_figuras.py, scripts/bl_*.py, figuras/, figuras_blender/, CAD usado em ilustrações ou qualquer imagem dos volumes/apresentação/plano de aula.
---

# Engenharia mecânica e desenho técnico

> **Revisão documental (21/11/2026):** documento sincronizado com BKA-07; registros históricos preservados.
> Para o estado atual do projeto, consultar `README.md`, `CONTEXTO_kimi.md` e `CHANGELOG.md` (BKA-07).

Guia para produzir imagens **fisicamente corretas, tecnicamente inequívocas e
legíveis no documento final**. Não é uma skill de embelezamento: um render
atrativo com anatomia, montagem, fluxo ou proporção errados continua errado.

Esta skill cobre **como representar e verificar**. Complementa, sem substituir:

- `mecanica-equipamentos-rotativos`: o que é correto na máquina e na indústria;
- `cad-rotores-parafuso`: como gerar e validar a geometria dos rotores;
- `analise-estrutural`: resistência, rigidez, folgas e fadiga;
- `redacao-tecnica`: labels, chamadas, legendas, larguras e créditos no livro;
- `qa-compilacao-latex`: compilação, baseline de overfull e inspeção do PDF;
- `gestao-backlog`: registro de melhorias com par Gap/Verificação.

## 1. Classificar a figura antes de desenhar

Registrar em uma frase a pergunta que o leitor deve responder e escolher a
classe da representação:

1. **Esquema funcional:** explica fluxo, arquitetura, controle ou causalidade;
   não promete geometria nem escala.
2. **Ilustração didática:** mostra anatomia ou funcionamento com simplificações
   declaradas; não serve para fabricação.
3. **Representação técnica:** descreve forma, interfaces e dimensões com
   convenções de desenho; exige fonte geométrica confiável.
4. **Desenho para fabricação ou montagem:** exige dimensões, datums, tolerâncias,
   materiais, acabamento, revisão e aprovação formal. Nenhuma ilustração do
   livro deve ser promovida implicitamente a essa classe.

Na legenda ou na própria imagem, usar quando pertinente: ``esquemático'', ``sem
escala'', ``corte simplificado'', ``folga ampliada para visualização'' ou
``geometria didática, não representa perfil industrial''. Não usar realismo
visual para sugerir precisão que a fonte não sustenta.

## 2. Fluxo obrigatório de trabalho

1. **Definir a pergunta e o público.** Uma figura deve responder a uma pergunta
   principal; retirar informação que não contribui para ela.
2. **Fixar a fonte da verdade.** Texto e equações do volume, CAD validado,
   manual, norma ou referência real. Proibir inventar componente, cota, material,
   sentido de fluxo ou conexão para preencher espaço.
3. **Escolher a classe e a vista mínima suficiente.** Fazer um rascunho barato
   antes de modelar ou renderizar.
4. **Revisar a engenharia.** Anatomia, interfaces, montagem, movimento, fluxo,
   folgas e manufaturabilidade (§3).
5. **Aplicar a linguagem de desenho.** Vistas, linhas, cortes, hachuras, escalas,
   cotas e notas (§§4–6).
6. **Projetar no tamanho final.** Usar desde o início a largura que a figura
   terá no livro, não ampliar uma composição densa só na tela (§7).
7. **Gerar de forma reprodutível.** Fonte versionada, parâmetros explícitos e
   saída seletiva; nunca regenerar o conjunto inteiro sem necessidade.
8. **Inspecionar a imagem e a página.** Renderizar, comparar antes/depois e
   testar no PDF avulso e, quando aplicável, na Edição Completa (§11).
9. **Registrar aprendizado.** Atualizar a skill especialista e o histórico com
   decisões geométricas, fontes e limitações; não deixar conhecimento só na sessão.

## 3. Revisão de engenharia mecânica

Antes de avaliar cores ou luzes, responder:

- Os componentes essenciais existem e estão na posição funcional correta?
- As interfaces são possíveis: eixos e mancais coaxiais, flanges alinhados,
  suportes presentes, tubos conectados, vedantes entre superfícies compatíveis?
- Há interpenetração não intencional, superfícies duplicadas, folgas invisíveis
  ou contatos impossíveis? Folga zero deliberada não pode ser confundida com
  contato metal–metal permitido.
- Os sentidos de rotação, força, torque, fluxo, dreno, purga e retorno são
  coerentes com a física e entre vistas?
- O corte revela o que pretendia sem esconder a conexão ou a referência espacial?
- A peça pode ser montada e desmontada? Existe acesso para ferramenta, inspeção,
  drenagem e substituição?
- As proporções vêm de fonte ou são apenas composição visual? Proporção alterada
  para legibilidade precisa de nota; nunca alterar silenciosamente uma relação
  funcional, como distância entre centros ou posição de uma porta.
- A simplificação removeu um elemento necessário para entender a função?
  Realismo parcial perigoso: detalhar parafusos e texturas enquanto se omitem
  mancais, sincronismo ou selos essenciais.

Para rotores e airend, carregar obrigatoriamente as skills específicas. Não
reintroduzir perfil circular ``bolha'', contato entre rotores oil-free, hélices
de mesma mão ou timing gears ausentes. Distinguir geometria didática válida de
perfil industrial na legenda e na análise.

## 4. Escolha de vistas e representação

- **Vistas ortográficas:** forma e relações dimensionais; alinhar projeções e
  manter o mesmo método de projeção em toda a prancha.
- **Corte ou seção:** interior, espessuras, câmaras e interfaces internas; o
  plano e o sentido de observação devem ser inequívocos.
- **Detalhe ampliado:** folga, vedação, contato ou pequeno elemento que não se
  lê na vista geral; identificar a região de origem e a escala do detalhe.
- **Axonométrica:** relação espacial e montagem; não usar para cotar perspectiva.
- **Explodido:** sequência e interfaces de montagem; usar guias coaxiais e
  deslocamentos consistentes, sem peças flutuando sem referência.
- **Esquema:** função, fluxo e controle; não misturar símbolos esquemáticos com
  geometria realista de modo que se confundam os dois níveis de fidelidade.
- **Gráfico:** relação quantitativa; nunca substituir por uma ilustração quando
  a informação principal são dados.

Usar o menor número de vistas que elimine ambiguidade. Uma perspectiva adicional
só entra se acrescentar informação. Em mecanismos, manter eixo de referência,
norte/vertical, mão da hélice e setas de rotação consistentes entre frames.

## 5. Linhas, cortes, hachuras e escala

- Estabelecer hierarquia: contorno visível principal mais forte; linhas de cota,
  chamada, hachura, centro e auxiliares mais fracas. Não dar o mesmo peso a tudo.
- Usar tracejado para aresta oculta somente quando necessária à compreensão;
  linha de centro em eixos, furos e simetrias; linha de corte identificada.
- Hachurar apenas material efetivamente interceptado pelo plano de corte. Vazios,
  cavidades e fluidos não recebem hachura de sólido.
- Manter ângulo e espaçamento consistentes na mesma peça e diferenciar peças
  adjacentes; evitar hachura densa que vibre ou desapareça na redução.
- Em cortes longitudinais, aplicar a convenção de não hachurar elementos maciços
  normalizados — como eixos, parafusos, porcas, arruelas, chavetas e pinos —
  conforme a norma adotada, em vez de tratá-los como carcaça cortada.
- Indicar escala quando ela tiver significado metrológico. Detalhes com escala
  diferente precisam de identificação própria. ``Sem escala'' é preferível a uma
  escala falsa ou a perspectivas incompatíveis entre vistas.
- Exageros deliberados de folga ou espessura para leitura devem ser explicitados.
  Não medir dimensões em raster ou em render perspectivo para deduzir projeto.

## 6. Cotas, tolerâncias e notas

Em representação técnica:

- Cotar a geometria, não a aparência. Usar vistas ortográficas, linhas de
  extensão e chamadas sem ambiguidade e sem cruzamentos desnecessários.
- Fornecer as cotas necessárias e suficientes, sem duplicá-las nem criar cadeia
  fechada contraditória; separar dimensões funcionais, auxiliares e de referência.
- Escolher datums por função, montagem e inspeção. Coaxialidade, posição e folgas
  funcionais não podem depender de uma borda estética qualquer.
- Manter unidade coerente e explícita; evitar excesso de casas decimais e falsa
  precisão. Cada cota precisa de fonte, nunca de arredondamento conveniente.
- Só especificar ajuste, tolerância dimensional ou geométrica com base de projeto
  e verificação compatível. Não copiar ISO 1101/GD&T para decorar ilustrações.
- Desenho para fabricação exige revisão das edições vigentes das normas e
  aprovação do responsável técnico; esta skill não substitui esse processo.

## 7. Composição e legibilidade no tamanho final

- Projetar para as larguras definidas por `redacao-tecnica`: gráfico técnico,
  diagrama ou composição complexa deve ocupar a largura final correspondente.
- Meta deste projeto: rótulos principais com **pelo menos 8 pt no PDF final**.
  Texto secundário abaixo disso só em caso excepcional e esparsamente; se ficar
  pequeno, reduzir conteúdo, usar detalhe ou dividir a figura.
- Testar a página a 100 %, não apenas a imagem ampliada. Evitar rótulo tocando
  contorno, seta sobre texto, cruzamento de líderes, legenda distante da curva e
  área vazia causada por limites automáticos não revisados.
- Preferir rótulos diretos a uma legenda remota quando houver espaço. Título e
  explicação longa pertencem ao `\caption{}`, não a uma caixa dentro da figura.
- Usar poucas cores e uma semântica estável por componente/estado. Informação
  nunca pode depender só de cor: combinar estilo de linha, marcador, texto ou
  textura e verificar contraste em escala de cinza.
- Fundo branco, luz e materiais neutros por padrão. Gradientes, sombras, brilho,
  reflexos e profundidade de campo só entram se melhorarem a leitura da forma.
- Não reduzir toda a figura para resolver falta de espaço. Reorganizar primeiro;
  depois simplificar; por fim dividir em painéis com uma pergunta por painel.

## 8. Gráficos e diagramas quantitativos

- Eixos com grandeza e unidade; mesma notação do capítulo e valores recalculados
  a partir da equação/fonte, nunca copiados visualmente.
- Curva suavizada só com modelo ou justificativa; mostrar pontos medidos quando
  a incerteza ou a amostragem importar. Não inventar dados para fechar a forma.
- Não truncar eixo, usar duplo eixo ou escala logarítmica de modo que esconda a
  conclusão. Identificar condição de referência, hipótese e valor ASSUMIDO.
- Em diagramas de blocos, conservar direção e ordem física; diferenciar fluxo de
  material, energia, sinal e ação de controle por estilo e legenda.
- Não misturar as convenções deste repositório: **nós termodinâmicos A–G** e
  **pontos de instrumentação A–I** têm propósitos diferentes; identificar a
  convenção usada em vez de renumerar ou combinar silenciosamente.

## 9. CAD e Blender para ilustração técnica

- FreeCAD/CAD é a fonte para geometria real; Blender é a apresentação. Não
  remodelar no Blender uma peça cuja geometria validada já existe em CAD.
- Usar câmera ortográfica para leitura técnica e perspectiva apenas quando a
  profundidade for útil. Fixar enquadramento, escala aparente e orientação entre
  imagens de uma mesma sequência.
- Iluminação ampla e neutra deve revelar arestas, furos e contatos; evitar
  reflexos que apaguem contornos e metalização indiscriminada de todos os materiais.
- Evitar z-fighting, costuras falsas, facetas visíveis e interpenetrações não
  intencionais. Usar cortes ou recortes de câmera para revelar o interior sem
  destruir a referência da carcaça.
- Explodidos mantêm eixos e guias de montagem; animações exigem inspeção de pelo
  menos quatro frames, incluindo extremos de curso e posição inicial/final.
- Texto e cotas críticas devem permanecer vetoriais quando possível, por TikZ ou
  sobreposição no documento; não depender de texto rasterizado ilegível no render.

## 10. Pipeline específico deste repositório

- **TikZ/pgfplots:** diagramas vetoriais simples, esquemas e curvas ligadas ao
  texto; preferível quando a consistência tipográfica for decisiva.
- **`scripts/gen_figuras.py`:** gráficos e diagramas programáticos em matplotlib.
  Executar funções seletivamente, revisar limites e fonte antes de salvar.
  O `OUTDIR` histórico pode apontar para um caminho antigo: confirmar/corrigir
  para a raiz atual antes de executar. Nunca reativar `fig_rotores()` ou
  `fig_psa()` (regra permanente do AGENTS.md).
- **FreeCAD + `cad/pecas/`:** geometria real e verificação 2D/3D; seguir a skill
  `cad-rotores-parafuso` para rotores.
- **`scripts/bl_*.py` + `blender_common.py`:** renders espaciais; aproveitar
  utilitários de luz, materiais, câmera e suavização, mas revisar cada cena no
  enquadramento final. Não modificar os utilitários só para contornar defeito de
  uma figura específica.
- **`figuras/` e `figuras_blender/`:** preservar a cadeia fonte → imagem → PDF.
  Não editar apenas o PDF final; corrigir a fonte e regenerar seletivamente.
- Antes de sobrescrever uma figura, guardar a comparação visual com a versão do
  Git. Depois, conferir chamada, caption, licença, largura, referências e páginas
  subsequentes afetadas pela nova dimensão.

### Aprendizado medido — Canvas axonométrico do app Rust (19/11/2026)

- Separar envelope de ocupação/colisão da ilustração: detalhes visuais devem ficar dentro do envelope e não alterar DXF, posições ou validação.
- Para pacotes rotacionados, mapear coordenadas locais para os quatro quadrantes antes da projeção; desenhar decalques somente nas duas faces verticais mais próximas e desempatar faces por identificador.
- Vasos pulmão deste aplicativo são verticais; sugestões externas de torná-los horizontais contradizem os dados `Ø × H` e devem ser rejeitadas. PSA se distingue pelo par e pelo manifold, não apenas pela cor.
- Painéis, bases, venezianas e suportes genéricos podem melhorar a leitura sem inventar anatomia interna. A UI e o PNG devem declarar que são ilustrações paramétricas, não réplicas OEM nem posições documentadas de portas/bocais.
- Inspecionar o arquivo exportado além da tela: textos do PNG devem usar a cor de texto do tema; um subtítulo legível no Canvas escuro pode desaparecer no tema claro.

### Aprendizado medido — Blender/MCP em produção (19/11/2026)

- Não procurar nós de material por nomes em inglês: uma instalação do Blender em português usa `BSDF - Pré-fundamentado` e `Saída de material`. Limpar a árvore, criar um único Principled e uma única saída ativa e consultar `node.type` evita o material branco padrão e duplicações.
- `primitive_cube_add(size=S)` usa `S` como comprimento total da aresta. A dimensão final é `S × scale`, portanto `scale=dims/2` quando `size=1` produz metade do envelope. Antes de renderizações longas, medir `obj.dimensions`/bounding boxes via MCP e comparar com o envelope.
- Renders Cycles longos podem deixar o MCP sem resposta; o processo pode continuar saudável e salvar a imagem depois. Verificar CPU, log e arquivos antes de reiniciar. Tratar `Error executing code: Communication error` no texto de retorno como falha mesmo quando `isError=false` no envelope MCP.
- Uma prova distante não basta: a vista próxima deve confirmar montagem, textos, display, bevel, contatos e sobreposição de molduras antes da exportação final.
- Para GLB usado em visualizador web, conferir `pbrMetallicRoughness` e `baseColorFactor` no JSON, não apenas a imagem renderizada pelo Blender. Ruído procedural pode desaparecer na exportação; o pipeline deste projeto grava os fatores PBR com `scripts/patch_glb_materials.mjs` e preserva o `.blend` original para os renders.
- Se o visualizador exigir contexto de janela e objeto ativo, usar `bpy.context.temp_override(window=..., active_object=...)` no MCP. Validar o arquivo interativo no Chrome, inclusive rotação e downloads, não só sua existência em disco.

### Aprendizado medido — GLB dinâmico no app Rust (21/11/2026)

- Ao combinar GLBs, não concatenar chunks BIN como buffers independentes sem URI: no GLB, esse chunk pertence somente ao buffer 0. Usar um único buffer, somar o deslocamento do segmento ao `byteOffset` de cada `bufferView` e preencher cada segmento até múltiplo de 4 bytes.
- Verificar apenas o maior endpoint dos `bufferViews` não detecta accessors truncados. Conferir `componentType`, `type`, `count`, `byteOffset` e `byteStride` de cada accessor, além das referências de meshes, nodes, materiais, texturas e imagens. O validador reproduzível é `scripts/validar_glb_realista.mjs`.
- A prova de aceite combina estrutura e aparência: abrir uma unidade de cada fabricante e a frota completa no Chrome, girar a câmera, editar posição/rotação, trocar a tecnologia de secagem e inspecionar capturas. `scripts/validar_layout_realista_chrome.mjs` automatiza esse percurso e coleta exceções, console e HTTP.
- Uma referência 3D por fabricante, reescalada ao envelope de outro modelo, continua sendo ilustração paramétrica. Não apresentar decalque, cor ou realismo de render como geometria OEM verificada.

## 11. Verificação obrigatória antes de aceitar

### Conteúdo e engenharia

- [ ] A pergunta principal é respondida sem explicação verbal adicional?
- [ ] Anatomia, fluxo, sentidos, interfaces e proporções têm fonte?
- [ ] Não há contato/interpenetração involuntária nem componente essencial ausente?
- [ ] Simplificações, escalas e folgas ampliadas estão declaradas?
- [ ] Uma figura didática não foi apresentada como desenho de fabricação?

### Representação e leitura

- [ ] A vista/corte/detalhe escolhido é o mais simples que elimina ambiguidade?
- [ ] Linhas, hachuras, centros e setas permanecem distinguíveis na escala final?
- [ ] Rótulos principais têm pelo menos 8 pt no PDF e nenhum elemento colide?
- [ ] A figura continua interpretável em escala de cinza e sem depender de cor?
- [ ] Eixos, unidades, símbolos e convenções concordam com o capítulo?

### Artefato final

- [ ] A imagem foi inspecionada sozinha e na página, a 100 %, via `pdftoppm`?
- [ ] O antes/depois foi comparado; houve melhoria real, não só mudança de estilo?
- [ ] O documento foi compilado 3× e não surgiu overfull ou referência quebrada?
- [ ] Se a fonte for usada no Volume II, a Edição Completa foi regenerada e a
  mesma página foi inspecionada nela?
- [ ] A origem, licença e eventual condição ASSUMIDA estão registradas?

**Critério de bloqueio:** erro físico, ambiguidade causal, texto ilegível ou
geometria não verificada impede a aprovação, mesmo que o render esteja bonito.

## 12. Anti-padrões a rejeitar

- Começar pelo render 3D e só depois perguntar como a máquina funciona.
- Acrescentar parafusos, aletas, brilho e textura para dar aparência industrial a
  uma anatomia incorreta.
- Usar perspectiva para esconder ausência de suporte, conexão ou alinhamento.
- Repetir a mesma vista em ângulos próximos sem acrescentar informação.
- Hachura em vazio, eixo ou parafuso cortado longitudinalmente sem convenção.
- Cotar por medição de pixels, usar cota sem fonte ou criar tolerância arbitrária.
- Reduzir rótulos até caber, usar seis cores para distinguir curvas sem marcadores
  ou empregar setas que cruzam o componente principal.
- Alterar `gen_figuras.py` e regenerar todas as figuras, apagando melhorias
  manuais ou mudanças não relacionadas.
- Declarar pronto após `python script.py` ou após ver apenas o PNG ampliado.

## 13. Referências verificadas (14/11/2026)

As edições devem ser reconferidas antes de um desenho formal para fabricação.
Estas referências orientam a representação; não reproduzir figuras protegidas.

### ABNT — família atualizada de desenho técnico

- **NBR 16752:2020** — apresentação em folha e escalas;
- **NBR 16861:2020** — linhas e escrita;
- **NBR 17006:2021** — métodos de projeção;
- **NBR 17067:2022** — especificidades das representações ortográficas/cortes;
- **NBR 17068:2022** — dimensões e tolerâncias/cotagem.

Fonte de conferência da família e das substituições das antigas NBR 10067,
10126, 8402/8403 e 10582: material do Departamento de Design/UFRN,
[Normas ABNT/NBR de Desenho Técnico: atualização 2020–22](https://www.vetorial.design.ufrn.br/src/pdfs/Normas.pdf).

### ISO — documentação de produto técnico

- [ISO 128-3:2022 — vistas, seções e cortes](https://www.iso.org/standard/83356.html);
- [ISO 128-2:2022 — convenções básicas para linhas](https://www.iso.org/standard/83355.html);
- [ISO 129-1:2018 — apresentação de dimensões e tolerâncias](https://www.iso.org/standard/64007.html);
- [ISO 5455:1979 — escalas](https://www.iso.org/standard/11500.html);
- [ISO 3098-1:2015 — requisitos gerais de escrita](https://www.iso.org/standard/65679.html);
- [ISO 1101:2017 — tolerâncias geométricas](https://www.iso.org/standard/66777.html).

Para a engenharia do equipamento, usar também as fontes primárias registradas em
`mecanica-equipamentos-rotativos` e `cad-rotores-parafuso`; para a inserção no
livro, seguir `redacao-tecnica` e `qa-compilacao-latex`.
