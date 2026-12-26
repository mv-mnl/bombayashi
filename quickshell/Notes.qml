pragma Singleton
import Quickshell
import Quickshell.Io
import QtQuick

// Pendientes del escritorio, en ~/.local/state/bombayashi/notes.json
Singleton {
    id: root

    property var items: []            // [{ id, text, done }]
    property bool loaded: false
    readonly property int left: items.filter(n => !n.done).length

    function _set(list) { items = list; file.setText(JSON.stringify(list, null, 2) + "\n"); }
    function add(text) {
        const t = text.trim();
        if (!t || !loaded) return;
        _set(items.concat([{ id: Date.now() + "-" + items.length, text: t, done: false }]));
    }
    function toggle(id) { _set(items.map(n => n.id === id ? { id: n.id, text: n.text, done: !n.done } : n)) }
    function remove(id) { _set(items.filter(n => n.id !== id)) }
    function clearDone() { _set(items.filter(n => !n.done)) }

    FileView {
        id: file
        path: Quickshell.env("HOME") + "/.local/state/bombayashi/notes.json"
        printErrors: false
        onLoaded: {
            if (root.loaded) return;
            try {
                const l = JSON.parse(text());
                if (!Array.isArray(l)) throw "no es una lista";
                root.items = l;
            } catch (e) {
                // Archivo dañado: guardar copia antes de escribir encima
                console.warn("notes.json ilegible, copia en notes.json.bak:", e);
                Quickshell.execDetached(["cp", file.path, file.path + ".bak"]);
            }
            root.loaded = true;
        }
        onLoadFailed: root.loaded = true      // todavía no existe
    }

    IpcHandler {
        target: "notes"
        function add(texto: string): void { root.add(texto) }
        function clearDone(): void { root.clearDone() }
    }
}
