#!/usr/bin/env python3
"""freecad-mcp — servidor MCP (stdio) ponte para o FreeCAD / FreeCAD Mechanical.

Arquitetura espelhando o blender-mcp:
  - freecad_addon.py roda DENTRO do FreeCAD (socket 127.0.0.1:9877/9878);
  - este processo traduz chamadas de ferramentas MCP em mensagens socket;
  - se nenhuma instância responde, sobe o FreeCAD automaticamente.

Confinação do snap (strict): o FreeCAD NÃO lê $HOME arbitrário. Por isso o
addon é copiado para ~/snap/freecad/common/freecad-mcp/ (diretório de dados
do snap, sempre acessível) antes do lançamento. Exportações feitas pelo
FreeCAD devem usar caminhos dentro desse diretório; o servidor copia os
arquivos para o destino final fora do snap.

Env:
  FREECAD_MCP_CMD    binário do FreeCAD (padrão /snap/bin/freecad.cmd;
                     FreeCAD Mechanical: /snap/bin/freecad-mechanical.cmd)
  FREECAD_MCP_PORT   porta do socket (padrão 9877; Mechanical: 9878)
  FREECAD_MCP_COMMON raiz acessível ao snap (padrão ~/snap/freecad/common)

Registro (project .mcp.json):
  "freecad":            { "type": "stdio", "command": ".../run.sh" }
  "freecad-mechanical": { "type": "stdio", "command": ".../run-mechanical.sh" }
"""
import base64
import json
import os
import shutil
import socket
import subprocess
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ADDON_SRC = os.path.join(HERE, "freecad_addon.py")
HOST = os.environ.get("FREECAD_MCP_HOST", "127.0.0.1")
PORT = int(os.environ.get("FREECAD_MCP_PORT", "9877"))
FREECAD_CMD = os.environ.get("FREECAD_MCP_CMD", "/snap/bin/freecad.cmd")
COMMON = os.environ.get(
    "FREECAD_MCP_COMMON",
    os.path.expanduser("~/snap/freecad/common/freecad-mcp"))
SNAP_IO = os.path.join(COMMON, "io")  # área de troca acessível ao snap


def _recv_all(conn, n):
    buf = b""
    while len(buf) < n:
        chunk = conn.recv(n - len(buf))
        if not chunk:
            raise ConnectionError("socket fechado")
        buf += chunk
    return buf


def send_request(payload: dict, timeout: float = 300) -> dict:
    with socket.create_connection((HOST, PORT), timeout=5) as sock:
        sock.settimeout(timeout)
        data = json.dumps(payload).encode("utf-8")
        sock.sendall(len(data).to_bytes(4, "big") + data)
        length = int.from_bytes(_recv_all(sock, 4), "big")
        return json.loads(_recv_all(sock, length).decode("utf-8"))


_freecad_proc = None


def ensure_freecad_running() -> str:
    """Garante instância FreeCAD com o addon; copia o addon p/ área do snap."""
    global _freecad_proc
    try:
        send_request({"type": "ping"}, timeout=3)
        return "conectado (instância já ativa)"
    except OSError:
        pass
    os.makedirs(SNAP_IO, exist_ok=True)
    addon_dst = os.path.join(COMMON, "freecad_addon.py")
    shutil.copyfile(ADDON_SRC, addon_dst)
    launch = (f"exec(compile(open({addon_dst!r}).read(), {addon_dst!r}, 'exec'))")
    _freecad_proc = subprocess.Popen(
        [FREECAD_CMD, "-c", launch],
        stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
        start_new_session=True,
    )
    for _ in range(120):
        try:
            send_request({"type": "ping"}, timeout=3)
            return f"FreeCAD iniciado via {FREECAD_CMD} (pid {_freecad_proc.pid})"
        except OSError:
            if _freecad_proc.poll() is not None:
                raise RuntimeError(
                    f"FreeCAD ({FREECAD_CMD}) morreu ao subir o addon; "
                    "rode manualmente para ver o erro")
            time.sleep(0.5)
    raise RuntimeError("FreeCAD não respondeu ao addon em 60 s")


def _fmt(result: dict) -> str:
    parts = []
    if result.get("stdout"):
        parts.append(result["stdout"])
    if result.get("stderr"):
        parts.append("STDERR:\n" + result["stderr"])
    if result.get("error"):
        parts.append("ERRO: " + result["error"])
    if not parts:
        parts.append("(sem saída)")
    if not result.get("success", True):
        parts.append("sucesso=False")
    return "\n".join(parts)


def _export_via_snap_io(kind: str, object_name: str, final_path: str) -> str:
    """Exporta STEP/STL para área do snap e copia para o destino final."""
    os.makedirs(SNAP_IO, exist_ok=True)
    tmp_path = os.path.join(SNAP_IO, f"mcp_export.{kind}")
    if kind == "step":
        code = (f"obj = FreeCAD.ActiveDocument.getObject({object_name!r})\n"
                f"assert obj, 'objeto não encontrado: {object_name}'\n"
                f"Import.export([obj], {tmp_path!r})\n"
                f"print('exportado:', {tmp_path!r})")
    else:
        code = (f"obj = FreeCAD.ActiveDocument.getObject({object_name!r})\n"
                f"assert obj, 'objeto não encontrado: {object_name}'\n"
                f"mesh = MeshPart.meshFromShape(Shape=obj.Shape, LinearDeflection=0.05)\n"
                f"mesh.write({tmp_path!r})\n"
                f"print('exportado:', {tmp_path!r})")
    result = send_request({"type": "exec", "code": code})
    if not result.get("success", True):
        return _fmt(result)
    os.makedirs(os.path.dirname(os.path.abspath(final_path)), exist_ok=True)
    shutil.copyfile(tmp_path, final_path)
    return _fmt(result) + f"\ncopiado para: {final_path}"


