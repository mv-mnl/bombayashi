import QtQuick

// Barras por segmentos: verde = holgado, amarillo = cargado, rojo = al límite
Item {
    id: view
    width: 380
    height: col.height + 36

    readonly property var bars: [
        { name: "CPU", value: Stats.cpu, text: Stats.cpu + "%", warn: 60, crit: 85,
          icon: [".#.#.#.", "#######", ".#ooo#.", "##ooo##", ".#ooo#.", "#######", ".#.#.#."] },
        { name: "RAM", value: Stats.mem, text: Stats.memUsedGb.toFixed(1) + "G", warn: 65, crit: 85,
          icon: [".......", "#######", "#o#o#o#", "#o#o#o#", "#######", "#.#.#.#", "......."] },
        { name: "GPU", value: Stats.gpu, text: Stats.gpu + "%", warn: 60, crit: 90,
          icon: [".......", "#######", "#oo#oo#", "#oo#oo#", "#######", ".##.##.", "......."] },
        { name: "TEMP", value: Stats.temp, text: Stats.temp + "°", warn: 70, crit: 85,
          icon: ["...#...", "..##...", ".###.#.", ".#o###.", "##oo##.", "#oooo#.", ".####.."] },
        { name: "DISCO", value: Stats.disk, text: Stats.disk + "%", warn: 75, crit: 90,
          icon: ["######.", "#.oo.##", "#.oo.##", "#######", "#ooooo#", "#ooooo#", "#######"] },
    ].filter(b => b.value >= 0)      // sin GPU o sensor: no se muestra

    Column {
        id: col
        x: 18; y: 18
        width: parent.width - 36
        spacing: 12

        Repeater {
            model: view.bars.length
            Item {
                id: row
                required property int index
                readonly property var bar: view.bars[index] ?? { name: "", value: 0, text: "", warn: 1, crit: 1, icon: [] }
                readonly property color tone: bar.value >= bar.crit ? "#ff6b6b" : bar.value >= bar.warn ? "#ffd43b" : "#69db7c"
                width: col.width
                height: 20

                PixelIcon {
                    rows: view.bars[row.index]?.icon ?? []
                    color: row.tone
                    anchors.verticalCenter: parent.verticalCenter
                }
                Txt { x: 26; anchors.verticalCenter: parent.verticalCenter; text: row.bar.name; font.bold: true }

                // Marco de la barra, con las esquinas recortadas
                Item {
                    id: gauge
                    readonly property int cells: 20
                    x: 76
                    width: cells * 10 + 10; height: 20
                    Rectangle { x: 2; width: parent.width - 4; height: parent.height; color: Theme.track }
                    Rectangle { y: 2; width: parent.width; height: parent.height - 4; color: Theme.track }
                    Rectangle { x: 2; y: 2; width: parent.width - 4; height: parent.height - 4; color: Theme.base }
                    Repeater {
                        model: gauge.cells
                        Rectangle {
                            required property int index
                            readonly property bool on: index < Math.ceil(Math.min(100, row.bar.value) / 100 * gauge.cells)
                            x: 6 + index * 10; y: 4
                            width: 8; height: 12
                            color: on ? row.tone : Theme.bgAlt
                            Rectangle { width: 8; height: 4; color: Qt.lighter(row.tone, 1.35); visible: parent.on }
                        }
                    }
                }
                Txt {
                    anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                    text: row.bar.text
                    color: row.bar.value >= row.bar.crit ? row.tone : Theme.fg
                    font.bold: true
                }
            }
        }
    }
}
