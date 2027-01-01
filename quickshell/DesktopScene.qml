import Quickshell.Wayland
import Quickshell.Services.UPower
import QtQuick

// Escena pixel art (clima, hora y lugar)
DesktopWidget {
    id: win

    pos: Settings.opts.scenePos
    visible: Settings.opts.scene
    contentWidth: scene.width
    contentHeight: scene.height + (caption.visible ? caption.height : 0)
    WlrLayershell.namespace: "quickshell-scene"

    PixelScene {
        id: scene
        px: Math.max(1, Settings.opts.scenePx)
        animate: win.visible && win.uncovered && !UPower.onBattery && Settings.opts.animations   // con batería queda quieta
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
