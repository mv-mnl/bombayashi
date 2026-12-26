import Quickshell
import Quickshell.Wayland
import Quickshell.Hyprland
import Quickshell.Widgets
import QtQuick

// Ventana de la escena pixel art: capa Bottom = sobre el fondo, debajo de las apps
PanelWindow {
    id: win

    required property var modelData
    screen: modelData

    readonly property string pos: Settings.opts.scenePos
    readonly property var workspace: Hyprland.monitorFor(modelData)?.activeWorkspace ?? null
    // Con ventanas encima no se anima (ahorra batería)
    readonly property bool uncovered: (workspace?.toplevels.values.length ?? 0) === 0

    visible: Settings.opts.scene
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
    mask: Region {}      // los clics pasan al escritorio

    WlrLayershell.layer: WlrLayer.Bottom
    WlrLayershell.namespace: "quickshell-scene"

    ClippingRectangle {
        id: frame
        width: scene.width
        height: scene.height + (caption.visible ? caption.height : 0)
        radius: 16
        color: Theme.bg

        PixelScene {
            id: scene
            px: Math.max(1, Settings.opts.scenePx)
            animate: win.visible && win.uncovered
        }

        Item {
            id: caption
            visible: Settings.opts.sceneCaption
            y: scene.height
            width: parent.width
            height: 34
            Txt {
                id: state
                anchors { right: parent.right; rightMargin: 16; verticalCenter: parent.verticalCenter }
                text: !Weather.ready && !Weather.demo ? "" : Weather.label + (Weather.stale && !Weather.demo ? " · sin red" : "")
                color: Theme.fgDim
            }
            Txt {
                anchors { left: parent.left; leftMargin: 16; right: state.left; rightMargin: 12; verticalCenter: parent.verticalCenter }
                text: Weather.demo ? "Prueba" : Weather.ready ? (Weather.approx ? "≈ " : "") + Weather.city : Weather.error || "Cargando…"
                font.bold: true
            }
        }
    }
}
