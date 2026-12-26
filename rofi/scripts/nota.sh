#!/bin/bash
# Agregar un pendiente al escritorio desde cualquier ventana (SUPER + T)
nota=$(rofi -dmenu -p "󰄲  Pendiente" -l 0 -theme-str 'window {width: 540px;} entry {placeholder: "¿qué hay que hacer?";}' < /dev/null)
[ -n "${nota// /}" ] && qs ipc call notes add "$nota"
