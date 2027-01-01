#!/bin/bash
# ------------------------------------------------------------------------------
# Pantalla externa (HDMI / USB-C): duplicar, ampliar o apagar.
#
#   pantalla.sh            menú de rofi
#   pantalla.sh ampliar    escritorio extendido, externa a la derecha
#   pantalla.sh duplicar   las dos muestran lo mismo, al tamaño de la externa
#   pantalla.sh agrandar   todo más grande en la externa (y se recuerda)
#   pantalla.sh achicar    todo más pequeño en la externa (y se recuerda)
#   pantalla.sh apagar     apaga la externa (hasta reiniciar sesión o cambiar)
#   pantalla.sh auto       reaplica el último modo (lo llama conf/pantallas.lua)
#   pantalla.sh info       muestra qué modo y escala elegiría, sin aplicar nada
#
# Elige sola la mejor resolución y la escala según el tamaño físico. Escribe
# conf/externas.lua (ignorado por git), así sobrevive a un "hyprctl reload".
# ------------------------------------------------------------------------------

set -euo pipefail

CONF_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)/conf"
TARGET_FILE="$CONF_DIR/externas.lua"
STATE_DIR="${XDG_STATE_HOME:-$HOME/.local/state}/hypr"
STATE_FILE="$STATE_DIR/pantalla_modo"
PASOS_FILE="$STATE_DIR/pantalla_pasos.json"   # ajuste manual por pantalla, en pasos de 0.25

avisar() { notify-send "Pantalla" "$1" -t 3000 2>/dev/null || true; echo "$1"; }

ACCION="${1:-menu}"
case "$ACCION" in
    menu)
        ACCION=$(printf '%s\n' ampliar duplicar apagar agrandar achicar \
            | rofi -dmenu -i -p "Pantalla" \
              -theme-str 'window {width: 380px;} listview {lines: 5;}') || exit 0
        case "$ACCION" in ampliar|duplicar|apagar|agrandar|achicar) ;; *) exit 0 ;; esac ;;
    ampliar|duplicar|apagar|agrandar|achicar|auto|inicio|info) ;;
    *) echo "Uso: pantalla.sh [ampliar|duplicar|apagar|agrandar|achicar|auto|info]" >&2; exit 1 ;;
esac

mkdir -p "$STATE_DIR"
exec 9>"${XDG_RUNTIME_DIR:-/tmp}/hypr_pantalla.lock"
flock 9

MODO=$(cat "$STATE_FILE" 2>/dev/null || echo ampliar)
case "$ACCION" in
    ampliar|duplicar|apagar) MODO="$ACCION" ;;
    # "apagar" dura solo la sesión: que no quede una pantalla muerta sin motivo
    inicio) [ "$MODO" = apagar ] && MODO=ampliar ;;
esac

MONITORES=$(hyprctl monitors all -j)
INTERNA=$(jq -r '[.[].name | select(test("^(eDP|LVDS|DSI)"))][0] // empty' <<<"$MONITORES")

# Sin pantalla interna es un equipo de escritorio: no tocar nada.
if [ -z "$INTERNA" ]; then
    [ "$ACCION" = auto ] || [ "$ACCION" = inicio ] || avisar "No hay pantalla interna"
    exit 0
fi

PASOS=$(jq -c 'objects' "$PASOS_FILE" 2>/dev/null || true)
[ -n "$PASOS" ] || PASOS='{}'
case "$ACCION" in
    agrandar) DELTA=1 ;;
    achicar)  DELTA=-1 ;;
    *)        DELTA=0 ;;
