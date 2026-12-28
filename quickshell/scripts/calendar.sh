#!/bin/bash
# Cliente de la API de calendario (github.com/mv-mnl/calendario) para Calendar.qml.
#   calendar.sh GET|DELETE /ruta        petición sin cuerpo
#   calendar.sh POST|PATCH /ruta        cuerpo JSON por stdin
#   calendar.sh login                   {"email","password"} por stdin; guarda el token
#   calendar.sh logout                  cierra la sesión y borra el token
# Imprime el cuerpo de la respuesta y, en la última línea, "CÓDIGO URL_BASE".
# CÓDIGO 0 = no se pudo conectar con ninguna dirección.
#
# El token queda en ~/.local/state/bombayashi/calendar-token (solo lo lee tu usuario).
# Ni el token ni la contraseña pasan por argumentos: se verían con `ps`.
TAILSCALE="${CALENDAR_TAILSCALE:-http://100.64.23.47:8093}"
HOME_LAN="${CALENDAR_LAN:-http://192.168.1.30:8093}"
token_file="$HOME/.local/state/bombayashi/calendar-token"

# Tailscale primero: funciona también en casa y va cifrado. La dirección local es
# HTTP sin cifrar y en otra red podría ser el equipo de alguien más.
bases=("$HOME_LAN")
[ -e /sys/class/net/tailscale0 ] && bases=("$TAILSCALE" "$HOME_LAN")

method="$1" path="$2" body="" token=""
case "$method" in
    login)      method=POST path=/auth/login; login=1; body=$(jq -c '. + {tokenMode: "bearer"}') ;;
    logout)     method=POST path=/auth/logout; logout=1 ;;
    POST|PATCH) body=$(cat) ;;
esac

if [ -z "$login" ]; then
    [ -s "$token_file" ] && token=$(<"$token_file")
    [ -n "$token" ] || { printf '\n401 \n'; exit; }
fi

out="" code=0 used=""
for base in "${bases[@]}"; do
    args=(-sS --noproxy '*' --connect-timeout 3 -m 15 -X "$method" -w '\n%{http_code} %{time_connect}')
    [ -n "$body" ] && args+=(-H "Content-Type: application/json")
    out=$(curl "${args[@]}" \
        -H @<([ -n "$token" ] && printf 'Authorization: Bearer %s\n' "$token") \
        ${body:+--data-binary @<(printf %s "$body")} \
        "$base/api/v1$path" 2>/dev/null)
    read -r code connected <<< "${out##*$'\n'}"
    out="${out%$'\n'*}"
    code=$((10#${code:-0}))
    used="$base"
    # Si llegó a conectar no se repite en la otra: podría duplicar un evento
    [[ "$connected" =~ [1-9] ]] && break
done

if [ -n "$login" ] && [ "$code" = 200 ]; then
    mkdir -p "${token_file%/*}"
    rm -f "$token_file"
    (umask 077; jq -r '.token // empty' <<< "$out" > "$token_file")
    out=$(jq -c '{user}' <<< "$out")
fi
[ -n "$logout" ] && rm -f "$token_file"

printf '%s\n%s %s\n' "$out" "$code" "$used"
