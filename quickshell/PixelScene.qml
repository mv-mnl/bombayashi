import QtQuick

// ==============================================================================
// ESCENA PIXEL ART (160 x 96 "píxeles")
// Todo se dibuja por código a partir de Weather: hora, clima, temperatura y
// latitud. Cuatro capas: cielo y terreno se redibujan solo cuando cambian los
// datos; astros/nubes y fuego/lluvia van animados.
// ==============================================================================
Item {
    id: scene

    property int px: 4             // tamaño de cada píxel
    property bool animate: true
    property int frame: 0

    readonly property int gw: 160
    readonly property int gh: 96
    width: gw * px
    height: gh * px

    // ---------------------------------------------------------------- estado
    readonly property real minute: Weather.minute
    readonly property int rise: Weather.riseMin
    readonly property int set: Weather.setMin
    readonly property string kind: Weather.kind
    readonly property string biome: Weather.biome
    readonly property real temp: Weather.temp
    readonly property real feels: Weather.feels

    readonly property bool sunUp: Weather.polarSun ? Weather.isDay : minute >= rise && minute < set
    readonly property real day: Weather.polarSun ? (Weather.isDay ? 1 : 0)
        : smooth(rise - 35, rise + 45, minute) * (1 - smooth(set - 45, set + 35, minute))
    readonly property real golden: Weather.polarSun ? 0
        : Math.max(0, 1 - Math.min(Math.abs(minute - rise), Math.abs(minute - set)) / 70)
    readonly property real gloom: ({ clear: 0, partly: 0.1, cloudy: 0.6, fog: 0.65, drizzle: 0.65, rain: 0.8, snow: 0.55, storm: 1 })[kind]

    readonly property bool wet: kind === "rain" || kind === "drizzle" || kind === "storm"
    readonly property bool snowy: kind === "snow" || temp <= 0
    readonly property bool night: day < 0.35
    readonly property bool asleep: minute >= 23 * 60 || minute < 5.5 * 60
    readonly property bool campfire: night && !asleep && !wet && kind !== "snow"

    // Cambia algo de fondo -> redibujar las capas estáticas
    readonly property string key: [minute, rise, set, kind, biome, temp, feels].join()
    onKeyChanged: { sky.requestPaint(); land.requestPaint(); mid.requestPaint(); front.requestPaint(); }

    Timer {
        interval: 120; repeat: true
        running: scene.animate && scene.visible
        onTriggered: { scene.frame++; mid.requestPaint(); front.requestPaint(); }
    }

    // --------------------------------------------------------------- utilidades
    function smooth(a, b, x) { const t = Math.max(0, Math.min(1, (x - a) / (b - a))); return t * t * (3 - 2 * t) }
    function mix(a, b, t) { return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t] }
    function css(c, a) {
        const f = v => Math.max(0, Math.min(255, Math.round(v)));
        return `rgba(${f(c[0])},${f(c[1])},${f(c[2])},${a ?? 1})`;
    }
    function rnd(i) { const s = Math.sin(i * 127.1 + 11.7) * 43758.5453; return s - Math.floor(s) }
    // Color de un objeto con la luz del momento
    function lit(c) {
        const g = (c[0] + c[1] + c[2]) / 3;
        let d = mix(c, [g * 0.72, g * 0.76, g * 0.84], gloom * 0.55);
        d = mix(d, [d[0] * 1.12, d[1] * 0.78, d[2] * 0.66], golden * (1 - gloom));
        return mix([c[0] * 0.24, c[1] * 0.29, c[2] * 0.48], d, day);
    }
    function rect(ctx, c, x, y, w, h, a) {
        ctx.fillStyle = css(c, a);
        ctx.fillRect(Math.round(x), Math.round(y), w, h);
    }
    function sprite(ctx, rows, pal, x, y) {
        for (let j = 0; j < rows.length; j++)
            for (let i = 0; i < rows[j].length; i++) {
                const c = pal[rows[j][i]];
                if (c) rect(ctx, c, x + i, y + j, 1, 1);
            }
    }
    function disc(ctx, c, cx, cy, r, a) {
        for (let y = -r; y <= r; y++) {
            const w = Math.floor(Math.sqrt(r * r + r * 0.6 - y * y));
            rect(ctx, c, cx - w, cy + y, 2 * w + 1, 1, a);
        }
    }

    // Colores del cielo
    function skyColors() {
        let top = mix([10, 12, 34], [62, 134, 214], day), bot = mix([36, 42, 86], [178, 222, 240], day);
        const g = golden * (1 - gloom * 0.8);
        top = mix(top, [82, 62, 124], g * 0.75);
        bot = mix(bot, [252, 152, 92], g * 0.9);
        const k = 0.22 + 0.78 * day;
        const dark = kind === "storm" ? 0.62 : 1;
        top = mix(top, [104 * k * dark, 116 * k * dark, 134 * k * dark], gloom * 0.85);
        bot = mix(bot, [168 * k * dark, 178 * k * dark, 190 * k * dark], gloom * 0.85);
        return [top, bot];
    }

    // Césped: escarcha -> verde -> seco según la temperatura
    function grass() {
        if (temp <= 12) return mix([128, 150, 132], [92, 150, 78], Math.max(0, temp / 12));
        return mix([92, 160, 72], [196, 170, 84], smooth(27, 38, temp));
    }

    // Perfil de las montañas: altura (y) en cada columna
    function ridge(x) {
        if (biome === "tropical") {   // volcán con cráter
            const d = Math.abs(x - 52);
            const cone = d < 6 ? 29 + (d < 4 ? 1 : 0) : 29 + Math.pow(d - 6, 0.86) * 0.98;
            const d2 = Math.abs(x - 128);
            return Math.min(cone, 48 + d2 * 0.42, 66);
        }
        if (biome === "polar") {      // picos
            const tri = (c, h, s) => h + Math.abs(x - c) * s;
            return Math.min(tri(30, 30, 1.0), tri(66, 40, 0.9), tri(104, 24, 1.05), tri(146, 36, 0.95), 66) + (rnd(x) > 0.6 ? 1 : 0);
        }
        return 50 + Math.sin(x * 0.055 + 1) * 8 + Math.sin(x * 0.13) * 3;   // colinas
    }
    function hill(x) { return 66 + Math.sin(x * 0.045 + 2.2) * 4 + Math.sin(x * 0.11) * 1.5 }
    function ground(x) { return 79 + Math.sin(x * 0.03 + 0.6) * 2 }

    // ------------------------------------------------------------------- capas
    // Se compone a 160x96 reales y se amplía sin suavizar
    Item {
        width: scene.gw; height: scene.gh
        scale: scene.px
        transformOrigin: Item.TopLeft
        layer.enabled: true
        layer.smooth: false
        layer.textureSize: Qt.size(scene.gw, scene.gh)

        component Layer: Canvas {
            width: scene.gw; height: scene.gh
            smooth: false
            antialiasing: false
        }

        Layer {
            id: sky
            onPaint: {
                const ctx = getContext("2d");
                const [top, bot] = scene.skyColors();
                const bands = 11, hz = 70;
                for (let y = 0; y < scene.gh; y++) {
                    const f = Math.min(1, y / hz) * (bands - 1);
                    const b = Math.floor(f), r = f - b;
                    const A = scene.mix(top, bot, b / (bands - 1)), B = scene.mix(top, bot, Math.min(1, (b + 1) / (bands - 1)));
                    scene.rect(ctx, A, 0, y, scene.gw, 1);
                    // Tramado entre bandas
                    const step = r > 0.8 ? 2 : r > 0.55 ? 4 : 0;
                    if (step) for (let x = (y % 2) * (step / 2); x < scene.gw; x += step) scene.rect(ctx, B, x, y, 1, 1);
                }
            }
        }

        Layer {
            id: mid
            onPaint: {
                const ctx = getContext("2d"), s = scene, t = s.frame;
                ctx.clearRect(0, 0, s.gw, s.gh);

                // Estrellas
                const vis = Math.pow(1 - s.day, 2) * (1 - s.gloom);
                if (vis > 0.15) for (let i = 0; i < 70; i++) {
                    const tw = Math.sin(t * 0.09 + i * 2.4);
                    s.rect(ctx, i % 7 ? [220, 226, 255] : [255, 226, 180], s.rnd(i) * s.gw, s.rnd(i + 200) * 58, 1, 1, vis * (0.55 + 0.4 * tw));
                }
                // Estrella fugaz
                const sf = t % 420;
                if (vis > 0.6 && sf < 9) for (let i = 0; i < 6; i++)
                    s.rect(ctx, [255, 255, 255], 96 + sf * 5 - i * 2, 8 + sf * 2 - i, 1, 1, 1 - i / 6);

                // Sol / luna recorriendo el cielo
                const hidden = s.gloom > 0.5;
                const len = s.sunUp ? s.set - s.rise : 1440 - (s.set - s.rise);
                const from = s.sunUp ? s.rise : s.set;
                const p = Weather.polarSun ? 0.5 : ((s.minute - from + 1440) % 1440) / len;
                const cx = Math.round(12 + p * 136), cy = Math.round(64 - Math.sin(Math.PI * p) * 48);
                if (s.sunUp && !hidden) {
                    const hot = s.temp >= 30;
                    const c = s.mix([255, 232, 130], [255, 150, 80], s.golden);
                    const r = hot ? 8 : 6;
                    s.disc(ctx, c, cx, cy, r + 5 + (Math.floor(t / 8) % 2), 0.16);
                    s.disc(ctx, c, cx, cy, r + 2, 0.3);
                    s.disc(ctx, c, cx, cy, r);
                    s.disc(ctx, [255, 248, 214], cx - 1, cy - 1, r - 3);
                } else if (!s.sunUp && !hidden) {
                    // Fase lunar real
                    const ph = (((Date.now() / 86400000 - 10962.76) / 29.530588) % 1 + 1) % 1;
                    const R = 6, k = Math.cos(2 * Math.PI * ph);
                    s.disc(ctx, [200, 210, 255], cx, cy, R + 4, 0.10);
                    s.disc(ctx, [70, 76, 112], cx, cy, R);
                    for (let y = -R; y <= R; y++) {
                        const w = Math.floor(Math.sqrt(R * R + R * 0.6 - y * y));
                        for (let x = -w; x <= w; x++)
                            if (ph < 0.5 ? x > w * k : x < -w * k) s.rect(ctx, [236, 238, 220], cx + x, cy + y, 1, 1);
                    }
                }

                // Nubes
                const n = ({ clear: 1, partly: 4, cloudy: 9, fog: 5, drizzle: 8, rain: 10, snow: 8, storm: 12 })[s.kind];
                const shade = s.kind === "storm" ? 0.5 : s.wet ? 0.72 : 1;
                let hi = s.lit([250 * shade, 250 * shade, 255 * shade]), lo = s.lit([196 * shade, 206 * shade, 224 * shade]);
                const speed = 0.02 + Math.min(60, Weather.wind) * 0.004;
                for (let i = 0; i < n; i++) {
                    const w = 20 + Math.floor(s.rnd(i + 40) * 18);
                    const x = (s.rnd(i + 60) * 220 + t * speed * (0.6 + s.rnd(i) * 0.8)) % 220 - 45;
                    const y = 8 + s.rnd(i + 80) * (n > 6 ? 18 : 26);
                    s.rect(ctx, lo, x + 1, y + 6, w - 2, 2);
                    s.rect(ctx, hi, x, y + 3, w, 3);
                    s.rect(ctx, hi, x + 3, y + 1, w * 0.45 | 0, 2);
                    s.rect(ctx, hi, x + (w * 0.38 | 0), y - 1, w * 0.36 | 0, 4);
                }

                // Pájaros en días buenos
                if (s.day > 0.6 && s.gloom < 0.3) for (let i = 0; i < 3; i++) {
                    const x = (t * 0.35 + i * 9) % 260 - 30, y = 26 + i * 4 + Math.sin(t * 0.05 + i) * 2;
                    const up = Math.floor(t / 3 + i) % 2, c = [48, 52, 72];
                    s.rect(ctx, c, x, y, 1, 1);
                    s.rect(ctx, c, x - 1, y - up, 1, 1); s.rect(ctx, c, x + 1, y - up, 1, 1);
                }

                // Relámpagos
                if (s.kind === "storm") {
                    const c = Math.floor(t / 45), f = t % 45;
                    if (f < 2 || f === 4) {
                        s.rect(ctx, [225, 230, 255], 0, 0, s.gw, s.gh, 0.35);
                        let x = 20 + s.rnd(c) * 120;
                        for (let y = 20; y < 62; y += 3) {
                            s.rect(ctx, [255, 250, 200], x, y, 2, 3);
                            x += Math.round(s.rnd(c + y) * 6 - 3);
                        }
                    }
                }
            }
        }

        Layer {
            id: land
            onPaint: {
                const ctx = getContext("2d"), s = scene;
                ctx.clearRect(0, 0, s.gw, s.gh);
                const bot = s.skyColors()[1], snow = [236, 242, 250];
                const g0 = s.snowy ? snow : s.grass();
                const far = s.biome === "tropical" ? [84, 104, 116] : s.biome === "polar" ? [104, 116, 140] : [92, 128, 124];

                for (let x = 0; x < s.gw; x++) {
                    // Montañas (con bruma hacia el color del cielo)
                    const r = Math.round(s.ridge(x));
                    const slope = s.ridge(x + 1) - s.ridge(x - 1);
                    s.rect(ctx, s.mix(s.lit(slope > 0 ? s.mix(far, [40, 50, 70], 0.28) : far), bot, 0.22), x, r, 1, s.gh - r);
                    if (s.biome === "polar" || (s.snowy && s.biome === "temperate")) {
                        const cap = Math.max(0, 46 - r) * 0.5 + s.rnd(x) * 3;
                        s.rect(ctx, s.lit(slope > 0 ? [198, 210, 230] : snow), x, r, 1, Math.round(cap));
                    }
                    // Colina media
                    const h = Math.round(s.hill(x)), hc = s.mix(g0, [38, 84, 78], s.snowy ? 0.18 : 0.42);
                    s.rect(ctx, s.lit(hc), x, h, 1, s.gh - h);
                    if (x % 3 === 0) s.rect(ctx, s.lit(s.mix(hc, [20, 50, 50], 0.25)), x, h + 2 + s.rnd(x) * 8, 2, 1);
                    // Suelo
                    const y = Math.round(s.ground(x));
                    s.rect(ctx, s.lit(g0), x, y, 1, s.gh - y);
                    s.rect(ctx, s.lit(s.mix(g0, [255, 255, 200], 0.25)), x, y, 1, 1);
                    s.rect(ctx, s.lit(s.mix(g0, [40, 60, 50], 0.3)), x, y + 9 + Math.floor(s.rnd(x) * 2), 1, s.gh);
                }
                // Matas y flores
                for (let i = 0; i < 46; i++) {
                    const x = Math.floor(s.rnd(i + 300) * s.gw), y = Math.round(s.ground(x)) + 2 + Math.floor(s.rnd(i + 400) * 12);
                    s.rect(ctx, s.lit(s.mix(g0, [30, 70, 40], s.snowy ? 0.15 : 0.35)), x, y, 1, 2);
                    if (!s.snowy && s.temp > 10 && s.temp < 33 && i % 4 === 0)
                        s.rect(ctx, s.lit([[250, 220, 90], [240, 120, 140], [245, 245, 250]][i % 3]), x, y - 1, 1, 1);
                }
                // Charcos
                if (s.wet) for (const [x, y, w] of [[50, 90, 14], [92, 92, 10], [16, 89, 9]]) {
                    s.rect(ctx, s.mix(s.lit([96, 130, 170]), bot, 0.35), x, y, w, 2);
                    s.rect(ctx, s.mix(s.lit([96, 130, 170]), bot, 0.35), x + 2, y - 1, w - 4, 4);
                }

                // Casa: techo oscuro a rayas, frontón celeste, chimenea de piedra
                const hx = 101, hy = 66;      // esquina superior izquierda de los muros
                const put = (c, x, y, w, h) => s.rect(ctx, s.lit(c), hx + x, hy + y, w, h);
                const ink = [48, 47, 62], white = [246, 246, 248], grey = [204, 206, 210];
                const trim = [200, 216, 250], trimD = [140, 160, 206];
                const wall = [234, 202, 168], wallR = [216, 172, 128], brick = [172, 110, 62], brickD = [136, 86, 46];
                // Muros (el derecho queda más atrás, en sombra)
                put(ink, 1, 0, 44, 16);
                put(wallR, 2, 0, 42, 16); put([190, 146, 104], 23, 0, 21, 2); put([176, 128, 84], 23, 0, 1, 16);
                put(brickD, 23, 12, 21, 4); put(grey, 23, 11, 21, 1);
                put(wall, 3, 0, 19, 16); put([204, 168, 134], 3, 1, 19, 1);
                put(brick, 3, 13, 19, 3);
                put(white, 2, 0, 1, 16); put(white, 22, 0, 1, 16);
                // Techo en tres escalones
                for (let y = 0; y < 18; y++) {
                    const e = y < 6 ? 2 : y < 12 ? 1 : 0;
                    put(ink, e - 1, y - 18, 48 - e * 2, 1);
                    const top = s.snowy && y < 11 ? (y % 3 === 2 ? [206, 218, 238] : snow)
                              : y % 3 === 0 ? [74, 72, 102] : y % 3 === 1 ? [62, 61, 84] : ink;
                    if (y > 0) put(top, e, y - 18, 46 - e * 2, 1);
                }
                put(trim, 0, -1, 46, 1); put(trimD, 0, 0, 46, 1);
                // Chimenea
                put(ink, 32, -25, 9, 13); put([158, 136, 116], 33, -22, 7, 9);
                put([184, 156, 128], 34, -20, 5, 2); put([184, 156, 128], 34, -16, 5, 1);
                put(ink, 31, -26, 11, 4); put(s.snowy ? snow : [226, 196, 166], 32, -25, 9, 2);
                // Frontón
                for (let y = 0; y < 13; y++) {
                    put(trimD, 12 - y, y - 13, 1 + y * 2, 1);
                    if (y > 0) put(s.snowy ? snow : trim, 13 - y, y - 13, y * 2 - 1, 1);
                    if (y > 1) put(white, 14 - y, y - 13, y * 2 - 3, 1);
                    if (y > 3) put([172, 156, 142], 16 - y, y - 13, y * 2 - 7, 1);
                }
                put(white, 11, -6, 3, 3); put([104, 92, 92], 12, -5, 1, 1);     // óculo
                put(white, 0, 0, 25, 1); put(grey, 1, 1, 23, 1);
                // Puerta
                put(white, 4, 4, 7, 12); put([150, 104, 54], 5, 5, 5, 11);
                put([116, 78, 42], 5, 8, 5, 1); put([116, 78, 42], 5, 13, 5, 1); put([224, 214, 180], 9, 11, 1, 1);
                // Ventanas: encendidas al oscurecer o con mal tiempo, apagadas al dormir
                const on = !s.asleep && (s.day < 0.6 || s.kind === "storm" || s.kind === "rain");
                const pane = (x, y, w, h, bars) => {
                    put(white, x - 1, y - 1, w + 2, h + 2); put(white, x - 2, y + h, w + 4, 1);
                    s.rect(ctx, on ? [255, 212, 112] : s.lit([52, 56, 78]), hx + x, hy + y, w, h);
                    if (!on) put([92, 104, 134], x, y, 1, 2);
                    for (const b of bars) put([150, 150, 162], x + b, y, 1, h);
                    if (on && s.night) s.rect(ctx, [255, 200, 100], hx + x - 3, hy + y - 3, w + 6, h + 6, 0.13);
                };
                pane(14, 6, 5, 5, [2]);
                pane(28, 4, 12, 6, [3, 8]);
                // Zócalo
                put(ink, -1, 16, 48, 3); put([176, 178, 184], 0, 17, 23, 1); put([136, 138, 146], 24, 17, 22, 1);
                if (on && s.night) {
                    s.rect(ctx, [255, 200, 100], hx + 12, hy + 20, 10, 2, 0.14);
                    s.rect(ctx, [255, 200, 100], hx + 26, hy + 20, 17, 3, 0.14);
                }

                // Árboles según el paisaje
                if (s.biome === "tropical") {
                    const palm = (x, base, h) => {
                        for (let i = 0; i < h; i++) {
                            const lean = Math.round(Math.pow(i / h, 2) * 5);
                            s.rect(ctx, s.lit(i % 4 === 0 ? [104, 74, 52] : [146, 106, 72]), x + lean, base - i, i < 4 ? 3 : 2, 1);
                        }
                        const tx = x + 6, ty = base - h, leaf = s.mix([58, 142, 74], [150, 150, 70], s.smooth(31, 40, s.temp));
                        for (const [dx, up, len] of [[1, 3, 13], [-1, 3, 13], [1, 6, 10], [-1, 6, 10], [1, 0, 11], [-1, 0, 11]])
                            for (let i = 0; i < len; i++) {
                                const y = ty - Math.round(Math.sin(i / len * 2.6) * up) + Math.round(i * i / len * 0.55);
                                s.rect(ctx, s.lit(i % 3 ? leaf : s.mix(leaf, [20, 60, 50], 0.35)), tx + dx * i, y, 1, i > 2 && i < len - 2 ? 3 : 2);
                            }
                        s.rect(ctx, s.lit([120, 76, 48]), tx - 1, ty + 2, 2, 2); s.rect(ctx, s.lit([120, 76, 48]), tx + 2, ty + 2, 2, 2);
                    };
                    palm(18, 84, 32); palm(34, 81, 21);
                } else {
                    const pine = (x, base, h) => {
                        s.rect(ctx, s.lit([96, 68, 52]), x - 1, base - 4, 3, 5);
                        for (let i = 0; i < h; i++) {
                            const w = Math.floor((i % 8) * 0.7 + i * 0.24);
                            const c = s.snowy && i % 8 < 3 ? snow : i % 8 > 5 ? [30, 74, 62] : [48, 106, 78];
                            s.rect(ctx, s.lit(c), x - w, base - 4 - h + i, 2 * w + 1, 1);
                        }
                    };
                    pine(36, 80, 22); pine(18, 85, 34); pine(88, 79, 20);
                }
            }
        }

        Layer {
            id: front
            onPaint: {
                const ctx = getContext("2d"), s = scene, t = s.frame;
                ctx.clearRect(0, 0, s.gw, s.gh);

                // Humo de la chimenea con frío o de noche; Zzz al dormir
                if (s.feels < 16 || (s.night && !s.asleep)) for (let i = 0; i < 6; i++) {
                    const a = (t * 0.25 + i * 5) % 30;
                    const r = a > 16 ? 3 : 2;
                    s.rect(ctx, s.lit([215, 215, 225]), 136 + Math.sin(a * 0.3 + i) * 1.5 + a * Math.min(40, Weather.wind) * 0.012, 38 - a, r, r, 0.6 * (1 - a / 30));
                }
                if (s.asleep) for (let i = 0; i < 3; i++) {
                    const a = (t * 0.18 + i * 8) % 24;
                    s.sprite(ctx, ["zzzz", "..z.", ".z..", "zzzz"], { z: [214, 220, 255] }, Math.round(118 + a * 0.4 + Math.sin(a * 0.4) * 2), Math.round(43 - a));
                }

                // Fogata en noches secas
                if (s.campfire) {
                    const f = Math.floor(t / 2) % 3;
                    s.disc(ctx, [255, 150, 60], 70, 85, 9 + f % 2, 0.13);
                    s.disc(ctx, [255, 170, 80], 70, 85, 6, 0.16);
                    s.sprite(ctx, [["...r...", "..ror..", ".royor.", ".roywor", ".oywyo."],
                                   ["....r..", "..rr...", ".roor..", "rowyor.", ".oywyo."],
                                   ["..r....", "..orr..", ".rooyr.", ".rywor.", ".oywyo."]][f],
                             { r: [226, 72, 44], o: [250, 140, 50], y: [255, 212, 90], w: [255, 250, 210] }, 67, 81);
                    s.rect(ctx, [92, 58, 44], 66, 86, 9, 1); s.rect(ctx, [66, 42, 38], 67, 87, 7, 1);
                    for (let i = 0; i < 3; i++) {
                        const a = (t * 0.5 + i * 7) % 20;
                        s.rect(ctx, [255, 180, 80], 70 + Math.sin(a + i * 2) * 3, 80 - a, 1, 1, 1 - a / 20);
                    }
                }
                // Luciérnagas en noches cálidas
                if (s.night && s.temp > 17 && !s.wet) for (let i = 0; i < 9; i++) {
                    const on = Math.sin(t * 0.12 + i * 1.9);
                    if (on > 0) s.rect(ctx, [214, 255, 120], s.rnd(i + 500) * s.gw + Math.sin(t * 0.03 + i) * 6, 70 + s.rnd(i + 520) * 20 + Math.cos(t * 0.04 + i) * 3, 1, 1, on);
                }
                // Calor: el aire ondula sobre el suelo
                if (s.temp >= 32 && s.day > 0.5) for (let i = 0; i < 12; i++) {
                    const a = (t * 0.3 + i * 4) % 16;
                    s.rect(ctx, [255, 240, 190], i * 14 + Math.sin(a * 0.8 + i) * 2, 82 - a, 1, 3, 0.4 * (1 - a / 16));
                }

                // Precipitación (la inclina el viento)
                const slant = Math.min(1.2, Weather.wind / 40);
                if (s.wet) {
                    const n = s.kind === "drizzle" ? 35 : s.kind === "rain" ? 90 : 140;
                    const c = s.mix([120, 150, 210], [196, 218, 245], s.day), len = s.kind === "drizzle" ? 2 : 4;
                    for (let i = 0; i < n; i++) {
                        const y = (s.rnd(i + 700) * 110 + t * (5 + s.rnd(i) * 2)) % 110 - 8;
                        const x = (s.rnd(i + 900) * s.gw + y * slant) % s.gw;
                        if (y > 80 + s.rnd(i) * 14) { s.rect(ctx, c, x - 1, 80 + s.rnd(i) * 14, 3, 1, 0.5); continue; }
                        s.rect(ctx, c, x, y, 1, len, 0.6);
                    }
                } else if (s.kind === "snow") {
                    for (let i = 0; i < 80; i++) {
                        const y = (s.rnd(i + 700) * 100 + t * (0.5 + s.rnd(i) * 0.6)) % 100 - 2;
                        const x = (s.rnd(i + 900) * s.gw + y * slant + Math.sin(t * 0.06 + i) * 3 + s.gw) % s.gw;
                        s.rect(ctx, s.mix([170, 184, 224], [255, 255, 255], s.day), x, y, i % 5 ? 1 : 2, i % 5 ? 1 : 2, 0.9);
                    }
                } else if (s.kind === "fog") {
                    const c = s.skyColors()[1];
                    for (let i = 0; i < 9; i++) {
                        const x = Math.sin(t * 0.012 + i * 1.7) * 26 - 30;
                        s.rect(ctx, s.mix(c, [255, 255, 255], 0.15 * s.day), x + (i % 3) * 12, 40 + i * 6, 200, 4, 0.34);
                        s.rect(ctx, c, 0, 38 + i * 6, s.gw, 6, 0.14);
                    }
                }

                s.temperature(ctx);
            }
        }
    }

    // Temperatura con números pixel 3x5 al doble de tamaño
    readonly property var digits: ({
        "0": [7, 5, 5, 5, 7], "1": [2, 6, 2, 2, 7], "2": [7, 1, 7, 4, 7], "3": [7, 1, 7, 1, 7], "4": [5, 5, 7, 1, 1],
        "5": [7, 4, 7, 1, 7], "6": [7, 4, 7, 5, 7], "7": [7, 1, 1, 2, 2], "8": [7, 5, 7, 5, 7], "9": [7, 5, 7, 1, 7],
        "-": [0, 0, 7, 0, 0], "°": [6, 6, 0, 0, 0]
    })
    function temperature(ctx) {
        if (!Weather.ready && !Weather.demo) return;
        const txt = Math.round(temp).toString() + "°";
        for (const [o, c, a] of [[1, [10, 12, 30], 0.45], [0, [255, 255, 255], 1]]) {
            let x = 7 + o;
            for (const ch of txt) {
                digits[ch].forEach((row, j) => { for (let i = 0; i < 3; i++) if (row & (4 >> i)) rect(ctx, c, x + i * 2, 7 + o + j * 2, 2, 2, a); });
                x += 8;
            }
        }
    }
}