esac
if [ "$DELTA" != 0 ]; then
    PASOS=$(jq -c --argjson m "$MONITORES" --arg interna "$INTERNA" --argjson d "$DELTA" '
        reduce ($m[] | select(.name != $interna) | .description) as $k
            (.; .[$k] = ([[(.[$k] // 0) + $d, -2] | max, 6] | min))' <<<"$PASOS")
    printf '%s\n' "$PASOS" > "$PASOS_FILE"
fi

# Una línea por externa: nombre, modo, escala, pulgadas.
#  - Resolución: la mayor que llegue a 50 Hz; a igual resolución, más Hz.
#    (No "preferred": muchas teles piden 1360x768 aunque acepten 1080p.)
#  - Escala: en monitores, según densidad (110 ppp = 1). En teles (40" o más)
#    o si no informan un tamaño creíble, la que deje ~1920 px de ancho útil.
#    Se ajusta al múltiplo de 1/120 más cercano que dé píxeles enteros, que
#    es lo que Hyprland acepta.
EXTERNAS=$(jq -r --arg interna "$INTERNA" --argjson pasos "$PASOS" '
    .[] | select(.name != $interna and (.name | test("^(HEADLESS|WL-|X11-)") | not))
    | . as $m
    | [.availableModes[] | capture("^(?<w>[0-9]+)x(?<h>[0-9]+)@(?<hz>[0-9.]+)")
       | {w: (.w|tonumber), h: (.h|tonumber), hz: (.hz|tonumber)}] as $todos
    | select($todos | length > 0)
    | ([$todos[] | select(.hz >= 49.9)] | if length > 0 then . else $todos end
       | max_by([.w * .h, .hz])) as $b
    | ((($m.physicalWidth // 0) | . * .) + (($m.physicalHeight // 0) | . * .)
       | sqrt / 25.4) as $pulg
    | (if $pulg >= 7 and $pulg < 40
       then ($b.w / ($m.physicalWidth / 25.4)) / 110
       else $b.w / 1920 end) as $ideal
    | ([[$ideal, 1] | max, 3] | min | . * 4 | round / 4) as $auto
    | ([$auto + ($pasos[$m.description] // 0) / 4, 0.5] | max) as $meta
    | ([range(60; 541) | select(($b.w * 120) % . == 0 and ($b.h * 120) % . == 0)]
       | min_by((. / 120 - $meta) | fabs)) as $k
    | [$m.name, "\($b.w)x\($b.h)@\($b.hz)", ($k / 120 * 1000000 | round / 1000000),
       ($pulg | round)] | @tsv' <<<"$MONITORES")

if [ -z "$EXTERNAS" ]; then
    # Se desconectó estando en duplicar: devolverle a la laptop su escala.
    if grep -qs "output = \"$INTERNA\"" "$TARGET_FILE"; then
        echo "-- Generado por scripts/pantalla.sh (sin pantallas externas)." > "$TARGET_FILE"
        hyprctl reload >/dev/null
    fi
    case "$ACCION" in
        auto|inicio) ;;
        *) avisar "No hay ninguna pantalla externa conectada" ;;
    esac
    exit 0
fi

if [ "$ACCION" = info ]; then
    while IFS=$'\t' read -r NOMBRE RES ESCALA PULG; do
        echo "$NOMBRE: $RES, escala $ESCALA (informa $PULG\"), modo guardado: $MODO"
    done <<<"$EXTERNAS"
    exit 0
fi

NUEVO="-- Generado por scripts/pantalla.sh (modo: $MODO). No editar a mano."
RESUMEN=""
PRINCIPAL=""
while IFS=$'\t' read -r NOMBRE RES ESCALA _; do
    case "$MODO" in
        ampliar)
            REGLA="mode = \"$RES\", position = \"auto-right\", scale = $ESCALA, mirror = \"\", disabled = false" ;;
        duplicar)
            # El escritorio toma el tamaño de la externa y la laptop la copia. Al
            # revés, la externa recibiría la imagen de la laptop encogida.
            if [ -z "$PRINCIPAL" ]; then
                PRINCIPAL="$NOMBRE"
                REGLA="mode = \"$RES\", position = \"0x0\", scale = $ESCALA, mirror = \"\", disabled = false"
            else
                REGLA="mode = \"$RES\", position = \"auto\", scale = 1, mirror = \"$PRINCIPAL\", disabled = false"
            fi ;;
        apagar)
            REGLA="disabled = true" ;;
    esac
    NUEVO+=$'\n'"hl.monitor({ output = \"$NOMBRE\", $REGLA })"
    RESUMEN+=" $NOMBRE"
    [ "$MODO" = apagar ] || RESUMEN+=" ${RES%%.*}Hz"
    [ "$MODO" = apagar ] || RESUMEN+=" x$ESCALA"
done <<<"$EXTERNAS"
if [ -n "$PRINCIPAL" ]; then
    NUEVO+=$'\n'"hl.monitor({ output = \"$INTERNA\", mode = \"preferred\", position = \"auto\", scale = 1, mirror = \"$PRINCIPAL\" })"
fi

echo "$MODO" > "$STATE_FILE"

# Si nada cambió no se recarga: evita parpadeos y bucles con monitor.added.
if [ "$NUEVO" != "$(cat "$TARGET_FILE" 2>/dev/null || true)" ]; then
    printf '%s\n' "$NUEVO" > "$TARGET_FILE"
    hyprctl reload >/dev/null
fi

case "$ACCION" in
    auto|inicio) ;;
    *) avisar "${MODO^}:$RESUMEN" ;;
esac
