"""Gateway HTTP somente leitura para telemetria de campo.

O gateway é o ponto único onde os adaptadores de campo (HART, OPC UA, MQTT,
Zigbee, Wi-Fi, Modbus, SAP, API, historian) serão conectados. Nesta versão ele
serve um backend mock baseado no simulador, com o mesmo contrato JSON que o
adaptador OPC UA real deverá respeitar.

Endpoints: /health, /tags, /snapshot. Token Bearer opcional (recomendado).
Nenhum endpoint escreve no campo.
"""

from __future__ import annotations

import argparse
import json
import threading
from datetime import datetime
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from typing import Any, Callable, Dict, Mapping, Optional, Tuple
from urllib.parse import urlparse

SnapshotProvider = Callable[[], Mapping[str, Mapping[str, Any]]]


def _jsonable(tags: Mapping[str, Mapping[str, Any]]) -> Dict[str, Dict[str, Any]]:
    out: Dict[str, Dict[str, Any]] = {}
    for tag, item in tags.items():
        row = dict(item)
        ts = row.get("timestamp")
        if isinstance(ts, datetime):
            row["timestamp"] = ts.isoformat()
        out[tag] = row
    return out


class Gateway:
    """Estado do gateway: provedor de snapshot, token e identificação do ativo."""

    def __init__(self, provider: SnapshotProvider, token: Optional[str] = None, asset_id: str = "CMP01") -> None:
        self.provider = provider
        self.token = token
        self.asset_id = asset_id


class _Handler(BaseHTTPRequestHandler):
    server_version = "CompressoresGateway/0.1"

    def log_message(self, fmt: str, *args: Any) -> None:
        return None

    def _send(self, code: int, payload: Mapping[str, Any]) -> None:
        body = json.dumps(payload, ensure_ascii=False).encode("utf-8")
        self.send_response(code)
        self.send_header("Content-Type", "application/json; charset=utf-8")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def _authorized(self) -> bool:
        token = self.server.gateway.token
        if not token:
            return True
        header = self.headers.get("Authorization", "")
        return header == f"Bearer {token}"

    def do_GET(self) -> None:
        path = urlparse(self.path).path
        if path == "/health":
            self._send(200, {"ok": True, "servico": "compressores-gateway"})
            return
        if not self._authorized():
            self._send(401, {"erro": "token ausente ou inválido"})
            return
        gateway = self.server.gateway
        if path == "/snapshot":
            tags = _jsonable(gateway.provider())
            self._send(200, {
                "asset_id": gateway.asset_id,
                "source": "field",
                "timestamp": datetime.now().isoformat(),
                "tags": tags,
            })
            return
        if path == "/tags":
            tags = _jsonable(gateway.provider())
            self._send(200, {"total": len(tags), "tags": sorted(tags)})
            return
        self._send(404, {"erro": "rota desconhecida"})


class GatewayServer(ThreadingHTTPServer):
    daemon_threads = True

    def __init__(self, address: Tuple[str, int], gateway: Gateway) -> None:
        super().__init__(address, _Handler)
        self.gateway = gateway


def _demo_provider() -> Mapping[str, Mapping[str, Any]]:
    from compressor_sim import pi_telemetry, parametros_default, simular

    params = parametros_default()
    resultado = simular(params)
    return pi_telemetry.extrair_snapshot_pi(resultado, params, prefixo="CMP01", adicionar_ruido=True)


def iniciar_servidor(
    host: str = "127.0.0.1",
    port: int = 0,
    token: Optional[str] = None,
    provider: Optional[SnapshotProvider] = None,
) -> Tuple[GatewayServer, threading.Thread]:
    """Inicia o gateway em uma thread e retorna servidor e thread."""
    gateway = Gateway(provider or _demo_provider, token=token)
    server = GatewayServer((host, port), gateway)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    return server, thread


def main() -> None:
    parser = argparse.ArgumentParser(description="Gateway somente leitura de telemetria")
    parser.add_argument("--host", default="127.0.0.1")
    parser.add_argument("--port", type=int, default=8765)
    parser.add_argument("--token", default=None)
    args = parser.parse_args()
    server, thread = iniciar_servidor(args.host, args.port, args.token)
    print(f"gateway em http://{args.host}:{server.server_address[1]} (token={'sim' if args.token else 'não'})")
    try:
        thread.join()
    except KeyboardInterrupt:
        server.shutdown()
        server.server_close()


if __name__ == "__main__":
    main()
