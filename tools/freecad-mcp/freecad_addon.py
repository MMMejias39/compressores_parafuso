"""freecad-mcp addon — roda DENTRO do FreeCAD.

Modo console (headless, padrão):
    /snap/bin/freecad.cmd freecad_addon.py

Modo GUI (render do viewport disponível):
    Macro → carregar este arquivo, ou:
    FREECAD_MCP_GUI=1 /snap/bin/freecad freecad_addon.py

Sobe um servidor socket em 127.0.0.1:9877 e executa código Python no
namespace persistente do FreeCAD (Part, Draft, Import, Mesh... ficam
pré-carregados). Protocolo: 4 bytes big-endian de comprimento + JSON UTF-8.
"""
import contextlib
import io
import json
import os
import socket
import threading
import time
import traceback

HOST = os.environ.get("FREECAD_MCP_HOST", "127.0.0.1")
PORT = int(os.environ.get("FREECAD_MCP_PORT", "9877"))

NAMESPACE = {"__name__": "__freecad_mcp__"}
_lock = threading.Lock()


def _preload():
    import FreeCAD
    NAMESPACE["FreeCAD"] = FreeCAD
    for mod in ("Part", "Sketcher", "Draft", "Import", "Mesh", "MeshPart",
                "TechDraw", "PartDesign"):
        try:
            NAMESPACE[mod] = __import__(mod)
        except Exception:
            pass
    try:
        import FreeCADGui
        NAMESPACE["FreeCADGui"] = FreeCADGui
    except Exception:
        pass
    # Conveniências frequentes
    try:
        from FreeCAD import Vector, Rotation, BoundBox
        NAMESPACE.update({"Vector": Vector, "Rotation": Rotation,
                          "BoundBox": BoundBox})
    except Exception:
        pass


def run_code(code: str) -> dict:
    out, err = io.StringIO(), io.StringIO()
    ok = True
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
        try:
            exec(compile(code, "<freecad-mcp>", "exec"), NAMESPACE)
        except Exception:
            ok = False
            traceback.print_exc()
    return {"success": ok, "stdout": out.getvalue(), "stderr": err.getvalue()}


def render_viewport(path: str, width: int, height: int) -> dict:
    import FreeCAD
    if not FreeCAD.GuiUp:
        return {"success": False,
                "error": "render_viewport exige FreeCAD GUI "
                         "(FREECAD_MCP_GUI=1 /snap/bin/freecad freecad_addon.py)"}
    import FreeCADGui
    view = FreeCADGui.ActiveDocument.ActiveView
    view.saveImage(path, width, height, "White")
    with open(path, "rb") as fh:
        import base64
        return {"success": True, "image_base64": base64.b64encode(fh.read()).decode()}


def handle(payload: dict) -> dict:
    ptype = payload.get("type")
    if ptype == "ping":
        import FreeCAD
        doc = getattr(FreeCAD, "ActiveDocument", None)
        return {"success": True, "version": FreeCAD.Version(),
                "gui_up": bool(FreeCAD.GuiUp),
                "active_document": doc.Name if doc else None}
    if ptype == "exec":
        return run_code(payload["code"])
    if ptype == "render":
        return render_viewport(payload["path"], payload.get("width", 1200),
                               payload.get("height", 900))
    if ptype == "shutdown":
        threading.Thread(target=_delayed_exit, daemon=True).start()
        return {"success": True, "message": "FreeCAD addon encerrando"}
    return {"success": False, "error": f"tipo desconhecido: {ptype}"}


def _delayed_exit():
    time.sleep(0.3)
    os._exit(0)


def _recv_all(conn, n):
    buf = b""
    while len(buf) < n:
        chunk = conn.recv(n - len(buf))
        if not chunk:
            raise ConnectionError("socket fechado")
        buf += chunk
    return buf


def serve():
    _preload()
    srv = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    srv.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    srv.bind((HOST, PORT))
    srv.listen(1)
    print(f"[freecad-mcp] addon ouvindo em {HOST}:{PORT}", flush=True)
    while True:
        conn, _ = srv.accept()
        try:
            with _lock:
                length = int.from_bytes(_recv_all(conn, 4), "big")
                payload = json.loads(_recv_all(conn, length).decode("utf-8"))
                result = handle(payload)
                data = json.dumps(result).encode("utf-8")
                conn.sendall(len(data).to_bytes(4, "big") + data)
        except Exception:
            traceback.print_exc()
        finally:
            conn.close()


if __name__ == "__main__":
    serve()
    # freecad.cmd executa o script e sai; o loop serve() segura o processo.
