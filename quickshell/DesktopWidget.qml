import Quickshell
import Quickshell.Wayland
import Quickshell.Hyprland
import Quickshell.Widgets
import QtQuick

// Base de los widgets de escritorio: tarjeta en la capa Bottom (sobre el fondo,
// debajo de las apps) anclada a una esquina o al centro
PanelWindow {
    id: win

    required property var modelData
    property string pos: "tl"                 // tl tr bl br center
    property bool interactive: false          // false: los clics pasan al escritorio
    default property alias body: frame.data
    property alias contentWidth: frame.width
    property alias contentHeight: frame.height

    readonly property var workspace: Hyprland.monitorFor(modelData)?.activeWorkspace ?? null
    // Con ventanas encima no hace falta animar (ahorra batería)
    readonly property bool uncovered: (workspace?.toplevels.values.length ?? 0) === 0

    screen: modelData
    anchors {
        top: win.pos[0] === "t"
        bottom: win.pos[0] === "b"
        left: win.pos === "tl" || win.pos === "bl"
        right: win.pos === "tr" || win.pos === "br"
    }
    margins { top: 28; bottom: 28; left: 28; right: 28 }
    implicitWidth: frame.width
    implicitHeight: frame.height
    exclusiveZone: 0
    color: "transparent"
    mask: interactive ? null : nothing
    Region { id: nothing }

    WlrLayershell.layer: WlrLayer.Bottom
    WlrLayershell.keyboardFocus: interactive ? WlrKeyboardFocus.OnDemand : WlrKeyboardFocus.None

    ClippingRectangle {
        id: frame
        radius: 16
        color: Theme.bg
    }
}
