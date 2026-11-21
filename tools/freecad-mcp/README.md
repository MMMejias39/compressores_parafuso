# freecad-mcp

> **Revisão documental (21/11/2026):** documento sincronizado com BKA-07; registros históricos preservados.
> Para o estado atual do projeto, consultar `README.md`, `CONTEXTO_kimi.md` e `CHANGELOG.md` (BKA-07).

MCP server para FreeCAD / FreeCAD Mechanical, espelhando a arquitetura do
blender-mcp: um addon Python roda **dentro** do FreeCAD (socket
127.0.0.1:9877/9878) e o `server.py` (MCP stdio) traduz chamadas de
ferramentas em mensagens socket.

## Registro

Já está no `.mcp.json` do projeto (`freecad` e `freecad-mechanical`).
Ferramentas: `get_freecad_status`, `execute_freecad_code` (namespace
persistente com Part/Draft/Import/Mesh/Vector pré-carregados),
`export_step`, `export_stl`, `open_document`, `save_document`,
`list_objects`, `new_document`, `render_viewport` (só GUI), `close_freecad`.

## Confinação do snap (importante)

O FreeCAD do snap **strict não lê $HOME arbitrário** (Permission denied).
Por isso:

- o launcher copia o addon para `~/snap/freecad/common/freecad-mcp/`
  (único lugar garantido acessível) antes de subir o FreeCAD;
- todo I/O de arquivo feito **dentro** do FreeCAD (exports, opens, saves)
  deve usar `~/snap/freecad/common/freecad-mcp/io/` — o servidor copia
  de/para o destino final fora do snap automaticamente
  (`export_step`/`export_stl`/`save_document` já fazem isso);
- FreeCAD clássico = porta 9877, FreeCAD Mechanical = 9878
  (`run-mechanical.sh`). Não dá para rodar as duas instâncias com o
  mesmo binário simultaneamente sem conflito de perfil do snap.

## Modo GUI (render de viewport)

```bash
FREECAD_MCP_CMD=/snap/bin/freecad tools/freecad-mcp/run.sh
```

sem GUI (padrão): geometria/STEP/STL funcionam headless.

## Lançamento manual (debug)

```bash
/snap/bin/freecad.cmd -c "exec(compile(open('/home/mejias/snap/freecad/common/freecad-mcp/freecad_addon.py').read(), '/home/mejias/snap/freecad/common/freecad-mcp/freecad_addon.py', 'exec'))"
```

Uso real que motivou a ferramenta: refazer o rotor macho didático do
compressor (perfil trevo de 4 lóbulos, loft helicoidal ruled=True com 600
seções — `ruled=False` colapsa 35% da seção). Resultados em
`cad/pecas/rotor_macho_v2.*`.


## Servidores MCP externos instalados (14/11/2026)

Cinco servidores foram instalados em ambientes isolados sob
`.tools/mcp/venvs/` e registrados no `.mcp.json` da raiz. Os caminhos antigos
das entradas `freecad`/`freecad-mechanical` foram corrigidos para a raiz atual
do repositório.

- `freecad-robust`: `freecad-robust-mcp` 0.7.0 + workbench 0.7.2, 170 tools no
  handshake. Workbench em `~/snap/freecad/common/Mod/freecad-mcp-workbench-0.7.2/`.
  Pareamento gerado no perfil versionado real do snap (`~/snap/freecad/2904`),
  necessário porque o snap sobrescreve `HOME`. Usa XML-RPC em `localhost:9875`.
- `freecad-neka`: `freecad-mcp` 0.1.31, 17 tools. Addon em
  `~/snap/freecad/common/Mod/FreeCADMCP/`. Também usa `localhost:9875`.
  **Não iniciar as pontes Robust e neka ao mesmo tempo.**
- `blender-ahuja`: `mcp-for-blender` 2.2.9, 10 tools. Addon instalado em
  `~/.config/blender/5.3/scripts/addons/blender_mcp.py`, com backup preservado
  quando já existia. Usa `localhost:9876`, `BLENDER_MCP_SAFE_MODE=1` e telemetria
  desativada.
- `blender-sandra`: `blender-mcp` 0.11.1, instalado da fonte oficial
  (`5bd64261a1b46c345d9c18f536acbfee01bf8721`), 72 tools. O pacote PyPI homônimo
  é apenas wrapper do ahujasid e foi substituído pela instalação da fonte.
  Funciona headless com `/snap/bin/blender`; não exige addon para o modo padrão.
- `cad-text-to-cad`: `cad-server`/`cad-mcp` 0.11.10. O handshake expõe a tool do
  viewer; os fluxos completos ficam no comando `cad` e nas skills do pacote.
  Telemetria e atualização automática desativadas. `cad doctor` registrou a
  instalação e escreveu `~/.local/bin/cad`.

Todos passaram por `initialize` + `tools/list`, sem iniciar pontes externas ou
abrir portas além de localhost. O teste temporário da ponte Robust foi encerrado
após a validação. Para uso interativo, iniciar apenas a ponte da implementação
FreeCAD escolhida e manter a ponte personalizada deste diretório fora de conflito.
