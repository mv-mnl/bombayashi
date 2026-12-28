import Quickshell.Wayland
import QtQuick

// Métricas del sistema en el escritorio
DesktopWidget {
    pos: Settings.opts.statsPos
    visible: Settings.opts.statsWidget
    contentWidth: view.width
    contentHeight: view.height
    WlrLayershell.namespace: "quickshell-stats"
    StatsView { id: view }
}
