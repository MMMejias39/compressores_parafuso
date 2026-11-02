#!/bin/sh
# freecad-mcp launcher — FreeCAD clássico (porta 9877)
DIR="$(cd "$(dirname "$0")" && pwd)"
exec "$DIR/.venv/bin/python" "$DIR/server.py"
