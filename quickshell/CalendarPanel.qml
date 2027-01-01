import Quickshell
import QtQuick

// Panel del calendario (SUPER + D): mes a la izquierda, día o formulario a la derecha.
// Teclas: flechas = día · Re Pág / Av Pág = mes · Inicio = hoy · N = nuevo evento
Item {
    id: root

    property bool editing: false
    property var editEvent: null

    function edit(event) { editEvent = event; editing = true; }
    function closeForm() { editing = false; editEvent = null; root.forceActiveFocus(); }
    function pick(day) {
        Calendar.select(day);
        if (editing) formLoader.item?.setDay(day);
    }

    SystemClock { id: clock; precision: SystemClock.Minutes }
    readonly property string today: Calendar.key(clock.date)

    Component.onCompleted: {
        Calendar.today();
        Calendar.load();
        // La isla toma el foco al abrirse: pedirlo después
        Qt.callLater(() => { if (!Calendar.needLogin) root.forceActiveFocus(); });
    }
    Timer { interval: 300000; running: !Calendar.needLogin; repeat: true; onTriggered: Calendar.load() }

    Keys.onPressed: e => {
        if (e.key === Qt.Key_Escape && editing) { closeForm(); e.accepted = true; return; }
        if (editing || Calendar.needLogin || (e.modifiers & (Qt.ControlModifier | Qt.AltModifier))) return;
        const moves = { [Qt.Key_Left]: -1, [Qt.Key_Right]: 1, [Qt.Key_Up]: -7, [Qt.Key_Down]: 7 };
        if (moves[e.key]) Calendar.move(moves[e.key]);
        else if (e.key === Qt.Key_PageUp) Calendar.moveMonth(-1);
        else if (e.key === Qt.Key_PageDown) Calendar.moveMonth(1);
        else if (e.key === Qt.Key_Home) Calendar.today();
        else if (e.key === Qt.Key_N && Calendar.calendars.length > 0) edit(null);
        else return;
        e.accepted = true;
    }

    component IconButton: Rectangle {
        id: ib
        property string icon
        signal clicked
        width: 34; height: 34; radius: 17
        color: iba.containsMouse ? Theme.track : Theme.bgAlt
        Txt { anchors.centerIn: parent; text: ib.icon; font.pixelSize: 15 }
        MouseArea { id: iba; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: ib.clicked() }
    }

    PanelHeader {
        id: head
        icon: "󰃭"
        title: {
            const t = Calendar.month.toLocaleString(Qt.locale("es_ES"), "MMMM yyyy");
            return t.charAt(0).toUpperCase() + t.slice(1);
        }
        active: !Calendar.needLogin && !Calendar.error
        subtitle: Calendar.needLogin ? "Inicia sesión para ver tus eventos"
            : Calendar.busy ? "Actualizando…"
            : Calendar.error ? "Sin actualizar"
            : /\/\/100\./.test(Calendar.base) ? "Conectado por Tailscale" : "Conectado en casa"

        IconButton { visible: !Calendar.needLogin; icon: "󰅁"; onClicked: Calendar.moveMonth(-1) }
        Button { visible: !Calendar.needLogin; height: 34; text: "Hoy"; onClicked: Calendar.today() }
        IconButton { visible: !Calendar.needLogin; icon: "󰅂"; onClicked: Calendar.moveMonth(1) }
        IconButton {
            visible: Calendar.base !== ""
            icon: "󰖟"
            onClicked: { Panels.close(); Quickshell.execDetached(["xdg-open", Calendar.base]); }
        }
        IconButton { visible: !Calendar.needLogin; icon: "󰍃"; onClicked: { root.closeForm(); Calendar.logout(); } }
    }

    // --- Inicio de sesión ----------------------------------------------------------
    Loader {
        anchors { top: head.bottom; topMargin: 60; horizontalCenter: parent.horizontalCenter }
        active: Calendar.needLogin
        sourceComponent: Column {
            id: loginForm
            width: 320
            spacing: 12
            property string error: ""
            property bool sending: false
            function send() {
                if (sending) return;
                if (!email.text.trim() || !pass.text) { error = "Escribe tu correo y contraseña."; return; }
                sending = true;
                error = "";
                Calendar.login(email.text.trim(), pass.text, (ok, err) => {
                    // Si entró, este formulario ya se está destruyendo
                    if (ok) { root.forceActiveFocus(); return; }
                    sending = false;
                    error = err.message;
                });
            }
            Component.onCompleted: Qt.callLater(() => email.input.forceActiveFocus())

            Field { id: email; width: parent.width; height: 38; placeholder: "Correo"; onAccepted: pass.input.forceActiveFocus() }
            Field { id: pass; width: parent.width; height: 38; placeholder: "Contraseña"; password: true; onAccepted: loginForm.send() }
            Button { width: parent.width; primary: true; text: loginForm.sending ? "Entrando…" : "Entrar"; onClicked: loginForm.send() }
            Txt {
                width: parent.width
                text: loginForm.error || "La misma cuenta que usas en la web."
                color: loginForm.error ? Theme.urgent : Theme.fgDim
                font.pixelSize: 11
                wrapMode: Text.Wrap
                horizontalAlignment: Text.AlignHCenter
            }
        }
    }

    // --- Mes -----------------------------------------------------------------------
    Column {
        id: monthView
        visible: !Calendar.needLogin
        anchors { top: head.bottom; topMargin: 12; left: parent.left; bottom: parent.bottom }
        width: 370
        spacing: 6

        Row {
            Repeater {
                model: ["L", "M", "X", "J", "V", "S", "D"]
                Txt {
                    required property string modelData
                    width: monthView.width / 7
                    height: 18
                    horizontalAlignment: Text.AlignHCenter
                    text: modelData
                    color: Theme.fgDim
                    font.pixelSize: 11
                }
            }
        }

        Grid {
            id: grid
            columns: 7
            readonly property real cellHeight: (monthView.height - 18 - legend.height - 12) / 6
            WheelHandler {
                property real turned: 0
                onWheel: w => {
                    turned += w.angleDelta.y;
                    if (Math.abs(turned) < 120) return;
                    Calendar.moveMonth(turned > 0 ? -1 : 1);
                    turned = 0;
                }
            }

            Repeater {
                model: 42
                Item {
                    id: cell
                    required property int index
                    readonly property date day: Calendar.addDays(Calendar.gridStart, index)
                    readonly property string dayKey: Calendar.key(day)
                    readonly property bool inMonth: day.getMonth() === Calendar.month.getMonth()
                    readonly property bool isToday: dayKey === root.today
                    readonly property bool isSelected: dayKey === Calendar.selected
                    readonly property var events: Calendar.byDay[dayKey] ?? []
                    width: monthView.width / 7
                    height: grid.cellHeight

                    Rectangle {
                        anchors { fill: parent; margins: 2 }
                        radius: 14
                        color: cell.isSelected ? Theme.alpha(Theme.accent, 0.16) : cellArea.containsMouse ? Theme.bgAlt : "transparent"
                        border.width: cell.isSelected ? 1 : 0
                        border.color: Theme.alpha(Theme.accent, 0.5)
                        Behavior on color { enabled: Settings.opts.animations; ColorAnimation { duration: 120 } }

                        Rectangle {
                            id: num
                            anchors.horizontalCenter: parent.horizontalCenter
                            y: 6
                            width: 26; height: 26; radius: 13
                            color: cell.isToday ? Theme.accent : "transparent"
                            Txt {
                                anchors.centerIn: parent
                                text: cell.day.getDate()
                                font.pixelSize: 13
                                font.bold: cell.isToday || cell.isSelected
                                color: cell.isToday ? Theme.base : Theme.fg
                                opacity: cell.inMonth || cell.isToday ? 1 : 0.35
                            }
                        }
                        // Un punto por evento, hasta 4
                        Row {
                            anchors { horizontalCenter: parent.horizontalCenter; top: num.bottom; topMargin: 5 }
                            spacing: 3
                            opacity: cell.inMonth ? 1 : 0.4
                            Repeater {
                                model: cell.events.slice(0, 4)
                                Rectangle {
                                    required property var modelData
                                    width: 6; height: 6; radius: 3
                                    color: Calendar.colorOf(modelData)
                                }
                            }
                        }
                    }
                    MouseArea {
                        id: cellArea
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: root.pick(cell.dayKey)
                        onDoubleClicked: if (!root.editing && Calendar.calendars.length > 0) root.edit(null)
                    }
                }
            }
        }

        // Calendarios: clic muestra u oculta (también en la web)
        Flickable {
            id: legend
            width: parent.width
            height: 26
            contentWidth: legendRow.width
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            Row {
                id: legendRow
                spacing: 6
                Repeater {
                    model: Calendar.calendars
                    Choice {
                        required property var modelData
                        text: modelData.name
                        dot: modelData.color
                        checked: modelData.isVisible
                        onClicked: Calendar.toggleCalendar(modelData)
                    }
                }
            }
        }
    }

    // --- Día elegido -----------------------------------------------------------------
    Item {
        id: side
        visible: !Calendar.needLogin
        anchors { top: head.bottom; topMargin: 12; left: monthView.right; leftMargin: 20; right: parent.right; bottom: parent.bottom }

        Loader {
            id: formLoader
            anchors.fill: parent
            active: root.editing && !Calendar.needLogin
            sourceComponent: CalendarForm { event: root.editEvent; onClosed: root.closeForm() }
        }

        Item {
            anchors.fill: parent
            visible: !root.editing

            Txt {
                id: dayTitle
                height: 34
                anchors { left: parent.left; right: add.left; rightMargin: 8 }
                text: {
                    const t = Calendar.fromKey(Calendar.selected).toLocaleString(Qt.locale("es_ES"), "dddd d 'de' MMMM");
                    return t.charAt(0).toUpperCase() + t.slice(1);
                }
                font.pixelSize: 14
                font.bold: true
            }
            Button {
                id: add
                anchors.right: parent.right
                height: 34
                visible: Calendar.calendars.length > 0
                primary: true
                text: "+ Evento"
                onClicked: root.edit(null)
            }

            Txt {
                id: problem
                anchors { top: dayTitle.bottom; topMargin: 8; left: parent.left; right: parent.right }
                visible: Calendar.error !== ""
                text: Calendar.error
                color: Theme.urgent
                font.pixelSize: 11
                wrapMode: Text.Wrap
            }

            ListView {
                id: list
                anchors { top: problem.visible ? problem.bottom : dayTitle.bottom; topMargin: 10; left: parent.left; right: parent.right; bottom: parent.bottom }
                clip: true
                spacing: 6
                boundsBehavior: Flickable.StopAtBounds
                model: Calendar.byDay[Calendar.selected] ?? []

                delegate: Rectangle {
                    id: card
                    required property var modelData
                    width: list.width
                    height: info.implicitHeight + 20
                    radius: 14
                    color: cardArea.containsMouse ? Theme.track : Theme.bgAlt
                    Behavior on color { enabled: Settings.opts.animations; ColorAnimation { duration: 120 } }

                    // Hora vista desde este día: un evento largo empieza o termina en otro
                    readonly property string when: {
                        const e = modelData, day = Calendar.selected;
                        if (e.allDay) return "Todo el día";
                        const from = Calendar.time(new Date(e.startsAt)), to = Calendar.time(new Date(e.endsAt));
                        const first = Calendar.startDay(e) === day, last = Calendar.lastDay(e) === day;
                        return first && last ? `${from} – ${to}` : first ? `Desde ${from}` : last ? `Hasta ${to}` : "Todo el día";
                    }

                    Rectangle {
                        x: 10
                        anchors.verticalCenter: parent.verticalCenter
                        width: 4; height: parent.height - 20; radius: 2
                        color: Calendar.colorOf(card.modelData)
                    }
                    Column {
                        id: info
                        x: 24; y: 10
                        width: parent.width - 36
                        spacing: 2
                        Txt { width: parent.width; text: card.modelData.title; textFormat: Text.PlainText; font.bold: true; font.pixelSize: 13 }
                        Txt {
                            width: parent.width
                            text: card.when + (card.modelData.rrule ? "  󰑖" : "")
                            color: Theme.fgDim
                            font.pixelSize: 11
                        }
                        Txt {
                            width: parent.width
                            visible: card.modelData.location !== ""
                            text: "󰍎 " + card.modelData.location
                            textFormat: Text.PlainText
                            color: Theme.fgDim
                            font.pixelSize: 11
                        }
                        Txt {
                            width: parent.width
                            visible: card.modelData.description !== ""
                            text: card.modelData.description
                            textFormat: Text.PlainText
                            color: Theme.fgDim
                            font.pixelSize: 11
                            wrapMode: Text.Wrap
                            maximumLineCount: 3
                        }
                    }
                    MouseArea {
                        id: cardArea
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: root.edit(card.modelData)
                    }
                }

                Txt {
                    width: parent.width
                    visible: list.count === 0 && Calendar.loaded
                    topPadding: 60
                    horizontalAlignment: Text.AlignHCenter
                    text: Calendar.calendars.length > 0 ? "Nada este día" : "No tienes calendarios.\nCrea uno en la web (󰖟)."
                    color: Theme.fgDim
                }
            }
        }
    }
}