def main():
    from mcp.server.fastmcp import FastMCP, Image

    mcp = FastMCP(f"freecad-mcp:{os.path.basename(FREECAD_CMD)}")

    @mcp.tool()
    def get_freecad_status() -> str:
        """Versão do FreeCAD, modo GUI/console e documento ativo."""
        ensure_freecad_running()
        return json.dumps(send_request({"type": "ping"}), ensure_ascii=False)

    @mcp.tool()
    def execute_freecad_code(code: str) -> str:
        """Executa código Python dentro do FreeCAD (namespace persistente;
        Part, Draft, Import, Mesh, Vector etc. pré-carregados). Caminhos de
        arquivo lidos/escritos pelo FreeCAD devem ficar sob
        ~/snap/freecad/common/freecad-mcp/io (confinação do snap)."""
        ensure_freecad_running()
        return _fmt(send_request({"type": "exec", "code": code}))

    @mcp.tool()
    def export_step(object_name: str, output_path: str) -> str:
        """Exporta um objeto (por Name) do documento ativo para STEP
        (escrito fora do snap em output_path)."""
        ensure_freecad_running()
        return _export_via_snap_io("step", object_name, output_path)

    @mcp.tool()
    def export_stl(object_name: str, output_path: str) -> str:
        """Exporta malha STL de um objeto (útil para render em Blender)."""
        ensure_freecad_running()
        return _export_via_snap_io("stl", object_name, output_path)

    @mcp.tool()
    def open_document(path: str) -> str:
        """Abre .FCStd ou importa STEP (copiado para a área do snap antes)."""
        ensure_freecad_running()
        if path.lower().endswith((".step", ".stp")):
            tmp = os.path.join(SNAP_IO, "mcp_import.step")
            shutil.copyfile(path, tmp)
            code = (f"Import.insert({tmp!r}, FreeCAD.ActiveDocument.Name)\n"
                    f"print('importado:', {path!r})")
        else:
            tmp = os.path.join(SNAP_IO, "mcp_import.FCStd")
            shutil.copyfile(path, tmp)
            code = f"FreeCAD.open({tmp!r})\nprint('aberto:', {path!r})"
        return _fmt(send_request({"type": "exec", "code": code}))

    @mcp.tool()
    def save_document(output_path: str = "") -> str:
        """Salva o documento ativo (.FCStd) — mesmo fora do snap."""
        ensure_freecad_running()
        tmp = os.path.join(SNAP_IO, "mcp_save.FCStd")
        code = ("doc = FreeCAD.ActiveDocument\n"
                "assert doc, 'sem documento ativo'\n"
                f"doc.saveAs({tmp!r})\n"
                "print('salvo (staging do snap)')")
        result = send_request({"type": "exec", "code": code})
        if output_path and result.get("success", True):
            os.makedirs(os.path.dirname(os.path.abspath(output_path)),
                        exist_ok=True)
            shutil.copyfile(tmp, output_path)
            return _fmt(result) + f"\ncopiado para: {output_path}"
        return _fmt(result)

    @mcp.tool()
    def list_objects() -> str:
        """Lista objetos do documento ativo (Name, Label, tipo)."""
        ensure_freecad_running()
        code = ("doc = FreeCAD.ActiveDocument\n"
                "assert doc, 'sem documento ativo'\n"
                "for o in doc.Objects:\n"
                "    print(f'{o.Name}\\t{o.Label}\\t{o.TypeId}')")
        return _fmt(send_request({"type": "exec", "code": code}))

    @mcp.tool()
    def new_document(name: str = "MCP") -> str:
        """Cria documento novo."""
        ensure_freecad_running()
        code = (f"FreeCAD.newDocument({name!r})\n"
                f"print('novo documento:', {name!r})")
        return _fmt(send_request({"type": "exec", "code": code}))

    @mcp.tool()
    def render_viewport(output_path: str = "", width: int = 1200,
                        height: int = 900) -> Image:
        """Captura o viewport 3D do FreeCAD GUI como imagem (exige instância
        GUI: FREECAD_MCP_CMD=/snap/bin/freecad)."""
        ensure_freecad_running()
        if not output_path:
            output_path = os.path.join(SNAP_IO, "mcp_view.png")
        r = send_request({"type": "render", "path": output_path,
                          "width": width, "height": height})
        if not r.get("success"):
            raise RuntimeError(r.get("error", "falha no render"))
        return Image(data=base64.b64decode(r["image_base64"]), format="png")

    @mcp.tool()
    def close_freecad() -> str:
        """Encerra a instância FreeCAD do addon."""
        try:
            return _fmt(send_request({"type": "shutdown"}, timeout=5))
        except OSError:
            return "instância já encerrada"

    mcp.run()  # stdio


if __name__ == "__main__":
    main()
