#!/usr/bin/env bash
# Inicia o Digital Twin Compressor 2.0 (Rust/Axum) em http://localhost:8080.
#
# Uso:
#   ./iniciar.sh                 sobe o servidor e abre o navegador
#   ./iniciar.sh --stop          encerra o servidor iniciado por este script
#   ./iniciar.sh --status        mostra se está no ar
#   ./iniciar.sh --instalar-atalho  instala o atalho no menu do GNOME
#
# Variáveis:
#   COMPRESSOR2_NO_BROWSER=1     não abre o navegador
set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

URL="http://localhost:8080"
LOG="target/compressor2.log"
PIDFILE="target/compressor2.pid"

parar() {
  if [[ -f "$PIDFILE" ]]; then
    local pid
    pid="$(cat "$PIDFILE")"
    if kill -0 "$pid" 2>/dev/null; then
      kill "$pid"
      echo "Servidor encerrado (PID $pid)."
    else
      echo "PID $pid não está mais ativo."
    fi
    rm -f "$PIDFILE"
  else
    echo "Nenhum servidor iniciado por este script (sem $PIDFILE)."
  fi
}

status() {
  if curl -fsS "$URL/api/health" >/dev/null 2>&1; then
    echo "No ar em $URL"
    curl -s "$URL/api/health"
    echo
  else
    echo "Parado (nada respondendo em $URL)."
    return 1
  fi
}

instalar_atalho() {
  local destino="$HOME/.local/share/applications/compressor2.desktop"
  mkdir -p "$(dirname "$destino")"
  chmod +x "$SCRIPT_DIR/iniciar.sh"
  cat > "$destino" <<EOF
[Desktop Entry]
Type=Application
Version=1.0
Name=Digital Twin Compressor 2.0
Comment=Abre o gêmeo digital Rust/Axum em localhost:8080
Exec=$SCRIPT_DIR/iniciar.sh
Path=$SCRIPT_DIR
Icon=utilities-terminal
Terminal=false
Categories=Engineering;Science;
StartupNotify=true
EOF
  echo "Atalho instalado em $destino"
  if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$HOME/.local/share/applications" >/dev/null 2>&1 || true
  fi
  echo "Procure por \"Digital Twin Compressor 2.0\" no menu de aplicativos."
}

abrir_navegador() {
  [[ -n "${COMPRESSOR2_NO_BROWSER:-}" ]] && return 0
  if command -v xdg-open >/dev/null 2>&1 && [[ -n "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ]]; then
    xdg-open "$URL" >/dev/null 2>&1 &
  fi
}

subir() {
  if curl -fsS "$URL/api/health" >/dev/null 2>&1; then
    echo "Já está no ar em $URL"
    abrir_navegador
    return 0
  fi

  local bin=""
  local cand
  for cand in target/release/compressor2 target/debug/compressor2; do
    if [[ -x "$cand" ]]; then
      bin="$cand"
      break
    fi
  done

  if [[ -z "$bin" ]]; then
    echo "Binário não encontrado; compilando..."
    cargo build --bin compressor2
    bin="target/debug/compressor2"
  fi

  mkdir -p target
  nohup "$bin" >>"$LOG" 2>&1 &
  echo $! >"$PIDFILE"
  echo "Subindo $bin (PID $(cat "$PIDFILE"))..."

  local i
  for i in $(seq 1 30); do
    if curl -fsS "$URL/api/health" >/dev/null 2>&1; then
      echo "No ar em $URL"
      abrir_navegador
      return 0
    fi
    sleep 1
  done

  echo "Falha ao subir o servidor. Últimas linhas de $LOG:" >&2
  tail -20 "$LOG" >&2 || true
  return 1
}

case "${1:-}" in
  --stop|--parar) parar ;;
  --status) status ;;
  --instalar-atalho) instalar_atalho ;;
  "") subir ;;
  *)
    echo "Uso: $0 [--stop|--status|--instalar-atalho]" >&2
    exit 2
    ;;
esac
