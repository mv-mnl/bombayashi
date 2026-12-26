import Quickshell.Wayland
import QtQuick

// Lista de pendientes (con clics y teclado)
DesktopWidget {
    pos: Settings.opts.notesPos
    visible: Settings.opts.notesWidget
    interactive: true
    contentWidth: view.width
    contentHeight: view.height
    WlrLayershell.namespace: "quickshell-notes"
    NotesView { id: view }
}
