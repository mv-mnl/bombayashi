#!/bin/bash
# Abre Cybercenter en una kitty flotante con el fondo del tema (panel de Sistema).
# Si ya está abierto, lo cierra (toggle).

if pkill -f "kitty --class cybercenter-float" 2>/dev/null; then
    exit 0
fi

BIN="$HOME/.local/bin/cybercenter"
if [ ! -x "$BIN" ]; then
    notify-send -a "Cybercenter" "No está instalado" "Ejecuta: bash ~/bombayashi/cybercenter/install.sh"
    exit 1
fi

STATE="$HOME/.local/state/bombayashi/settings-ahorro.json"
BG="#0d0d0d"; FG="#e6e6e6"; OPACITY="0.88"
if [ -f "$STATE" ]; then
    BG=$(jq -r '.bg // "#0d0d0d"' "$STATE")
    FG=$(jq -r '.fg // "#e6e6e6"' "$STATE")
    OPACITY=$(jq -r '.barOpacity // 0.88' "$STATE")
fi

exec kitty --class cybercenter-float --title Cybercenter \
    -o background="$BG" -o foreground="$FG" \
    -o background_opacity="$OPACITY" \
    -o window_padding_width=8 \
    -o tab_bar_style=hidden \
    -o confirm_os_window_close=0 \
    -e "$BIN"
