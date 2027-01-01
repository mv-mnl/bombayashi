-- ------------------------------------------------------------------------------
-- 1b. PANTALLAS EXTERNAS
-- ------------------------------------------------------------------------------
-- Las reglas las genera scripts/pantalla.sh en conf/externas.lua (ignorado por
-- git). Va después de conf/monitors.lua para tener prioridad sobre su regla general.
pcall(require, "conf.externas")

local script = "~/.config/hypr/scripts/pantalla.sh"

-- Al iniciar y al conectar una pantalla: mejor resolución y escala, solas.
hl.on("hyprland.start", function() hl.exec_cmd(script .. " inicio") end)
hl.on("monitor.added",  function() hl.exec_cmd(script .. " auto") end)
-- Al desconectarla estando en duplicar, la laptop recupera su escala.
hl.on("monitor.removed", function() hl.exec_cmd(script .. " auto") end)
