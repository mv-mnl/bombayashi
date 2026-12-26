pragma Singleton
import Quickshell
import Quickshell.Io
import QtQuick

// Clima, hora solar y ubicación para la escena pixel art del escritorio.
// Datos: open-meteo.com. Ubicación: la ciudad fija de Ajustes o, si está vacía,
// automática: lugares recordados por wifi -> BeaconDB -> IP (scripts/weather.sh).
Singleton {
    id: root

    property bool ready: false
    property bool stale: false
    property string error: ""
    property bool approx: false     // ubicación por IP: puede ser otra ciudad

    property string city: ""
    property real lat: 13.7
    property real lon: -88.9
    property bool mapOpen: false    // mapa para marcar el punto (SUPER + U)
    property int offset: -new Date().getTimezoneOffset() * 60
    property real realTemp: 22
    property real realFeels: 22
    property int realCode: 0
    property bool isDay: true
    property int wind: 8
    property int riseMin: 360
    property int setMin: 1080
    property real realMinute: 720

    // Modo prueba (qs ipc call weather demo ...): sustituye clima, hora y temperatura
    property var demo: null
    readonly property int code: demo ? demo.code : realCode
    readonly property real temp: demo ? demo.temp : realTemp
    readonly property real feels: demo ? demo.temp : realFeels
    readonly property real minute: demo ? demo.hour * 60 : realMinute
    readonly property real latitude: demo && demo.lat !== undefined ? demo.lat : lat

    // clear · partly · cloudy · fog · drizzle · rain · snow · storm
    readonly property string kind: {
        const c = code;
        if (c <= 1) return "clear";
        if (c === 2) return "partly";
        if (c === 3) return "cloudy";
        if (c <= 48) return "fog";
        if (c <= 57) return "drizzle";
        if (c <= 67 || (c >= 80 && c <= 82)) return "rain";
        if (c <= 77 || c === 85 || c === 86) return "snow";
        return "storm";
    }
    readonly property string label: ({
        clear: "Despejado", partly: "Algo nublado", cloudy: "Nublado", fog: "Niebla",
        drizzle: "Llovizna", rain: "Lluvia", snow: "Nieve", storm: "Tormenta"
    })[kind]

    // Paisaje según la latitud
    readonly property string biome: Math.abs(latitude) < 24 ? "tropical"
                                  : Math.abs(latitude) < 58 ? "temperate" : "polar"

    // Sin salida o puesta de sol (verano / invierno polar)
    readonly property bool polarSun: setMin <= riseMin || setMin - riseMin >= 1435

    function _localMinute(unix) { return (((unix + offset) / 60) % 1440 + 1440) % 1440 }
    function _tick() { realMinute = Math.floor(_localMinute(Date.now() / 1000)) }

    function refresh() {
        if (!Settings.opts.scene) return;
        if (proc.running) { _again = true; return; }
        const script = Quickshell.shellPath("scripts/weather.sh");
        _saving = _place !== "";
        proc.command = _saving ? [script, "--save", _place] : [script, Settings.opts.sceneCity.trim()];
        _place = "";
        proc.running = true;
    }
    property bool _again: false

    // "Estoy aquí": recuerda el lugar para las redes wifi cercanas y pasa a automática
    property string _place: ""
    property bool _saving: false
    function here(place) {
        _place = place.trim();
        if (_place) refresh();
    }

    Process {
        id: proc
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    const d = JSON.parse(text);
                    root.error = d.error ?? "";
                    // Sin wifi no hay con qué recordar el lugar: dejarlo fijo
                    if (root._saving && root.error.startsWith("no veo redes")) Settings.opts.sceneCity = proc.command[2];
                    if (!d.error) {
                        if (root._saving) Settings.opts.sceneCity = "";
                        root.approx = d.approx === true;
                        root.city = d.city; root.lat = d.lat; root.lon = d.lon ?? root.lon; root.offset = d.offset;
                        root.realTemp = d.temp; root.realFeels = d.feels; root.realCode = d.code;
                        root.isDay = d.isDay; root.wind = d.wind;
                        root.riseMin = root._localMinute(d.sunrise);
                        root.setMin = root._localMinute(d.sunset);
                        root.stale = d.stale === true;
                        root.ready = true;
                        root._tick();
                    }
                } catch (e) { root.error = "sin datos"; }
                // Sin red (p. ej. recién encendido): reintentar pronto
                poll.interval = root.error || root.stale ? 60000 : 900000;
            }
        }
        onExited: if (root._again) { root._again = false; Qt.callLater(root.refresh); }
    }

    Timer { id: poll; interval: 900000; repeat: true; running: Settings.opts.scene; onTriggered: root.refresh() }
    Timer { interval: 20000; repeat: true; running: Settings.opts.scene; triggeredOnStart: true; onTriggered: root._tick() }
    // Debounce: también cubre la carga inicial de settings.json
    Timer { id: settle; interval: 700; running: true; onTriggered: root.refresh() }
    Connections {
        target: Settings.opts
        function onSceneCityChanged() { settle.restart() }
        function onSceneChanged() { settle.restart() }
    }

    // Al conectarse a otra red (cambio de lugar, volver de suspensión), revisar ya
    Process {
        running: Settings.opts.scene
        command: ["nmcli", "monitor"]
        stdout: SplitParser { onRead: line => { if (/: (connected|conectado)/.test(line)) { settle.interval = 4000; settle.restart(); } } }
    }

    IpcHandler {
        target: "weather"
        function refresh(): void { root.refresh() }
        function map(): void { root.mapOpen = !root.mapOpen }
        // Recordar dónde estoy (lo reconoce por el wifi la próxima vez)
        function here(lugar: string): void { root.here(lugar) }
        // Fija: "" = automática · "Ciudad, País" · "Nombre lat,lon"
        function city(nombre: string): void { Settings.opts.sceneCity = nombre }
        // clima: clear partly cloudy fog drizzle rain snow storm
        function demo(clima: string, hora: real, temp: real, latitud: real): void {
            const codes = { clear: 0, partly: 2, cloudy: 3, fog: 45, drizzle: 51, rain: 63, snow: 73, storm: 95 };
            root.demo = { code: codes[clima] ?? 0, hour: hora, temp: temp, lat: latitud };
        }
        function real(): void { root.demo = null }
    }
}
