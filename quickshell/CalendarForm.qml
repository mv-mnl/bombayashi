import QtQuick

// Crear o editar un evento. event = null crea uno en el día elegido.
Item {
    id: form
    property var event: null
    signal closed

    readonly property bool recurring: !!event?.rrule
    property string calendarId: ""
    property bool allDay: false
    property string repeat: ""           // FREQ de la API; "" = no se repite
    property string scope: "this"        // en series: this · following · all
    property string error: ""
    property bool saving: false
    property bool confirmDelete: false
    property bool discard: false         // aceptó perder cambios sueltos de la serie
    property date start                  // inicio actual, para conservar la duración

    onScopeChanged: { discard = false; confirmDelete = false; error = ""; }

    // --- Texto <-> fecha ---------------------------------------------------------
    function showDate(d) { return Calendar.key(d).split("-").reverse().join("/") }
    function showTime(d) { return Calendar.time(d) }
    function parseDate(t) {      // 5/1, 5/1/27, 05/01/2027
        const m = /^(\d{1,2})[\/.-](\d{1,2})(?:[\/.-](\d{2}|\d{4}))?$/.exec(t.trim());
        if (!m) return null;
        const y = !m[3] ? start.getFullYear() : m[3].length === 2 ? 2000 + +m[3] : +m[3];
        const d = new Date(y, +m[2] - 1, +m[1]);
        return d.getMonth() === +m[2] - 1 && d.getDate() === +m[1] ? d : null;
    }
    function parseTime(t) {      // 9, 930, 9:30, 21:30
        const m = /^(\d{1,2})(?:[:.h]?(\d{2}))?$/.exec(t.trim());
        return m && +m[1] < 24 && +(m[2] ?? 0) < 60 ? [+m[1], +(m[2] ?? 0)] : null;
    }
    function at(dateField, timeField) {
        const d = parseDate(dateField.text), t = allDay ? [0, 0] : parseTime(timeField.text);
        return d && t ? new Date(d.getFullYear(), d.getMonth(), d.getDate(), t[0], t[1]) : null;
    }
    function put(from, to) {
        start = from;
        startDate.text = showDate(from); startTime.text = showTime(from);
        endDate.text = showDate(to); endTime.text = showTime(to);
    }
    // Al mover el inicio, el final se mueve igual
    function startMoved() {
        const from = at(startDate, startTime), to = at(endDate, endTime);
        if (!from) return;
        if (to) put(from, new Date(to.getTime() + from.getTime() - start.getTime()));
        else start = from;
    }
    // Desde la cuadrícula del mes
    function setDay(day) { startDate.text = showDate(Calendar.fromKey(day)); startMoved(); }

    Component.onCompleted: {
        if (event) {
            title.text = event.title;
            place.text = event.location;
            notes.text = event.description;
            calendarId = event.calendarId;
            allDay = event.allDay;
            if (event.allDay) {
                put(Calendar.fromKey(event.startDate), Calendar.addDays(Calendar.fromKey(event.endDate), -1));
                startTime.text = "09:00"; endTime.text = "10:00";
            } else put(new Date(event.startsAt), new Date(event.endsAt));
        } else {
            calendarId = (Calendar.calendars.find(c => c.isVisible) ?? Calendar.calendars[0])?.id ?? "";
            // Hoy: la próxima hora en punto. Otro día: las 9.
            const d = Calendar.fromKey(Calendar.selected), now = new Date();
            const soon = Calendar.key(now) === Calendar.selected && now.getHours() < 23;
            d.setHours(soon ? now.getHours() + 1 : 9);
            const to = new Date(d);
            to.setHours(to.getHours() + 1);
            put(d, to);
        }
        Qt.callLater(() => title.input.forceActiveFocus());
    }

    // --- Guardar -----------------------------------------------------------------
    function timing() {
        const from = at(startDate, startTime), to = at(endDate, endTime);
        if (!from || !to) { error = "Revisa las fechas: dd/mm/aaaa y hh:mm."; return null; }
        if (allDay ? to < from : to <= from) { error = "El fin debe ser posterior al inicio."; return null; }
        return allDay ? { allDay: true, startDate: Calendar.key(from), endDate: Calendar.key(Calendar.addDays(to, 1)) }
                      : { allDay: false, startsAt: from.toISOString(), endsAt: to.toISOString() };
    }
    function sameTiming(t) {
        if (t.allDay !== event.allDay) return false;
        return t.allDay ? t.startDate === event.startDate && t.endDate === event.endDate
                        : Date.parse(t.startsAt) === Date.parse(event.startsAt) && Date.parse(t.endsAt) === Date.parse(event.endsAt);
    }
    function finish(ok, err) {
        saving = false;
        if (ok) { closed(); return; }
        error = err.message;
        if (err.code === "EXCEPTIONS_WOULD_BE_LOST") discard = true;
    }
    function save() {
        if (saving) return;
        error = "";
        confirmDelete = false;
        const name = title.text.trim();
        if (!name) { error = "Ponle un título."; title.input.forceActiveFocus(); return; }
        const t = timing();
        if (!t) return;
        const text = { title: name, calendarId, location: place.text.trim(), description: notes.text.trim() };

        if (!event) {
            saving = true;
            Calendar.selected = Calendar.key(start);
            Calendar.create(Object.assign(text, t, repeat ? { rrule: "FREQ=" + repeat } : {}), finish);
            return;
        }
        // Solo lo que cambió: en una serie cada valor enviado se aplica a todo el alcance
        const changes = {};
        for (const k in text) if (text[k] !== event[k].trim()) changes[k] = text[k];
        if (!sameTiming(t)) Object.assign(changes, t);
        if (repeat) changes.rrule = "FREQ=" + repeat;
        if (Object.keys(changes).length === 0) { closed(); return; }
        saving = true;
        Calendar.update(event, changes, scope, discard, finish);
    }
    function remove() {
        if (saving) return;
        if (!confirmDelete) { confirmDelete = true; return; }
        saving = true;
        Calendar.remove(event, scope, finish);
    }

    component Caption: Txt { color: Theme.fgDim; font.pixelSize: 11 }

    Flickable {
        id: scroll
        anchors { left: parent.left; right: parent.right; top: parent.top; bottom: footer.top; bottomMargin: 8 }
        contentHeight: col.implicitHeight
        clip: true
        boundsBehavior: Flickable.StopAtBounds

        Column {
            id: col
            width: scroll.width
            spacing: 9

            Field { id: title; width: parent.width; placeholder: "Título"; input.maximumLength: 200; onAccepted: form.save() }

            Flow {
                width: parent.width
                spacing: 6
                Repeater {
                    model: Calendar.calendars
                    Choice {
                        required property var modelData
                        text: modelData.name
                        dot: modelData.color
                        checked: form.calendarId === modelData.id
                        onClicked: form.calendarId = modelData.id
                    }
                }
            }

            Toggle { height: 30; label: "Todo el día"; checked: form.allDay; onToggled: form.allDay = !form.allDay }

            Row {
                width: parent.width
                spacing: 8
                Caption { width: 48; height: 34; text: "Empieza" }
                Field { id: startDate; width: 118; invalid: !form.parseDate(text); onEdited: form.startMoved(); onAccepted: form.save() }
                Field { id: startTime; width: 72; visible: !form.allDay; invalid: !form.parseTime(text); onEdited: form.startMoved(); onAccepted: form.save() }
            }
            Row {
                width: parent.width
                spacing: 8
                Caption { width: 48; height: 34; text: "Termina" }
                Field { id: endDate; width: 118; invalid: !form.parseDate(text); onAccepted: form.save() }
                Field { id: endTime; width: 72; visible: !form.allDay; invalid: !form.parseTime(text); onAccepted: form.save() }
            }

            Flow {
                width: parent.width
                spacing: 6
                visible: !form.recurring
                Repeater {
                    model: [["No se repite", ""], ["Día", "DAILY"], ["Semana", "WEEKLY"], ["Mes", "MONTHLY"], ["Año", "YEARLY"]]
                    Choice {
                        required property var modelData
                        text: modelData[0]
                        checked: form.repeat === modelData[1]
                        onClicked: form.repeat = modelData[1]
                    }
                }
            }
            Column {
                width: parent.width
                spacing: 6
                visible: form.recurring
                Caption { text: "󰑖  Se repite. Aplicar cambios a:" }
                Flow {
                    width: parent.width
                    spacing: 6
                    Repeater {
                        model: [["Solo este", "this"], ["Este y siguientes", "following"], ["Todos", "all"]]
                        Choice {
                            required property var modelData
                            text: modelData[0]
                            checked: form.scope === modelData[1]
                            onClicked: form.scope = modelData[1]
                        }
                    }
                }
            }

            Field { id: place; width: parent.width; placeholder: "Lugar"; input.maximumLength: 500; onAccepted: form.save() }

            Rectangle {
                width: parent.width
                height: Math.max(64, notes.implicitHeight + 18)
                radius: 12
                color: Theme.bgAlt
                border.width: notes.activeFocus ? 1 : 0
                border.color: Theme.accent
                TextEdit {
                    id: notes
                    anchors { fill: parent; margins: 9; leftMargin: 12; rightMargin: 12 }
                    wrapMode: TextEdit.Wrap
                    textFormat: TextEdit.PlainText
                    selectByMouse: true
                    activeFocusOnTab: true
                    color: Theme.fg
                    selectionColor: Theme.accent
                    selectedTextColor: Theme.base
                    font.family: Theme.font
                    font.pixelSize: 12
                    KeyNavigation.priority: KeyNavigation.BeforeItem
                    KeyNavigation.tab: title.input
                    KeyNavigation.backtab: place.input
                    Txt { text: "Notas"; color: Theme.fgDim; visible: notes.text.length === 0 }
                }
            }
        }
    }

    Column {
        id: footer
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
        spacing: 8
        Txt {
            width: parent.width
            visible: text.length > 0
            text: form.error
            color: Theme.urgent
            font.pixelSize: 11
            wrapMode: Text.Wrap
            maximumLineCount: 3
        }
        Item {
            width: parent.width
            height: 36
            Button {
                visible: form.event !== null
                text: form.confirmDelete ? "¿Seguro?" : "󰩹  Borrar"
                onClicked: form.remove()
            }
            Row {
                anchors.right: parent.right
                spacing: 8
                Button { text: "Cancelar"; onClicked: form.closed() }
                Button {
                    primary: true
                    text: form.saving ? "…" : form.discard ? "Guardar igual" : "Guardar"
                    onClicked: form.save()
                }
            }
        }
    }
}
