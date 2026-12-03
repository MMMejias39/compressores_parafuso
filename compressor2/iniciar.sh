#!/usr/bin/env bash
# Inicia o Digital Twin Compressor 2.0 (Rust/Axum) em http://localhost:8080.
#
# Uso:
#   ./iniciar.sh                    sobe o servidor e abre o navegador
#   ./iniciar.sh --stop             encerra o servidor iniciado por este script
#   ./iniciar.sh --restart          encerra qualquer instância e sobe de novo
#   ./iniciar.sh --status           mostra se está no ar
#   ./iniciar.sh --instalar-atalho  instala o atalho no menu do GNOME
#   ./iniciar.sh --instalar-servico instala e ativa o serviço systemd de usuário
#   ./iniciar.sh --remover-servico  desativa e remove o serviço systemd
#
# Variáveis:
#   COMPRESSOR2_NO_BROWSER=1        não abre o navegador
set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

URL="http://localhost:8080"
LOG="target/compressor2.log"
PIDFILE="target/compressor2.pid"
SERVICO="compressor2.service"

resolver_binario() {
  local cand
  for cand in target/release/compressor2 target/debug/compressor2; do
    if [[ -x "$cand" ]]; then
      realpath "$cand"
      return 0
    fi
  done
  echo "Binário não encontrado; compilando..." >&2
  cargo build --bin compressor2 >&2
  realpath target/debug/compressor2
}

parar() {
  if systemctl --user is-active --quiet "$SERVICO" 2>/dev/null; then
    systemctl --user stop "$SERVICO"
    echo "Serviço systemd parado (a unidade continua instalada)."
    return 0
  fi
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
  if systemctl --user is-active --quiet "$SERVICO" 2>/dev/null; then
    echo "Serviço systemd: ativo"
  fi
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
  cat >"$destino" <<EOF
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

instalar_servico() {
  local unitdir="$HOME/.config/systemd/user"
  local unit="$unitdir/$SERVICO"
  local bin
  bin="$(resolver_binario)"

  if curl -fsS "$URL/api/health" >/dev/null 2>&1; then
    echo "Já há um servidor no ar em $URL; encerrando antes de ativar o serviço..."
    parar
    sleep 1
  fi

  mkdir -p "$unitdir"
  cat >"$unit" <<EOF
[Unit]
Description=Digital Twin Compressor 2.0 (Rust/Axum)

[Service]
Type=simple
WorkingDirectory=$SCRIPT_DIR
ExecStart=$bin
Restart=on-failure
RestartSec=3

[Install]
WantedBy=default.target
EOF
  echo "Unidade criada em $unit"

  if ! systemctl --user daemon-reload; then
    echo "Não foi possível falar com o systemd do usuário." >&2
    echo "Ative manualmente com: systemctl --user enable --now $SERVICO" >&2
    return 1
  fi
  systemctl --user enable --now "$SERVICO"
  echo "Serviço ativado. Ele sobe com a sessão e reinicia em caso de falha."
  echo "Logs: journalctl --user -u $SERVICO -f"
  systemctl --user --no-pager status "$SERVICO" || true
}

remover_servico() {
  systemctl --user disable --now "$SERVICO" 2>/dev/null || true
  rm -f "$HOME/.config/systemd/user/$SERVICO"
  systemctl --user daemon-reload 2>/dev/null || true
  echo "Serviço removido. O servidor manual, se houver, não foi tocado."
}

reiniciar() {
  if systemctl --user is-active --quiet "$SERVICO" 2>/dev/null; then
    systemctl --user restart "$SERVICO"
    echo "Serviço systemd reiniciado."
    return 0
  fi
  pkill -x compressor2 2>/dev/null || true
  rm -f "$PIDFILE"
  sleep 1
  subir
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

  local bin
  bin="$(resolver_binario)"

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
  --restart|--reiniciar) reiniciar ;;
  --status) status ;;
  --instalar-atalho) instalar_atalho ;;
  --instalar-servico) instalar_servico ;;
  --remover-servico) remover_servico ;;
  "") subir ;;
  *)
    echo "Uso: $0 [--stop|--restart|--status|--instalar-atalho|--instalar-servico|--remover-servico]" >&2
    exit 2
    ;;
esac
