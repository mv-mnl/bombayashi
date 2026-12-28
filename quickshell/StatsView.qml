import QtQuick

// Métricas en anillos con el acento de la paleta; el arco termina en rojo al límite
Item {
    id: view
    width: row.width + 36
    height: row.height + 32

    Row {
        id: row
        x: 18; y: 18
        spacing: 10

        Gauge {
            icon: "\u{F0EE0}"
            label: "CPU"
            value: Stats.cpu
            crit: 85
        }
        Gauge {
            icon: "\u{F035B}"
            label: `RAM · ${Stats.memUsedGb.toFixed(1)}/${Math.round(Stats.memTotalGb)} GB`
            value: Stats.mem
            crit: 85
        }
        Gauge {
            visible: Stats.gpu >= 0      // sin GPU o sensor: no se muestra
            icon: "\u{F08AE}"
            label: "GPU"
            value: Math.max(0, Stats.gpu)
        }
        Gauge {
            visible: Stats.temp >= 0
            icon: "\u{F050F}"
            label: "Temp"
            value: Math.max(0, Stats.temp)
            text: Math.round(shown) + "°"
            crit: 85
        }
        Gauge {
            icon: "\u{F02CA}"
            label: "Disco"
            value: Stats.disk
        }
    }
}
