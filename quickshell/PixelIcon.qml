import QtQuick

// Icono pixel: filas de texto, "." = vacío, "#" = color, "o" = brillo
Item {
    id: ico
    property var rows: []
    property color color: "white"
    property int px: 2
    width: (rows[0]?.length ?? 0) * px
    height: rows.length * px
    Repeater {
        model: ico.rows.join("").length
        Rectangle {
            required property int index
            readonly property int w: ico.rows[0].length
            readonly property string c: ico.rows[Math.floor(index / w)][index % w]
            visible: c !== "."
            x: (index % w) * ico.px
            y: Math.floor(index / w) * ico.px
            width: ico.px; height: ico.px
            color: c === "o" ? Qt.lighter(ico.color, 1.5) : ico.color
        }
    }
}
