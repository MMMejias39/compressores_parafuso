# Backlog — Edição Completa (`Enciclopedia_Completa.tex`)

> **Revisão documental (21/11/2026):** documento sincronizado com BKA-07; registros históricos preservados.
> Para o estado atual do projeto, consultar `README.md`, `CONTEXTO_kimi.md` e `CHANGELOG.md` (BKA-07).

Este arquivo contém somente trabalho aberto na geração da Edição Completa. O arquivo `Enciclopedia_Completa.tex` é gerado e nunca deve ser editado manualmente.

## Itens ativos

Nenhum item aberto registrado neste arquivo em 17/11/2026.

## Decisões em aberto

### DEC-EC-01 — Nível das Partes internas do Volume II no outline

- **Onde aparece:** marcadores do PDF gerado por `scripts/gerar_edicao_completa.py`.
- **Estado:** aguardando decisão do autor; não é regressão nem correção pendente de implementação automática.
- **Comportamento registrado:** as Partes I/II/III internas do Volume II entram no outline no mesmo nível dos volumes, por herdarem `\addcontentsline{toc}{part}{...}` de `compressores.tex`.
- **Decisão necessária:** manter a hierarquia atual ou colocar essas Partes um nível abaixo do Volume II.
- **Encaminhamento se alterada:** criar item executável para o gerador, usando nível explícito de bookmark, e verificar outline e sumário impresso sem editar o `.tex` gerado.

## Histórico

As correções da hierarquia de marcadores, das âncoras únicas e do bloqueio de compilação foram concluídas e verificadas em 16 e 26/09/2026. O diagnóstico, a verificação histórica e os commits `809c6f6`, `6a06bd1` e `15fe25e` estão em `CHANGELOG.md`.
