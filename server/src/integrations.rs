//! Diccionario de integraciones del Servidor (SPEC-006).
//!
//! El manifiesto `server/integrations.json` es la fuente que decide qué
//! mensajes y funciones tienen ruta para cada `game_id`. El wire de
//! SPEC-006 no cambia: el manifiesto solo gobierna el relay del Servidor.
//!
//! Extender una integración es añadir una entrada al JSON; no hay que tocar
//! cadenas de `match` ni condicionales por `game_id` en el resto del Servidor.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;
use twinpad_core::game::CAPABILITIES;

/// Manifiesto embebido para que el binario no dependa de un archivo externo.
pub const MANIFEST_JSON: &str = include_str!("../integrations.json");
const MANIFEST_VERSION: u32 = 1;

/// Funciones que la tabla de compatibilidad puede describir.
pub const FEATURE_NAMES: [&str; 9] = [
    "touch",
    "resolution",
    "screen_scaling",
    "gamepad_audio",
    "nfc",
    "microphone",
    "camera",
    "gyro",
    "keyboard",
];

/// Estado de una función en una integración (mismos valores que la tabla).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FeatureState {
    Implemented,
    Experimental,
    NotImplemented,
    NotCompatible,
}

impl FeatureState {
    /// `true` si la función tiene una ruta usable (verde o amarillo).
    pub fn is_available(self) -> bool {
        matches!(self, Self::Implemented | Self::Experimental)
    }
}

/// Mensajes de relay que el Servidor puede habilitar por integración.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MessageKind {
    VideoConfig,
    InputReport,
    VideoForceIdr,
    InputReset,
    CameraFrame,
    MicChunk,
    KeyboardInput,
    AmiiboTag,
    CameraRequest,
    MicRequest,
    KeyboardRequest,
    Rumble,
    VideoStageStats,
    Audio,
}

/// Entrada del diccionario para un host.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Integration {
    pub display_name: String,
    /// `true`: cada Twinpad recibe una pantalla independiente. `false`: todos
    /// comparten vídeo/audio/táctil y cada uno aporta inputs distintos.
    pub multigamepad: bool,
    pub capabilities: Vec<String>,
    pub features: BTreeMap<String, FeatureState>,
    pub messages: BTreeSet<MessageKind>,
    #[serde(default)]
    pub notes: Option<String>,
}

impl Integration {
    /// `true` si el manifiesto habilita el mensaje para este host.
    pub fn supports_message(&self, message: MessageKind) -> bool {
        self.messages.contains(&message)
    }

    /// Estado de una función; ausente equivale a no implementada.
    pub fn feature(&self, name: &str) -> FeatureState {
        self.features
            .get(name)
            .copied()
            .unwrap_or(FeatureState::NotImplemented)
    }

