#!/bin/bash
# Compila Cybercenter con el código de esta carpeta y lo instala en ~/.local/bin.
# No descarga código: las dependencias de Rust están en vendor/.
#
#   bash ~/bombayashi/cybercenter/install.sh            instala o actualiza
#   bash ~/bombayashi/cybercenter/install.sh --force    recompila aunque no haya cambios
#   bash ~/bombayashi/cybercenter/install.sh --remove   lo desinstala
set -euo pipefail

SRC="$(cd "$(dirname "$0")" && pwd)"
BIN="$HOME/.local/bin/cybercenter"
DESKTOP="$HOME/.local/share/applications/cybercenter.desktop"
STAMP="$HOME/.local/state/bombayashi/cybercenter.version"
BUILD="${XDG_CACHE_HOME:-$HOME/.cache}/bombayashi/cybercenter-build"
MIN_RUST="1.99"

die() { echo "[x] $*" >&2; exit 1; }

[[ $EUID -eq 0 ]] && die "No ejecutes esto como root"

case "${1:-}" in
    ""|--force) ;;
    --remove)
        rm -f "$BIN" "$DESKTOP" "$STAMP"
        rm -rf "$BUILD"
        echo "Cybercenter desinstalado (la configuración de ~/.config/cybercenter se conserva)."
        exit 0 ;;
    *) die "uso: install.sh [--force|--remove]" ;;
esac

# Huella del código: evita recompilar si no cambió nada desde la última vez
version=$(cd "$SRC" && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum | sha256sum | cut -d' ' -f1)
if [[ "${1:-}" != "--force" && -x "$BIN" && "$(cat "$STAMP" 2>/dev/null)" == "$version" ]]; then
    echo "Cybercenter ya está al día: $BIN"
    exit 0
fi

# Con -Syu: instalar solo rust en un Arch sin actualizar puede dejarlo sin sus librerías
if ! command -v cargo &>/dev/null || ! command -v cc &>/dev/null; then
    echo "Instalando Rust (actualiza también el sistema)..."
    sudo pacman -Syu --needed --noconfirm rust base-devel
fi

cd "$SRC"   # aquí está .cargo/config.toml, que apunta a vendor/
rust=$(rustc --version | cut -d' ' -f2)
[[ "$(printf '%s\n' "$MIN_RUST" "$rust" | sort -V | head -n1)" == "$MIN_RUST" ]] \
    || die "Se necesita Rust $MIN_RUST o superior (tienes $rust)"

CARGO_TARGET_DIR="$BUILD" cargo build --release --locked --offline --bin cybercenter

mkdir -p "$(dirname "$BIN")" "$(dirname "$DESKTOP")" "$(dirname "$STAMP")"
install -m 755 "$BUILD/release/cybercenter" "$BIN"

# Entrada para rofi (SUPER + R)
cat > "$DESKTOP" <<EOF
[Desktop Entry]
Type=Application
Name=Cybercenter
Comment=Panel de control en la terminal
Exec=kitty --class cybercenter --title Cybercenter "$BIN"
Icon=utilities-system-monitor
Terminal=false
Categories=System;Monitor;
EOF

echo "$version" > "$STAMP"
rm -rf "$BUILD"   # archivos intermedios de la compilación

echo "Cybercenter instalado en $BIN"
echo "Pruébalo sin conexión con: cybercenter --demo"
