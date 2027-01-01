#!/bin/bash
# Busca la unica imagen dentro de wallpaper/ y la aplica como fondo con hyprpaper

set -euo pipefail

DOTS="$(cd "$(dirname "$(readlink -f "$0")")/../.." && pwd)"
WALLPAPER_DIR="$DOTS/wallpaper"

mapfile -t IMAGES < <(find "$WALLPAPER_DIR" -maxdepth 1 -type f \( -iname "*.png" -o -iname "*.jpg" -o -iname "*.jpeg" -o -iname "*.webp" -o -iname "*.bmp" \) | sort)

if [ "${#IMAGES[@]}" -eq 0 ]; then
    notify-send "Wallpaper" "No hay ninguna imagen en $WALLPAPER_DIR" 2>/dev/null || true
    echo "No hay ninguna imagen en $WALLPAPER_DIR" >&2
    exit 1
fi

IMG="${IMAGES[0]}"

# Si se eligió un fondo desde la pantalla de ajustes (SUPER + S), usar ese
STATE="$HOME/.local/state/bombayashi/settings-ahorro.json"
if [ -f "$STATE" ]; then
    SAVED=$(jq -r '.wallpaper // empty' "$STATE" 2>/dev/null)
    [ -n "$SAVED" ] && [ -f "$SAVED" ] && IMG="$SAVED"
fi

# Rama ahorro: sin un fondo elegido a mano, negro puro y sin hyprpaper
if [ -z "${SAVED:-}" ]; then
    pkill -x hyprpaper || true
    exit 0
fi

if ! pgrep -x hyprpaper >/dev/null; then
    hyprpaper >/dev/null 2>&1 &
fi

# Al iniciar sesión hyprpaper puede tardar en aceptar órdenes: reintentar hasta
# que confirme que el fondo está puesto (máx. ~20 s)
for _ in $(seq 80); do
    timeout 3 hyprctl hyprpaper wallpaper ",$IMG" >/dev/null 2>&1 || true
    ACTIVE=$(timeout 3 hyprctl hyprpaper listactive 2>/dev/null || true)
    [[ "$ACTIVE" == *"$IMG"* ]] && exit 0
    sleep 0.25
done

notify-send "Wallpaper" "hyprpaper no respondió; no se pudo poner el fondo" 2>/dev/null || true
echo "hyprpaper no respondió" >&2
exit 1
