# Cybercenter (copia incluida en bombayashi)

Panel de control para la terminal: telemetría del sistema, clima, radar, vuelos,
satélites y archivos científicos. Se compila solo con lo que hay en esta carpeta.

## Instalar

```bash
bash ~/bombayashi/cybercenter/install.sh
```

El `install.sh` general de bombayashi ya lo ejecuta. Requiere Rust 1.99 o superior;
si falta, el instalador lo pone con pacman.

| Comando | Qué hace |
| --- | --- |
| `cybercenter` | Datos en vivo (se conecta a NOAA, NASA, USGS y otros servicios) |
| `cybercenter --demo` | Datos de muestra, sin conexión |
| `cybercenter --config examples/<archivo>.toml` | Abre un escritorio ya preparado |
| `install.sh --force` / `--remove` | Recompila / desinstala |

Teclas: `WASD` moverse, `Enter` abrir, `/` buscar, `p` lugares, `X` fuente del dato, `Q` dos veces para salir.
También aparece en rofi (`SUPER + R`). La configuración se guarda en `~/.config/cybercenter/`.

## Qué hay aquí

- `src/`, `tests/`, `examples/`, `docs/`: Cybercenter, commit `65522a8` de `masterhej/cybercenter` (posterior a v1.18.1).
- `worlddata/`: datos y proveedores, commit `4c0c1fa` de `masterhej/worlddata`.
- `vendor/`: dependencias de crates.io. `.cargo/config.toml` hace que Cargo use esta carpeta.

## Cambios respecto al original (2026-12-28)

- `worlddata` se usa desde esta carpeta y no desde GitHub.
- Instalador y README propios; se quitaron los scripts de release, las imágenes y videos
  de `docs/` y las herramientas de `worlddata`.

## Licencias

Cybercenter: AGPL-3.0-or-later (`LICENSE`, `NOTICE`), © Aleksandr Oreskin y CYBERFRACTURE.COM.
`worlddata`: MIT o Apache-2.0, con las atribuciones de datos en `worlddata/DATA_NOTICE.md`.
Cada paquete de `vendor/` conserva su propia licencia.
