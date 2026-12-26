#!/bin/bash
# tile.sh Z X Y -> ruta local de una tesela de OpenStreetMap (caché de 30 días)
[[ "$1/$2/$3" =~ ^[0-9]+/[0-9]+/[0-9]+$ ]] || exit 1
dir="${XDG_CACHE_HOME:-$HOME/.cache}/bombayashi/tiles/$1/$2"
f="$dir/$3.png"
if [ ! -s "$f" ] || [ -n "$(find "$f" -mtime +30)" ]; then
    mkdir -p "$dir"
    tmp="$f.$$"
    curl -fsS -m 15 -A "desktop-weather-widget/1.0" -o "$tmp" \
        "https://tile.openstreetmap.org/$1/$2/$3.png" 2>/dev/null && mv "$tmp" "$f"
    rm -f "$tmp"
fi
[ -s "$f" ] && echo "$f"
