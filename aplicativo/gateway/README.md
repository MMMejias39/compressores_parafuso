# Gateway de telemetria — somente leitura

Serviço HTTP que expõe o snapshot de telemetria do ativo no contrato usado pelo
aplicativo. Nesta versão o backend é **mock** (simulador); o adaptador OPC UA
real deve respeitar o mesmo JSON. Nenhum endpoint escreve no campo.

## Requisitos

- Python 3.12+ (o venv do aplicativo já atende).
- Nenhuma dependência externa: usa a biblioteca padrão.
- Rede local; não exponha o gateway fora da rede OT sem TLS e proxy autenticado.

## Uso

Na pasta `aplicativo/`:

```bash
venv/bin/python -m gateway.servidor --port 8765 --token troque-este-token
```

Saída esperada:

```text
gateway em http://127.0.0.1:8765 (token=sim)
```

## Endpoints

| Rota | Autenticação | Resposta |
|---|---|---|
| `/health` | não | `{"ok": true, "servico": "compressores-gateway"}` |
| `/tags` | Bearer | total e lista de tags |
| `/snapshot` | Bearer | ativo, origem `field`, timestamp e tags |

Exemplo:

```bash
curl -s http://127.0.0.1:8765/health
curl -s -H 'Authorization: Bearer troque-este-token' http://127.0.0.1:8765/snapshot
```

Sem o token correto, `/snapshot` responde `401`.

## Consumo pelo app

```python
from compressor_sim.http_source import HttpSource

fonte = HttpSource("http://127.0.0.1:8765", token="troque-este-token")
frame = fonte.snapshot()   # kind == "field"
```

## Limitações conhecidas

- Backend mock: os dados vêm do simulador, não de um PLC.
- OPC UA, HART, MQTT, Zigbee, Wi-Fi, Modbus, SAP e APIs ainda não estão conectados;
  o gateway é o ponto de extensão para esses adaptadores.
- Sem TLS e sem rotação de token nesta versão; use apenas em rede local.
- Somente leitura: não há comando de escrita, setpoint ou bypass.

## Problemas comuns

| Sintoma | Causa provável | Ação |
|---|---|---|
| `HTTP 401` | token ausente/errado | repetir com `Authorization: Bearer ...` |
| `Connection refused` | gateway não iniciou ou porta ocupada | conferir o log e trocar `--port` |
| `HttpSourceError: gateway inacessível` | firewall/rede | testar `curl /health` na mesma máquina |
| snapshot vazio | provider falhou | rodar `python -m gateway.servidor` e ver o traceback |
