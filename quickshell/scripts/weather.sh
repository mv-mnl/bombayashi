#!/bin/bash
# Clima actual en JSON para la escena pixel art (Weather.qml).
#   weather.sh                  ubicación automática (ver abajo)
#   weather.sh "LUGAR"          lugar fijo
#   weather.sh --save "LUGAR"   recordar que aquí (redes wifi visibles) es LUGAR
# LUGAR: "Ciudad" (prefiere tu zona horaria) · "Ciudad, País o departamento"
#        · "Nombre 13.69,-88.10" · "13.69,-88.10" (punto del mapa)
#
# Automática, en orden:
#   1. Lugares guardados: se reconocen por las redes wifi cercanas (todo local)
#   2. BeaconDB: posición a partir de BSSID + señal de las redes (sin nombres)
#   3. ipwho.is: por IP; suele dar la ciudad del proveedor ("approx": true)
# Sin red devuelve la última respuesta guardada con "stale": true.
save=
[ "$1" = "--save" ] && { save=1; shift; }
city="$1"
dir="${XDG_CACHE_HOME:-$HOME/.cache}/bombayashi"
places="$HOME/.local/state/bombayashi/places.json"
mkdir -p "$dir" "${places%/*}"
[ -s "$places" ] || echo '[]' > "$places"

get() { curl -fsS -m 12 -A "desktop-weather-widget/1.0" "$@" 2>/dev/null; }

fallback() {
    [ -z "$save" ] && [ -s "$out" ] && jq -c '. + {stale: true}' "$out" && exit 0
    jq -nc --arg e "$1" '{error: $e}'
    exit 1
}

# Redes visibles: [{macAddress, signalStrength}]. Se omiten las ocultas y *_nomap
scan() {
    timeout 15 nmcli -t -e no -f SIGNAL,BSSID,SSID dev wifi list 2>/dev/null | jq -Rnc '[inputs
        | capture("^(?<s>[0-9]+):(?<b>([0-9A-Fa-f]{2}:){5}[0-9A-Fa-f]{2}):(?<n>.*)$")
        | select(.n | test("_nomap$|^$") | not)
        | {macAddress: (.b | ascii_downcase), signalStrength: ((.s | tonumber) / 2 - 100 | floor)}]'
}

# Lugar guardado con más redes en común. Pide 2 coincidencias (1 si al guardarlo
# se veían menos de 3) para no confundirse con el hotspot de un teléfono.
known_place() {
    jq -r --argjson w "$wifi" '($w | map(.macAddress)) as $now
        | map(. + {n: ([.aps[] | select(IN($now[]))] | length)})
        | map(select(.n >= (if (.aps | length) < 3 then 1 else 2 end)))
        | max_by(.n) | .place // empty' "$places"
}

