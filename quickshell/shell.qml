//@ pragma UseQApplication
import Quickshell
import QtQuick

// Punto de entrada de quickshell (`qs`). Una barra + isla por monitor.
ShellRoot {
    // Fuerza a crear los servicios al arrancar (notificaciones y OSD por IPC)
    Component.onCompleted: { Notifs.count; Osd.shown; Settings.open; Panels.current; }

    SettingsWindow {}
    PowerMenu {}
    WallpaperPicker {}
    MapWindow {}

    Variants {
        model: Quickshell.screens
        Bar {}
    }

    // Escena pixel art sobre el fondo, debajo de las ventanas
    Variants {
        model: Quickshell.screens
        DesktopScene {}
    }
}
