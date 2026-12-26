import QtQuick

// Lista de pendientes: clic marca, ✕ borra, abajo se escribe
Item {
    id: view
    width: 340
    height: head.height + list.height + entry.height + 44

    Item {
        id: head
        x: 18; y: 14
        width: parent.width - 36; height: 26
        PixelIcon {
            anchors.verticalCenter: parent.verticalCenter
            color: Theme.accent
            rows: ["#######", "#.....#", "#.###.#", "#.....#", "#.###.#", "#.....#", "#######"]
        }
        Txt { x: 26; anchors.verticalCenter: parent.verticalCenter; text: "Pendientes"; font.bold: true; font.pixelSize: 14 }
        Txt {
            anchors { right: parent.right; verticalCenter: parent.verticalCenter }
            readonly property bool some: Notes.items.length > Notes.left
            text: clear.containsMouse && some ? "borrar hechos" : `${Notes.items.length - Notes.left}/${Notes.items.length}`
            color: clear.containsMouse && some ? Theme.accent : Theme.fgDim
            MouseArea {
                id: clear
                anchors.fill: parent
                anchors.margins: -6
                hoverEnabled: true
                enabled: parent.some
                cursorShape: Qt.PointingHandCursor
                onClicked: Notes.clearDone()
            }
        }
    }

    ListView {
        id: list
        x: 10
        anchors.top: head.bottom
        anchors.topMargin: 8
        width: parent.width - 20
        height: Math.max(30, Math.min(contentHeight, 330))
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        model: Notes.items.length
        onCountChanged: Qt.callLater(positionViewAtEnd)

        delegate: Rectangle {
            id: row
            required property int index
            readonly property var note: Notes.items[index] ?? { id: "", text: "", done: false }
            width: list.width
            height: label.implicitHeight + 14
            radius: 8
            color: over.hovered ? Theme.bgAlt : "transparent"
            HoverHandler { id: over }

            MouseArea {
                anchors.fill: parent
                cursorShape: Qt.PointingHandCursor
                onClicked: Notes.toggle(row.note.id)
            }
            // Casilla pixel
            Rectangle {
                x: 8; y: 8
                width: 16; height: 16
                color: "transparent"
                border.width: 2
                border.color: row.note.done ? Theme.fgDim : Theme.accent
                PixelIcon {
                    anchors.centerIn: parent
                    visible: row.note.done
                    color: "#69db7c"
                    rows: ["....#", "#..##", "####.", ".##.."]
                }
            }
            Txt {
                id: label
                x: 34; y: 7
                width: row.width - 62
                text: row.note.text
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                maximumLineCount: 3
                font.pixelSize: 13
                font.strikeout: row.note.done
                color: row.note.done ? Theme.fgDim : Theme.fg
            }
            Txt {
                anchors { right: parent.right; rightMargin: 8 }
                y: 7
                visible: over.hovered
                text: "✕"
                color: del.containsMouse ? Theme.urgent : Theme.fgDim
                MouseArea {
                    id: del
                    anchors.fill: parent
                    anchors.margins: -6
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: Notes.remove(row.note.id)
                }
            }
        }
        Txt {
            x: 8; y: 6
            visible: Notes.items.length === 0
            text: "Nada pendiente"
            color: Theme.fgDim
        }
    }

    Rectangle {
        id: entry
        x: 14
        anchors.bottom: parent.bottom
        anchors.bottomMargin: 14
        width: parent.width - 28; height: 32
        radius: 8
        color: Theme.bgAlt
        border.width: input.activeFocus ? 1 : 0
        border.color: Theme.accent
        TextInput {
            id: input
            anchors { fill: parent; leftMargin: 12; rightMargin: 12 }
            verticalAlignment: TextInput.AlignVCenter
            clip: true
            color: Theme.fg
            selectionColor: Theme.accent
            font.family: Theme.font
            font.pixelSize: 13
            onAccepted: { Notes.add(text); text = ""; }
            Keys.onEscapePressed: { text = ""; focus = false; }
            Txt {
                anchors.verticalCenter: parent.verticalCenter
                text: "+ Agregar (SUPER + T)"
                color: Theme.fgDim
                visible: input.text.length === 0
            }
        }
    }
}
