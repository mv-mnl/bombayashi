// bombayashi — preferencias de Firefox. Se aplican en cada arranque y ganan a
// lo que cambies en about:config. firefox/apply.sh enlaza este archivo al perfil.

// Necesario para que Firefox lea chrome/userChrome.css y userContent.css
user_pref("toolkit.legacyUserProfileCustomizations.stylesheets", true);

// Inicio y pestaña nueva: solo buscador y accesos directos (el resto del
// aspecto está en userContent.css). Para recuperar algo, pon su línea en true.
user_pref("browser.newtabpage.activity-stream.showWeather", false);
user_pref("browser.newtabpage.activity-stream.widgets.enabled", false);
user_pref("browser.newtabpage.activity-stream.feeds.section.topstories", false);
user_pref("browser.newtabpage.activity-stream.showSponsoredTopSites", false);

// --- Rama ahorro ---------------------------------------------------------------
// OJO: Firefox guarda estos valores en el perfil. Al volver a otra rama siguen
// puestos hasta restablecerlos en about:config.
user_pref("media.autoplay.default", 5);              // nada se reproduce solo
user_pref("image.animation_mode", "once");           // los GIF dan una sola vuelta
user_pref("ui.prefersReducedMotion", 1);             // pide a las webs menos animación
user_pref("general.smoothScroll", false);
user_pref("browser.tabs.unloadOnLowMemory", true);
user_pref("browser.sessionstore.interval", 60000);   // guardar la sesión cada 60 s, no 15
user_pref("network.prefetch-next", false);
