use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Preferences {
    pub codex_enabled: bool,
    pub claude_enabled: bool,
    pub gemini_enabled: bool,
    pub display: Display,
    pub compact: bool,
    pub refresh_minutes: u16,
    #[serde(default)]
    pub notifications_enabled: bool,
    #[serde(default)]
    pub theme: Theme,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Display {
    Used,
    Remaining,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    Moon,
    Dawn,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            codex_enabled: true,
            claude_enabled: true,
            gemini_enabled: true,
            display: Display::Used,
            compact: false,
            refresh_minutes: 5,
            notifications_enabled: false,
            theme: Theme::Moon,
        }
    }
}

pub struct SettingsStore {
    path: PathBuf,
    current: Mutex<Preferences>,
}

impl Preferences {
    pub fn validate(&self) -> Result<(), &'static str> {
        if !(1..=1440).contains(&self.refresh_minutes) {
            return Err("Intervalo deve estar entre 1 e 1440 minutos");
        }
        Ok(())
    }
}

impl SettingsStore {
    pub fn load(path: PathBuf) -> Result<Self, &'static str> {
        let current = match fs::read(&path) {
            Ok(bytes) => serde_json::from_slice::<Preferences>(&bytes)
                .map_err(|_| "Arquivo de configurações inválido")?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Preferences::default(),
            Err(_) => return Err("Falha ao ler configurações"),
        };
        current.validate()?;
        Ok(Self {
            path,
            current: Mutex::new(current),
        })
    }

    pub fn get(&self) -> Preferences {
        self.current.lock().unwrap().clone()
    }

    pub fn save(&self, preferences: Preferences) -> Result<(), &'static str> {
        preferences.validate()?;
        let mut current = self.current.lock().unwrap();
        let parent = self
            .path
            .parent()
            .ok_or("Caminho de configurações inválido")?;
        fs::create_dir_all(parent).map_err(|_| "Falha ao criar diretório de configurações")?;
        let bytes =
            serde_json::to_vec_pretty(&preferences).map_err(|_| "Configurações inválidas")?;
        let temp = self.path.with_extension("json.tmp");
        fs::write(&temp, bytes).map_err(|_| "Falha ao salvar configurações")?;
        fs::rename(&temp, &self.path).map_err(|_| "Falha ao salvar configurações")?;
        *current = preferences;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_and_round_trip_contain_only_non_secret_preferences() {
        let original = Preferences::default();
        let json = serde_json::to_string(&original).unwrap();
        assert_eq!(original.refresh_minutes, 5);
        assert!(original.codex_enabled);
        assert!(!json.contains("token"));
        assert!(!json.contains("cookie"));
        assert!(!json.contains("password"));
        assert_eq!(
            serde_json::from_str::<Preferences>(&json).unwrap(),
            original
        );
    }

    #[test]
    fn rejects_invalid_interval_and_unexpected_fields() {
        let invalid = Preferences {
            refresh_minutes: 0,
            ..Preferences::default()
        };
        assert!(invalid.validate().is_err());
        let invalid = Preferences {
            refresh_minutes: 1441,
            ..Preferences::default()
        };
        assert!(invalid.validate().is_err());
        let json = r#"{"codexEnabled":true,"claudeEnabled":false,"geminiEnabled":false,"display":"used","compact":false,"refreshMinutes":5,"token":"secret"}"#;
        assert!(serde_json::from_str::<Preferences>(json).is_err());
    }

    #[test]
    fn persists_and_loads_preferences_without_losing_existing_value_on_bad_input() {
        let dir =
            std::env::temp_dir().join(format!("quotabar-settings-test-{}", std::process::id()));
        let path = dir.join("settings.json");
        let store = SettingsStore::load(path.clone()).unwrap();
        let changed = Preferences {
            compact: true,
            display: Display::Remaining,
            refresh_minutes: 15,
            ..Preferences::default()
        };
        store.save(changed.clone()).unwrap();
        assert_eq!(SettingsStore::load(path.clone()).unwrap().get(), changed);
        assert!(store
            .save(Preferences {
                refresh_minutes: 0,
                ..changed.clone()
            })
            .is_err());
        assert_eq!(store.get(), changed);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn old_preferences_load_with_t12_defaults() {
        let old = r#"{"codexEnabled":true,"claudeEnabled":false,"geminiEnabled":false,"display":"used","compact":false,"refreshMinutes":5}"#;
        let preferences: Preferences = serde_json::from_str(old).unwrap();
        assert!(!preferences.notifications_enabled);
        assert_eq!(preferences.theme, Theme::Moon);
    }
}
