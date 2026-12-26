import Quickshell
import Quickshell.Wayland
import Quickshell.Hyprland
import Quickshell.Widgets
import QtQuick

// Mapa para marcar dónde estás (SUPER + U). Clic = punto, Enter = guardar, Esc = cerrar
PanelWindow {
    id: win

    visible: Weather.mapOpen
    screen: Quickshell.screens.find(s => s.name === Hyprland.focusedMonitor?.name) ?? Quickshell.screens[0]
    anchors { top: true; bottom: true; left: true; right: true }
    exclusionMode: ExclusionMode.Ignore
    color: Qt.rgba(0, 0, 0, 0.45)

    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "quickshell-settings"      // mismo blur que Ajustes
    WlrLayershell.keyboardFocus: visible ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None

    onVisibleChanged: if (visible) {
        map.show(Weather.lat, Weather.lon, Weather.approx ? 8 : 11);
        card.forceActiveFocus();
    }

    function save() {
        if (!map.pinned) return;
        Weather.here(map.pinLat.toFixed(4) + "," + map.pinLon.toFixed(4));
        Weather.mapOpen = false;
    }

    MouseArea { anchors.fill: parent; onClicked: Weather.mapOpen = false }

    ClippingRectangle {
        id: card
        anchors.centerIn: parent
        width: Math.min(1100, win.width - 80)
        height: Math.min(760, win.height - 120)
        radius: 24
        color: Theme.bgSolid
        focus: true
        Keys.onEscapePressed: Weather.mapOpen = false
        Keys.onReturnPressed: win.save()
        Keys.onEnterPressed: win.save()

        MouseArea { anchors.fill: parent }

        MapView {
            id: map
            anchors { top: parent.top; left: parent.left; right: parent.right; bottom: bar.top }
        }

        Column {
            anchors { right: map.right; top: map.top; margins: 14 }
            spacing: 8
            Button { text: "+"; onClicked: map.zoomAt(map.width / 2, map.height / 2, 1) }
            Button { text: "−"; onClicked: map.zoomAt(map.width / 2, map.height / 2, -1) }
        }

        Item {
            id: bar
            anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
            height: 64
            Column {
                anchors { left: parent.left; leftMargin: 22; verticalCenter: parent.verticalCenter }
                spacing: 3
                Txt { text: "¿Dónde estás?"; font.pixelSize: 15; font.bold: true }
                Txt {
                    text: map.pinned ? `${map.pinLat.toFixed(4)}, ${map.pinLon.toFixed(4)} · Enter para guardar`
                                     : "Clic para poner el punto · arrastra para mover · rueda para acercar"
                    color: Theme.fgDim
                    font.pixelSize: 11
                }
            }
            Row {
                anchors { right: parent.right; rightMargin: 18; verticalCenter: parent.verticalCenter }
                spacing: 8
                Button { text: "Cancelar"; onClicked: Weather.mapOpen = false }
                Button { text: "Estoy aquí"; primary: map.pinned; opacity: map.pinned ? 1 : 0.5; onClicked: win.save() }
            }
        }
    }
}
