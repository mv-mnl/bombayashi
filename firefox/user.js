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
