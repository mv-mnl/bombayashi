import Quickshell
import Quickshell.Io
import QtQuick
import QtQuick.Effects

// Mapa de teselas de OpenStreetMap (scripts/tile.sh): arrastrar, rueda = zoom,
// clic = poner el punto. Coordenadas internas: mercator normalizado 0..1
Item {
    id: map
    clip: true

    property int zoom: 9
    property real cx: 0.25
    property real cy: 0.46
    property bool pinned: false
    property real pinX: 0
    property real pinY: 0
    readonly property real pinLat: toLat(pinY)
    readonly property real pinLon: pinX * 360 - 180
    readonly property real world: 256 * Math.pow(2, zoom)

    function toX(lon) { return (lon + 180) / 360 }
    function toY(lat) { const s = Math.sin(lat * Math.PI / 180); return 0.5 - Math.log((1 + s) / (1 - s)) / (4 * Math.PI) }
    function toLat(y) { return Math.atan(Math.sinh(Math.PI * (1 - 2 * y))) * 180 / Math.PI }

    function show(lat, lon, z) {
        zoom = z;
        cx = toX(lon); cy = toY(lat);
        pinX = cx; pinY = cy;
        pinned = false;
    }
    // Zoom dejando fijo el punto (mx, my) de la pantalla
    function zoomAt(mx, my, step) {
        const z = Math.max(3, Math.min(18, zoom + step));
        if (z === zoom) return;
        const wx = cx + (mx - width / 2) / world, wy = cy + (my - height / 2) / world;
        zoom = z;
        cx = wx - (mx - width / 2) / world;
        cy = wy - (my - height / 2) / world;
    }
    function pan(dx, dy) {
        cx = ((cx - dx / world) % 1 + 1) % 1;
        cy = Math.max(0, Math.min(1, cy - dy / world));
    }

    // Cada celda conserva su tesela mientras siga visible (índice módulo cuadrícula)
    readonly property int cols: Math.ceil(width / 256) + 1
    readonly property int rows: Math.ceil(height / 256) + 1
    readonly property real originX: cx * world - width / 2
    readonly property real originY: cy * world - height / 2
    readonly property int firstCol: Math.floor(originX / 256)
    readonly property int firstRow: Math.floor(originY / 256)

    Item {
        anchors.fill: parent
        // Más apagado para que no deslumbre junto al tema oscuro
        layer.enabled: true
        layer.effect: MultiEffect { saturation: -0.45; brightness: -0.22 }

        Repeater {
            model: map.cols * map.rows
            Image {
                id: tile
                required property int index
                readonly property int n: Math.pow(2, map.zoom)
                readonly property int tx: map.firstCol + (((index % map.cols) - map.firstCol) % map.cols + map.cols) % map.cols
                readonly property int ty: map.firstRow + ((Math.floor(index / map.cols) - map.firstRow) % map.rows + map.rows) % map.rows
                readonly property string key: ty < 0 || ty >= n || !map.visible ? "" : `${map.zoom} ${(tx % n + n) % n} ${ty}`
                x: Math.round(tx * 256 - map.originX)
                y: Math.round(ty * 256 - map.originY)
                width: 256; height: 256
                asynchronous: true
                opacity: status === Image.Ready ? 1 : 0
                Behavior on opacity { enabled: Settings.opts.animations; NumberAnimation { duration: 180 } }

                // Espera a que el mapa se quede quieto antes de descargar
                onKeyChanged: { source = ""; fetch.running = false; wait.restart(); }
                Component.onCompleted: wait.restart()
                Timer {
                    id: wait
                    interval: 120
                    onTriggered: if (tile.key) {
                        fetch.asked = tile.key;
                        fetch.command = [Quickshell.shellPath("scripts/tile.sh"), ...tile.key.split(" ")];
                        fetch.running = true;
                    }
                }
                Process {
                    id: fetch
                    property string asked
                    stdout: StdioCollector {
                        onStreamFinished: if (text && fetch.asked === tile.key) tile.source = "file://" + text.trim()
                    }
                }
            }
        }
    }

    MouseArea {
        anchors.fill: parent
        property real lx
        property real ly
        property real moved: 0
        cursorShape: pressed && moved > 6 ? Qt.ClosedHandCursor : Qt.CrossCursor
        onPressed: m => { lx = m.x; ly = m.y; moved = 0; }
        onPositionChanged: m => {
            const dx = m.x - lx, dy = m.y - ly;
            moved += Math.abs(dx) + Math.abs(dy);
            lx = m.x; ly = m.y;
            if (moved > 6) map.pan(dx, dy);
        }
        onReleased: m => {
            if (moved > 6) return;
            map.pinX = ((map.cx + (m.x - width / 2) / map.world) % 1 + 1) % 1;
            map.pinY = map.cy + (m.y - height / 2) / map.world;
            map.pinned = true;
        }
        property real acc: 0      // touchpad: junta pasos pequeños
        onWheel: w => {
            acc += w.angleDelta.y;
            if (Math.abs(acc) >= 120) { map.zoomAt(w.x, w.y, acc > 0 ? 1 : -1); acc = 0; }
        }
    }

    // Punto: tenue = donde cree que estás; acento = el que pusiste
    Item {
        x: (map.pinX - map.cx) * map.world + map.width / 2
        y: (map.pinY - map.cy) * map.world + map.height / 2
        Rectangle {
            anchors.centerIn: parent
            width: 36; height: 36; radius: 18
            color: Theme.alpha(Theme.urgent, map.pinned ? 0.3 : 0.15)
        }
        Rectangle {
            anchors.centerIn: parent
            width: 14; height: 14; radius: 7
            color: map.pinned ? Theme.urgent : Theme.fgDim
            border.width: 2; border.color: Theme.base
        }
    }

    Rectangle {
        anchors { right: parent.right; bottom: parent.bottom }
        width: credit.width + 12; height: 18
        color: Theme.alpha(Theme.base, 0.7)
        Txt { id: credit; anchors.centerIn: parent; text: "© OpenStreetMap contributors"; font.pixelSize: 10; color: Theme.fgDim }
    }
}
