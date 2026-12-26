import QtQuick

// Selector de esquina para un widget del escritorio (Ajustes › Escritorio)
Flow {
    id: posRow
    property string key
    width: parent?.width ?? 0
    spacing: 8
    Repeater {
        model: [["tl", "Arriba izq."], ["tr", "Arriba der."], ["center", "Centro"], ["bl", "Abajo izq."], ["br", "Abajo der."]]
        Button {
            required property var modelData
            text: modelData[1]
            primary: Settings.opts[posRow.key] === modelData[0]
            onClicked: Settings.placeWidget(posRow.key, modelData[0])
        }
    }
}
