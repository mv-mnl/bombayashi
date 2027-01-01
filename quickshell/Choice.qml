import QtQuick

// Opción pequeña seleccionable, con un punto de color opcional
Rectangle {
    id: choice
    property string text
    property bool checked: false
    property color dot: "transparent"
    property int maxWidth: 160
    signal clicked

    readonly property bool hasDot: dot.a > 0
    implicitWidth: Math.min(maxWidth, label.implicitWidth + (hasDot ? 34 : 20))
    height: 26
    radius: 13
    color: checked ? Theme.alpha(Theme.accent, 0.18) : area.containsMouse ? Theme.track : Theme.bgAlt
    border.width: checked ? 1 : 0
    border.color: Theme.alpha(Theme.accent, 0.6)
    Behavior on color { enabled: Settings.opts.animations; ColorAnimation { duration: 150 } }

    Rectangle {
        visible: choice.hasDot
        x: 10
        anchors.verticalCenter: parent.verticalCenter
        width: 8; height: 8; radius: 4
        color: choice.checked ? choice.dot : "transparent"
        border.width: 2
        border.color: choice.dot
    }
    Txt {
        id: label
        x: choice.hasDot ? 24 : 10
        width: choice.width - x - 10
        anchors.verticalCenter: parent.verticalCenter
        text: choice.text
        textFormat: Text.PlainText
        font.pixelSize: 11
        color: choice.checked ? Theme.fg : Theme.fgDim
    }
    MouseArea {
        id: area
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onClicked: choice.clicked()
    }
}
