#!/bin/bash
# Enlaza el estilo de Firefox (firefox/) al perfil por defecto.
# Si Firefox nunca se abrió en este equipo, crea el perfil primero.
# Se puede repetir sin problema; lo que ya hubiera se guarda como *.bak.
set -euo pipefail

DOTS="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
STATE="$HOME/.local/state/bombayashi"
# Firefox usa ~/.config/mozilla en instalaciones nuevas y ~/.mozilla en antiguas
ROOTS=("${XDG_CONFIG_HOME:-$HOME/.config}/mozilla/firefox" "$HOME/.mozilla/firefox")

# Rutas de los perfiles que Firefox abre por defecto
find_profiles() {
    local root rel
    for root in "${ROOTS[@]}"; do
        [ -f "$root/profiles.ini" ] || continue
        # [Install*] Default=ruta manda; si no hay, el [Profile*] con Default=1
        awk -F= '
            /^\[/ { sec = $0; path = ""; next }
            sec ~ /^\[Install/ && $1 == "Default" { inst[++n] = substr($0, 9) }
            sec ~ /^\[Profile/ && $1 == "Path"    { path = substr($0, 6) }
            sec ~ /^\[Profile/ && $1 == "Default" && $2 == 1 { def = path }
            END { if (n) for (i = 1; i <= n; i++) print inst[i]; else if (def) print def }
        ' "$root/profiles.ini" | sort -u | while IFS= read -r rel; do
            case "$rel" in /*) ;; *) rel="$root/$rel" ;; esac
            if [ -d "$rel" ]; then echo "$rel"; fi
        done
    done
}

link() { # origen destino
    if [ -e "$2" ] && [ ! -L "$2" ]; then
        mv --backup=numbered "$2" "$2.bak"
        echo "  backup: $2.bak"
    fi
    ln -sfn "$1" "$2"
    echo "  linked: $2 -> $1"
}

# userContent.css tiene que ser un archivo real: si es un enlace, Firefox no
# resuelve sus @import. Solo importa los colores y el CSS del repo.
CONTENT='/* Generado por bombayashi/firefox/apply.sh. Edita firefox/userContent.css en el repo. */
@import "bombayashi-colors.css";
@import "bombayashi-content.css";'

write_content() { # destino
    if [ -L "$1" ]; then
        rm "$1"
    elif [ -e "$1" ] && [ "$(cat "$1")" != "$CONTENT" ]; then
        mv --backup=numbered "$1" "$1.bak"
        echo "  backup: $1.bak"
    fi
    printf '%s\n' "$CONTENT" > "$1"
    echo "  created: $1"
}

command -v firefox >/dev/null || { echo "Firefox no está instalado" >&2; exit 1; }

mapfile -t profiles < <(find_profiles)
if (( ${#profiles[@]} == 0 )); then
    echo "  creando el perfil de Firefox..."
    timeout 15 firefox --headless about:blank >/dev/null 2>&1 || true
    mapfile -t profiles < <(find_profiles)
fi
(( ${#profiles[@]} )) || { echo "No se encontró ningún perfil: abre Firefox una vez y repite" >&2; exit 1; }

# Lo escribe quickshell; vacío hasta entonces (el CSS trae colores de reserva)
mkdir -p "$STATE"
[ -e "$STATE/firefox-colors.css" ] || : > "$STATE/firefox-colors.css"

for p in "${profiles[@]}"; do
    mkdir -p "$p/chrome"
    link "$DOTS/user.js"                "$p/user.js"
    link "$DOTS/userChrome.css"         "$p/chrome/userChrome.css"
    link "$DOTS/userContent.css"        "$p/chrome/bombayashi-content.css"
    write_content "$p/chrome/userContent.css"
    link "$STATE/firefox-colors.css"    "$p/chrome/bombayashi-colors.css"
done
echo "  Reinicia Firefox para ver los cambios."
