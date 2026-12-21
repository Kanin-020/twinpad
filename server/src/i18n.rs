//! Idioma del Servidor PC (español/inglés) para las caras nativas: el menú
//! de la bandeja del sistema.
//!
//! La página local (`webui`) no pasa por aquí: su HTML sale en español (lo
//! ancla TEST-0135 y lo lee el panel de Decky) y el script la traduce con el
//! idioma del navegador. El idioma del tray se elige una vez al arrancar, con
//! el entorno del usuario: `TWINPAD_LANG`, y si no está, `LC_ALL`,
//! `LC_MESSAGES` o `LANG`. Sin preferencia legible, inglés.

/// Idioma de las caras nativas del servidor.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Es,
    En,
}

/// Textos del menú de la bandeja (W1/W3/W5/W10) en un idioma.
#[derive(Clone, Copy)]
pub struct TrayText {
    pub title: &'static str,
    pub tooltip_title: &'static str,
    pub tooltip_description: &'static str,
    pub open_ui: &'static str,
    pub virtual_pad: &'static str,
    pub autostart: &'static str,
    pub stop: &'static str,
}

impl Lang {
    /// Idioma del entorno, en el orden `TWINPAD_LANG` → `LC_ALL` →
    /// `LC_MESSAGES` → `LANG`; la primera etiqueta con prefijo conocido gana.
    pub fn from_env() -> Self {
        for key in ["TWINPAD_LANG", "LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Ok(value) = std::env::var(key) {
                if let Some(lang) = Self::from_tag(&value) {
                    return lang;
                }
            }
        }
        Lang::En
    }

    /// `es_ES.UTF-8` → español; `en_US.UTF-8` → inglés; el resto, `None`
    /// (otro idioma: se ignora y decide el siguiente del entorno).
    pub fn from_tag(tag: &str) -> Option<Self> {
        let prefix = tag.split(['_', '.', '-', '@']).next().unwrap_or_default();
        match prefix.to_ascii_lowercase().as_str() {
            "es" => Some(Lang::Es),
            "en" | "c" | "posix" => Some(Lang::En),
            _ => None,
        }
    }

    /// Código BCP 47 corto del idioma.
    pub fn code(self) -> &'static str {
        match self {
            Lang::Es => "es",
            Lang::En => "en",
        }
    }
}

/// Textos de la bandeja en el idioma pedido.
pub fn tray_text(lang: Lang) -> TrayText {
    match lang {
        Lang::Es => TrayText {
            title: "Twinpad Servidor PC — activo",
            tooltip_title: "Twinpad Servidor PC",
            tooltip_description: "Servidor activo: acepta sesiones de Pairing en la LAN.",
            open_ui: "Abrir interfaz de gestión",
            virtual_pad: "Mando virtual (DualSense)",
            autostart: "Iniciar al arrancar el equipo",
            stop: "Detener servidor",
        },
        Lang::En => TrayText {
            title: "Twinpad PC Server — running",
            tooltip_title: "Twinpad PC Server",
            tooltip_description: "Server running: accepts pairing sessions on the LAN.",
            open_ui: "Open management panel",
            virtual_pad: "Virtual controller (DualSense)",
            autostart: "Start when the PC boots",
            stop: "Stop server",
        },
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    // TEST-0299 — verifies SPEC-010 W1: el menú de la bandeja se elige por el
    // entorno del usuario y el español no depende de la región ni de la
    // codificación de la etiqueta.
    #[test]
    fn lang_tag_and_tray_texts_follow_the_environment() {
        assert_eq!(Lang::from_tag("es_ES.UTF-8"), Some(Lang::Es));
        assert_eq!(Lang::from_tag("ES_ar"), Some(Lang::Es));
        assert_eq!(Lang::from_tag("en_US.utf8"), Some(Lang::En));
        assert_eq!(Lang::from_tag("C.UTF-8"), Some(Lang::En));
        assert_eq!(Lang::from_tag("fr_FR.UTF-8"), None);
        assert_eq!(Lang::from_tag(""), None);

        let es = tray_text(Lang::Es);
        let en = tray_text(Lang::En);
        assert_eq!(es.open_ui, "Abrir interfaz de gestión");
        assert_eq!(en.open_ui, "Open management panel");
        assert_eq!(es.stop, "Detener servidor");
        assert_eq!(en.stop, "Stop server");
        assert_ne!(es.title, en.title);
    }
}
