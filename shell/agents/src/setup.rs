// Что ставит `xcyshell-agents install`: файлы, вшитые в бинарь, и вопросы к человеку (xcyshell_px::install).

use xcyshell_px::install::{Asset, Choice, Spec};

pub const SPEC: Spec = Spec {
    name: "xcyshell-agents",
    version: env!("CARGO_PKG_VERSION"),
    about: ["окна паролей, показ экрана, автоподключение", "password windows, screen sharing, automount", "senhas, compartilhar a tela, montagem automática"], // i18n-ok
    deps: "polkit; optional: udisks2, gvfs, niri (screen sharing)",
    assets: &[],
    choices: &[Choice {
        ask: ["Зарегистрировать выбор экрана для показа (портал)?", "Register the screen-share picker (portal)?", "Registrar o seletor de compartilhamento de tela (portal)?"], // i18n-ok
        assets: &[
            Asset { path: "xdg-desktop-portal/portals/xcyshell-agents.portal", body: include_str!("../config/xcyshell-agents.portal") },
            Asset { path: "dbus-1/services/org.freedesktop.impl.portal.desktop.xcyshellagents.service", body: include_str!("../config/org.freedesktop.impl.portal.desktop.xcyshellagents.service") },
        ],
        default_app: false,
        note: None,
    }],
};
