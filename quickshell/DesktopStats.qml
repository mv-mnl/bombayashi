import Quickshell.Wayland
import QtQuick

// Sistema como barras de vida de videojuego
DesktopWidget {
    pos: Settings.opts.statsPos
    visible: Settings.opts.statsWidget
    contentWidth: view.width
    contentHeight: view.height
    WlrLayershell.namespace: "quickshell-stats"
    StatsView { id: view }
}
