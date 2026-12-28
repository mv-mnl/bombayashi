pragma Singleton
import Quickshell
import Quickshell.Io
import QtQuick

// ==============================================================================
// CALENDARIO: datos de la API (github.com/mv-mnl/calendario)
// La conexión, el token y las direcciones (Tailscale / casa) están en
// scripts/calendar.sh. Aquí solo viven el mes visible y sus eventos.
// ==============================================================================
Singleton {
    id: root

    property string selected: key(new Date())      // día elegido, "yyyy-MM-dd"
    property date month: firstOfMonth(new Date())  // primer día del mes visible
    readonly property date gridStart: {            // lunes de la primera fila
        const d = new Date(month);
        return addDays(d, -((d.getDay() + 6) % 7));
    }

    property var calendars: []       // [{ id, name, color, isVisible }]
    property var events: []          // ocurrencias de las 6 semanas visibles
    property bool needLogin: false
    property bool loaded: false
    property int pending: 0
    readonly property bool busy: pending > 0
    property string error: ""
    property string base: ""         // dirección que respondió

    // Eventos por día, de los calendarios visibles: { "yyyy-MM-dd": [evento] }
    readonly property var byDay: {
        const shown = {};
        for (const c of calendars) if (c.isVisible) shown[c.id] = true;
        const map = {}, first = key(gridStart), end = key(addDays(gridStart, 42));
        for (const e of events) {
            if (!shown[e.calendarId]) continue;
            let day = startDay(e);
            const last = lastDay(e);
            if (day < first) day = first;
            for (; day <= last && day < end; day = key(addDays(fromKey(day), 1)))
                (map[day] = map[day] ?? []).push(e);
        }
        for (const d in map) map[d].sort((a, b) => (b.allDay - a.allDay)
            || (a.allDay ? 0 : Date.parse(a.startsAt) - Date.parse(b.startsAt))
            || a.title.localeCompare(b.title));
        return map;
    }

    // --- Fechas ----------------------------------------------------------------
    // Sin Qt.formatDate: si la hora cae en medianoche UTC (las 18:00 aquí) da el día siguiente
    function pad(n) { return String(n).padStart(2, "0") }
    function key(d) { return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}` }
    function time(d) { return `${pad(d.getHours())}:${pad(d.getMinutes())}` }
    function fromKey(k) { const p = k.split("-"); return new Date(+p[0], +p[1] - 1, +p[2]) }
    function addDays(d, n) { return new Date(d.getFullYear(), d.getMonth(), d.getDate() + n) }
    function firstOfMonth(d) { return new Date(d.getFullYear(), d.getMonth(), 1) }
    function startDay(e) { return e.allDay ? e.startDate : key(new Date(e.startsAt)) }
    // Último día que ocupa: el final de la API es exclusivo
    function lastDay(e) {
        return e.allDay ? key(addDays(fromKey(e.endDate), -1)) : key(new Date(Date.parse(e.endsAt) - 1));
    }
    function colorOf(e) { return calendars.find(c => c.id === e.calendarId)?.color ?? Theme.accent }

    function select(day) {
        selected = day;
        const m = firstOfMonth(fromKey(day));
        if (key(m) !== key(month)) { month = m; load(); }
    }
    function move(days) { select(key(addDays(fromKey(selected), days))) }
    function moveMonth(n) {
        const d = fromKey(selected);
        const last = new Date(d.getFullYear(), d.getMonth() + n + 1, 0).getDate();
        select(key(new Date(d.getFullYear(), d.getMonth() + n, Math.min(d.getDate(), last))));
    }
    function today() { select(key(new Date())) }

    // --- API -------------------------------------------------------------------
    // done(ok, datos, error) con error = { code, message }
    function request(method, path, body, done) {
        pending++;
        const p = proc.createObject(root, { done });
        p.payload = body ? JSON.stringify(body) : "";
        p.command = [Quickshell.shellPath("scripts/calendar.sh"), method].concat(path ? [path] : []);
        p.running = true;
    }

    Component {
        id: proc
        Process {
            id: p
            property string payload
            property var done
            stdinEnabled: true
            onStarted: { write(payload); stdinEnabled = false; }
            stdout: StdioCollector { id: out }
            onExited: {
                root.pending--;
                const lines = out.text.trim().split("\n");
                const status = lines.pop().split(" ");
                const code = Number(status[0]) || 0;
                let data = null;
                try { data = JSON.parse(lines.join("\n")); } catch (e) {}
                const ok = code >= 200 && code < 300;
                if (code) root.base = status[1] ?? "";
                const err = ok ? null : code === 0
                    ? { code: "OFFLINE", message: "Sin conexión con el calendario. ¿Está encendido el servidor o Tailscale?" }
                    : { code: data?.error?.code ?? "HTTP", message: data?.error?.details?.[0]?.message || data?.error?.message || `El servidor respondió ${code}` };
                if (code === 401) { root.needLogin = true; root.events = []; root.calendars = []; root.loaded = false; }
                p.done?.(ok, data, err);
                p.destroy();
            }
        }
    }

    property int _load: 0
    function load() {
        const id = ++_load;
        const q = `from=${gridStart.toISOString()}&to=${addDays(gridStart, 42).toISOString()}`;
        const finish = (ok, err, apply) => {
            if (id !== _load) return;      // ya se pidió otro mes
            if (ok) { error = ""; needLogin = false; apply(); }
            else error = needLogin ? "" : err.message;
        };
        request("GET", "/calendars", null, (ok, d, err) => finish(ok, err, () => calendars = d.calendars));
        request("GET", `/events?${q}`, null, (ok, d, err) => finish(ok, err, () => { events = d.events; loaded = true; }));
    }

    function login(email, password, done) {
        request("login", "", { email, password }, (ok, d, err) => {
            if (ok) { needLogin = false; error = ""; load(); }
            done(ok, err);
        });
    }
    function logout() {
        request("logout", "", null, () => { _load++; needLogin = true; error = ""; events = []; calendars = []; loaded = false; });
    }

    function toggleCalendar(c) {
        const set = v => calendars = calendars.map(x => x.id === c.id ? Object.assign({}, x, { isVisible: v }) : x);
        set(!c.isVisible);
        request("PATCH", `/calendars/${c.id}`, { isVisible: !c.isVisible }, (ok, d, err) => {
            if (!ok) { set(c.isVisible); error = err.message; }
        });
    }

    function _query(event, scope, discard) {
        const q = [];
        if (event.rrule && scope) q.push(`scope=${scope}`, `occurrenceStart=${encodeURIComponent(event.occurrenceStart)}`);
        if (discard) q.push("discardExceptions=true");
        return q.length ? "?" + q.join("&") : "";
    }
    function create(input, done) {
        request("POST", "/events", input, (ok, d, err) => { if (ok) load(); done(ok, err); });
    }
    function update(event, changes, scope, discard, done) {
        request("PATCH", `/events/${event.id}${_query(event, scope, discard)}`, changes, (ok, d, err) => { if (ok) load(); done(ok, err); });
    }
    function remove(event, scope, done) {
        request("DELETE", `/events/${event.id}${_query(event, scope, false)}`, null, (ok, d, err) => { if (ok) load(); done(ok, err); });
    }
}