    /// `true` si la función tiene ruta usable según el manifiesto.
    pub fn supports_feature(&self, name: &str) -> bool {
        self.feature(name).is_available()
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ManifestFile {
    version: u32,
    default: String,
    integrations: BTreeMap<String, Integration>,
}

/// Diccionario validado y listo para consultar por `game_id`.
#[derive(Clone, Debug)]
pub struct IntegrationCatalog {
    default: Integration,
    integrations: BTreeMap<String, Integration>,
}

impl IntegrationCatalog {
    /// Carga el manifiesto embebido. Un manifiesto inválido se reporta y se
    /// degrada al perfil genérico para no tumbar pairing/video/inputs.
    pub fn builtin() -> Self {
        match Self::from_json(MANIFEST_JSON) {
            Ok(catalog) => catalog,
            Err(error) => {
                eprintln!("Twinpad: manifiesto de integraciones inválido: {error}");
                Self::fallback()
            }
        }
    }

    /// Parsea y valida un manifiesto JSON.
    ///
    /// # Errors
    /// Devuelve un diagnóstico si el JSON no valida, si la versión no es la
    /// soportada, si falta el perfil por defecto o si una entrada no declara
    /// una función conocida, una capability válida o una ruta coherente.
    pub fn from_json(json: &str) -> Result<Self, String> {
        let manifest: ManifestFile =
            serde_json::from_str(json).map_err(|error| format!("JSON inválido: {error}"))?;
        if manifest.version != MANIFEST_VERSION {
            return Err(format!(
                "versión {} no soportada (se esperaba {MANIFEST_VERSION})",
                manifest.version
            ));
        }
        if manifest.default.is_empty() {
            return Err("el perfil por defecto está vacío".into());
        }
        let Some(default) = manifest.integrations.get(&manifest.default).cloned() else {
            return Err(format!(
                "el perfil por defecto '{}' no existe",
                manifest.default
            ));
        };
        for (game_id, integration) in &manifest.integrations {
            validate_integration(game_id, integration)?;
        }
        Ok(Self {
            default,
            integrations: manifest.integrations,
        })
    }

    /// Entrada del `game_id`; los hosts desconocidos usan el perfil genérico.
    pub fn for_game(&self, game_id: &str) -> &Integration {
        self.integrations.get(game_id).unwrap_or(&self.default)
    }

    fn fallback() -> Self {
        let features = FEATURE_NAMES
            .iter()
            .map(|name| ((*name).to_string(), FeatureState::Experimental))
            .collect();
        let messages = [
            MessageKind::InputReport,
            MessageKind::CameraRequest,
            MessageKind::MicChunk,
            MessageKind::MicRequest,
            MessageKind::KeyboardRequest,
            MessageKind::Rumble,
            MessageKind::VideoStageStats,
            MessageKind::Audio,
        ]
        .into_iter()
        .collect();
        Self {
            default: Integration {
                display_name: "Plugin SDK genérico".into(),
                multigamepad: false,
                capabilities: CAPABILITIES.iter().map(|cap| (*cap).to_string()).collect(),
                features,
                messages,
                notes: None,
            },
            integrations: BTreeMap::new(),
        }
    }
}

fn validate_integration(game_id: &str, integration: &Integration) -> Result<(), String> {
    if game_id.is_empty() {
        return Err("hay una integración con game_id vacío".into());
    }
    for capability in &integration.capabilities {
        if !CAPABILITIES.contains(&capability.as_str()) {
            return Err(format!(
                "'{game_id}' declara la capability desconocida '{capability}'"
            ));
        }
    }
    for feature in FEATURE_NAMES {
        if !integration.features.contains_key(feature) {
            return Err(format!("'{game_id}' no declara la función '{feature}'"));
        }
    }
    for feature in integration.features.keys() {
        if !FEATURE_NAMES.contains(&feature.as_str()) {
            return Err(format!(
                "'{game_id}' declara la función desconocida '{feature}'"
            ));
        }
    }
    for message in &integration.messages {
        if let Some(feature) = required_feature(*message) {
            if !integration.supports_feature(feature) {
                return Err(format!(
                    "'{game_id}' habilita {message:?} sin la función '{feature}' disponible"
                ));
            }
        }
    }
    Ok(())
}

fn required_feature(message: MessageKind) -> Option<&'static str> {
    match message {
        MessageKind::VideoConfig | MessageKind::VideoForceIdr => Some("resolution"),
        MessageKind::CameraFrame | MessageKind::CameraRequest => Some("camera"),
        MessageKind::MicChunk | MessageKind::MicRequest => Some("microphone"),
        MessageKind::KeyboardInput | MessageKind::KeyboardRequest => Some("keyboard"),
        MessageKind::AmiiboTag => Some("nfc"),
        MessageKind::Audio => Some("gamepad_audio"),
        MessageKind::InputReport
        | MessageKind::InputReset
        | MessageKind::Rumble
        | MessageKind::VideoStageStats => None,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    // TEST-0280 — verifies SPEC-006: the embedded manifest is valid and the
    // compatibility table gates each integration's messages.
    #[test]
    fn builtin_manifest_is_valid_and_matches_compatibility_table() {
        let catalog = IntegrationCatalog::from_json(MANIFEST_JSON).unwrap();
        for game_id in ["generic", "cemu", "dusklight", "eden-duo", "retroarch"] {
            let integration = catalog.for_game(game_id);
            for feature in FEATURE_NAMES {
                assert!(
                    integration.features.contains_key(feature),
                    "{game_id} no declara {feature}"
                );
            }
        }

        let cemu = catalog.for_game("cemu");
        assert!(cemu.supports_message(MessageKind::CameraFrame));
        assert!(cemu.supports_message(MessageKind::AmiiboTag));
        let generic = catalog.for_game("generic");
        assert!(generic.supports_message(MessageKind::MicChunk));
        assert!(generic.supports_message(MessageKind::MicRequest));
        assert_eq!(cemu.feature("nfc"), FeatureState::Experimental);
        assert_eq!(cemu.feature("microphone"), FeatureState::Experimental);
        assert_eq!(cemu.feature("camera"), FeatureState::Experimental);
        assert!(!cemu.multigamepad);

        let dusklight = catalog.for_game("dusklight");
        assert!(dusklight.supports_message(MessageKind::VideoConfig));
        assert!(!dusklight.supports_message(MessageKind::CameraFrame));
        assert_eq!(dusklight.feature("gyro"), FeatureState::NotImplemented);
        assert!(!dusklight.multigamepad);

        let eden = catalog.for_game("eden-duo");
        assert!(eden.supports_message(MessageKind::VideoConfig));
        assert!(!eden.supports_message(MessageKind::AmiiboTag));
        assert_eq!(eden.feature("touch"), FeatureState::Experimental);
        assert_eq!(eden.feature("gyro"), FeatureState::Experimental);
        assert!(!eden.multigamepad);

        let retroarch = catalog.for_game("retroarch");
        assert!(retroarch.supports_message(MessageKind::VideoConfig));
        assert!(retroarch.supports_message(MessageKind::MicChunk));
        assert!(retroarch.supports_message(MessageKind::MicRequest));
        assert!(retroarch.supports_message(MessageKind::AmiiboTag));
        assert_eq!(retroarch.feature("microphone"), FeatureState::Experimental);
        assert_eq!(retroarch.feature("touch"), FeatureState::Implemented);
        assert_eq!(retroarch.feature("gyro"), FeatureState::Experimental);
        assert_eq!(retroarch.feature("nfc"), FeatureState::Experimental);
        assert!(!retroarch.multigamepad);

        let unknown = catalog.for_game("host-sin-entrada");
        assert_eq!(unknown.display_name, "Plugin SDK genérico");
        assert!(unknown.supports_message(MessageKind::InputReport));
        assert!(!unknown.supports_message(MessageKind::VideoConfig));
        assert!(!unknown.multigamepad);
    }
}
