import QtQuick

// Campo de texto redondeado. Tab pasa al siguiente.
Rectangle {
    id: field
    property alias text: input.text
    property alias input: input
    property string placeholder
    property bool password: false
    property bool invalid: false
    signal accepted
    signal edited          // el usuario terminó de editar

    implicitWidth: 100
    height: 34
    radius: 12
    color: Theme.bgAlt
    border.width: input.activeFocus || invalid ? 1 : 0
    border.color: invalid ? Theme.urgent : Theme.accent

    TextInput {
        id: input
        anchors { fill: parent; leftMargin: 12; rightMargin: 12 }
        verticalAlignment: TextInput.AlignVCenter
        clip: true
        activeFocusOnTab: true
        selectByMouse: true
        echoMode: field.password ? TextInput.Password : TextInput.Normal
        color: Theme.fg
        selectionColor: Theme.accent
        selectedTextColor: Theme.base
        font.family: Theme.font
        font.pixelSize: 12
        onActiveFocusChanged: if (activeFocus) selectAll(); else deselect()
        onEditingFinished: field.edited()
        onAccepted: field.accepted()
        Txt {
            anchors.fill: parent
            text: field.placeholder
            color: Theme.fgDim
            visible: input.text.length === 0
        }
    }
}
