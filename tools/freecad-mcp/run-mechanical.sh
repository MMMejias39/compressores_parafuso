#!/bin/sh
# freecad-mcp launcher — FreeCAD Mechanical (porta 9878)
DIR="$(cd "$(dirname "$0")" && pwd)"
export FREECAD_MCP_CMD="${FREECAD_MCP_CMD:-/snap/bin/freecad-mechanical.cmd}"
export FREECAD_MCP_PORT="${FREECAD_MCP_PORT:-9878}"
exec "$DIR/.venv/bin/python" "$DIR/server.py"
