"""Configuração de testes do aplicativo Python.

Este arquivo existe para que `compressor_sim` seja importável a partir de
qualquer módulo de teste. No modo de importação `prepend` do pytest, o diretório
do `conftest.py` entra em `sys.path`; sem ele, só os módulos de teste que fazem
`sys.path.insert` por conta própria importam o pacote, e os demais passavam a
depender da ordem alfabética de coleta — `tests/test_agregador.py` quebrava a
suíte inteira por vir antes de `tests/test_fadiga.py` (03/12/2026).
"""

from __future__ import annotations

import sys
from pathlib import Path

RAIZ_APP = Path(__file__).resolve().parent
if str(RAIZ_APP) not in sys.path:
    sys.path.insert(0, str(RAIZ_APP))