# LUGAR escrito -> {city, lat, lon}
geocode() {
    local coords='^(.*[^0-9.,-])?(-?[0-9]+(\.[0-9]+)?), *(-?[0-9]+(\.[0-9]+)?)$' name region zone res
    if [[ $1 =~ $coords ]]; then
        jq -nc --arg c "${BASH_REMATCH[1]}" --argjson lat "${BASH_REMATCH[2]}" --argjson lon "${BASH_REMATCH[4]}" \
            '{city: ($c | gsub("^ +| +$"; "")), lat: $lat, lon: $lon}' > "$loc.tmp"
        # Sin nombre (punto del mapa): se busca el del municipio
        if [ -n "${BASH_REMATCH[1]// /}" ]; then cat "$loc.tmp"
        else reverse "$(jq -c '{lat, lon}' "$loc.tmp")"; fi
        rm -f "$loc.tmp"
        return
    fi
    name=${1%%,*}; region=
    [[ $1 == *,* ]] && region=$(sed 's/^[^,]*, *//' <<<"$1")
    zone=$(timedatectl show -p Timezone --value 2>/dev/null)
    res=$(get -G "https://geocoding-api.open-meteo.com/v1/search" \
            --data-urlencode "name=$name" -d count=30 -d language=es) || return 2
    jq -ce --arg r "$region" --arg z "$zone" '
        [.results[]? | select($r == "" or ([.country, .admin1, .country_code] | map(. // "" | ascii_downcase)
            | any(contains($r | ascii_downcase))))]
        | (map(select(.timezone == $z)) + .)[0] | select(. != null)
        | (.admin1 // "" | sub("^(Departamento|Provincia|Estado) de(l)? "; "")) as $dep
        | {city: (.name + (if $dep == "" or $dep == .name then "" else ", " + $dep end)), lat: .latitude, lon: .longitude}' <<<"$res"
}

# {lat, lon} -> {city: "Municipio, Departamento", lat, lon}
reverse() {
    get "https://nominatim.openstreetmap.org/reverse?format=jsonv2&zoom=14&accept-language=es&$(jq -r 'map_values(. * 100 | round / 100) | "lat=\(.lat)&lon=\(.lon)"' <<<"$1")" \
        | jq -c --argjson p "$1" '(.address // {}) as $a
            | {city: ([($a.city // $a.town // $a.district // $a.village // $a.municipality // $a.county), ($a.state // "" | sub("^Departamento de "; ""))]
                | map(select(. != null and . != "")) | join(", ") | if . == "" then "Aquí" else . end)} + $p' \
        | grep . || jq -c '{city: "Aquí"} + .' <<<"$1"
}

by_wifi() {
    [ "$(jq length <<<"$wifi")" -ge 2 ] || return 1
    local pos
    pos=$(jq -c '{considerIp: false, wifiAccessPoints: .}' <<<"$wifi" \
        | get -H 'Content-Type: application/json' -d @- https://api.beacondb.net/v1/geolocate \
        | jq -ce 'select(.location and (.accuracy // 0) < 25000) | {lat: (.location.lat * 100 | round / 100), lon: (.location.lng * 100 | round / 100)}') || return 1
    reverse "$pos"
}

wifi='[]'
if [ -n "$save" ] || [ -z "$city" ]; then
    wifi=$(scan); [ -n "$wifi" ] || wifi='[]'
fi
if [ -n "$save" ]; then
    [ -n "$city" ] || fallback "escribe un lugar"
    [ "$wifi" != "[]" ] || fallback "no veo redes wifi para recordar el lugar"
fi
[ -n "$city" ] || city=$(known_place)

if [ -n "$city" ]; then id="$city"
else id="auto $(nmcli -t -f UUID connection show --active 2>/dev/null | sort | tr '\n' ' ')"; fi
key=$(printf '%s' "v2 $id" | md5sum | cut -c1-12)
loc="$dir/loc-$key.json"
out="$dir/weather-$key.json"

if [ -n "$city" ]; then
    if [ ! -s "$loc" ]; then
        new=$(geocode "$city"); rc=$?
        [ $rc = 2 ] && fallback "sin red"
        [ -n "$new" ] || fallback "ciudad no encontrada"
        printf '%s\n' "$new" > "$loc"
    fi
elif [ ! -s "$loc" ] || [ -n "$(find "$loc" -mmin +30)" ]; then
    new=$(by_wifi) || new=$(get "https://ipwho.is/" \
        | jq -ce 'select(.success) | {city, lat: .latitude, lon: .longitude, approx: true}')
    [ -n "$new" ] && printf '%s\n' "$new" > "$loc"
fi
[ -s "$loc" ] || fallback "sin ubicación"

if [ -n "$save" ]; then
    # Reemplaza lo que hubiera guardado para estas mismas redes
    old=$(known_place)
    jq --arg p "$city" --arg old "$old" --argjson w "$wifi" \
        'map(select(.place != $old and .place != $p)) + [{place: $p, aps: ((map(select(.place == $p) | .aps[]) + ($w | map(.macAddress))) | unique)}]' \
        "$places" > "$places.tmp" && mv "$places.tmp" "$places"
fi

# Dos decimales (~1 km) bastan para el clima
read -r lat lon < <(jq -r '[.lat, .lon] | map(. * 100 | round / 100) | join(" ")' "$loc")

res=$(get "https://api.open-meteo.com/v1/forecast?latitude=$lat&longitude=$lon&current=temperature_2m,apparent_temperature,is_day,weather_code,cloud_cover,wind_speed_10m&daily=sunrise,sunset&timezone=auto&timeformat=unixtime&forecast_days=1") \
    || { save=; fallback "sin red"; }

jq -ce --slurpfile l "$loc" '{
    city: $l[0].city, approx: ($l[0].approx // false), lat: $l[0].lat, lon: $l[0].lon, offset: .utc_offset_seconds,
    temp: .current.temperature_2m, feels: .current.apparent_temperature,
    code: .current.weather_code, isDay: (.current.is_day == 1),
    clouds: .current.cloud_cover, wind: .current.wind_speed_10m,
    sunrise: .daily.sunrise[0], sunset: .daily.sunset[0]
}' <<<"$res" > "$out.tmp" && mv "$out.tmp" "$out" && cat "$out" || fallback "respuesta inválida"
