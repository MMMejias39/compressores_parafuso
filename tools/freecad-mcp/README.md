# freecad-mcp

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
FREECAD_MCP_CMD=/snap/bin/freecad .tools/freecad-mcp/run.sh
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
