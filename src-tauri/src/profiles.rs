//! Local, software-side profiles: a named bundle of settings this app can
//! actually write to the device today (DPI, polling rate), optionally
//! linked to an executable name for automatic switching (see
//! `automation.rs`). Deliberately does **not** attempt on-device profile
//! storage — the X11's protocol for that isn't documented (see
//! HARDWARE.md) — so "applying" a profile just replays the same
//! already-validated write commands the Desempenho page uses, one after
//! another, against whatever device is currently connected.

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::drivers::attack_shark_x11::{encode_dpi, polling_rate_to_byte};

const FILE_NAME: &str = "profiles.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub dpi: Option<u32>,
    pub polling_rate_hz: Option<u16>,
    /// Lowercased executable file name (e.g. `"valorant.exe"`), matched
    /// against the foreground process — see `automation.rs`.
    pub linked_executable: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum ProfileError {
    #[error("nome do perfil não pode ser vazio")]
    EmptyName,
    #[error("DPI inválido: deve ser múltiplo de 50 entre 50 e 10000")]
    InvalidDpi,
    #[error("polling rate inválido: deve ser 125, 250, 500 ou 1000 Hz")]
    InvalidPollingRate,
    #[error("perfil não encontrado")]
    NotFound,
}

fn validate(name: &str, dpi: Option<u32>, polling_rate_hz: Option<u16>) -> Result<(), ProfileError> {
    if name.trim().is_empty() {
        return Err(ProfileError::EmptyName);
    }
    if let Some(d) = dpi {
        if encode_dpi(d).is_none() {
            return Err(ProfileError::InvalidDpi);
        }
    }
    if let Some(hz) = polling_rate_hz {
        if polling_rate_to_byte(hz).is_none() {
            return Err(ProfileError::InvalidPollingRate);
        }
    }
    Ok(())
}

fn new_id() -> String {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    format!("{nanos:x}")
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct PersistedProfiles {
    profiles: Vec<Profile>,
}

pub struct ProfilesStore {
    path: Option<PathBuf>,
    data: PersistedProfiles,
}

impl ProfilesStore {
    pub fn load(app: &AppHandle) -> Self {
        let path = app.path().app_data_dir().ok().map(|dir| dir.join(FILE_NAME));
        let data = path
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default();
        Self { path, data }
    }

    fn save(&self) {
        let Some(path) = &self.path else { return };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(raw) = serde_json::to_string_pretty(&self.data) {
            let _ = std::fs::write(path, raw);
        }
    }

    pub fn list(&self) -> Vec<Profile> {
        self.data.profiles.clone()
    }

    pub fn find(&self, id: &str) -> Option<Profile> {
        self.data.profiles.iter().find(|p| p.id == id).cloned()
    }

    /// First profile whose `linked_executable` matches `exe_name`
    /// (case-insensitive) — used by the automation monitor.
    pub fn find_by_executable(&self, exe_name: &str) -> Option<Profile> {
        let needle = exe_name.to_lowercase();
        self.data
            .profiles
            .iter()
            .find(|p| p.linked_executable.as_deref().map(|e| e.to_lowercase()) == Some(needle.clone()))
            .cloned()
    }

    pub fn create(
        &mut self,
        name: String,
        dpi: Option<u32>,
        polling_rate_hz: Option<u16>,
        linked_executable: Option<String>,
    ) -> Result<Profile, ProfileError> {
        validate(&name, dpi, polling_rate_hz)?;
        let profile = Profile {
            id: new_id(),
            name,
            dpi,
            polling_rate_hz,
            linked_executable: linked_executable.map(|e| e.to_lowercase()),
        };
        self.data.profiles.push(profile.clone());
        self.save();
        Ok(profile)
    }

    pub fn update(
        &mut self,
        id: &str,
        name: String,
        dpi: Option<u32>,
        polling_rate_hz: Option<u16>,
        linked_executable: Option<String>,
    ) -> Result<Profile, ProfileError> {
        validate(&name, dpi, polling_rate_hz)?;
        let profile = self.data.profiles.iter_mut().find(|p| p.id == id).ok_or(ProfileError::NotFound)?;
        profile.name = name;
        profile.dpi = dpi;
        profile.polling_rate_hz = polling_rate_hz;
        profile.linked_executable = linked_executable.map(|e| e.to_lowercase());
        let result = profile.clone();
        self.save();
        Ok(result)
    }

    pub fn delete(&mut self, id: &str) {
        self.data.profiles.retain(|p| p.id != id);
        self.save();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_store() -> ProfilesStore {
        ProfilesStore { path: None, data: PersistedProfiles::default() }
    }

    #[test]
    fn rejects_empty_name() {
        let mut store = empty_store();
        assert!(matches!(store.create(" ".into(), None, None, None), Err(ProfileError::EmptyName)));
    }

    #[test]
    fn rejects_invalid_dpi_and_polling_rate() {
        let mut store = empty_store();
        assert!(matches!(store.create("A".into(), Some(51), None, None), Err(ProfileError::InvalidDpi)));
        assert!(matches!(store.create("A".into(), None, Some(333), None), Err(ProfileError::InvalidPollingRate)));
    }

    #[test]
    fn creates_lists_updates_and_deletes() {
        let mut store = empty_store();
        let created = store.create("Jogos".into(), Some(1600), Some(1000), Some("Game.EXE".into())).unwrap();
        assert_eq!(store.list().len(), 1);
        assert_eq!(created.linked_executable.as_deref(), Some("game.exe"));

        let updated = store.update(&created.id, "Jogos v2".into(), Some(3200), Some(500), None).unwrap();
        assert_eq!(updated.name, "Jogos v2");
        assert_eq!(updated.dpi, Some(3200));
        assert_eq!(store.find(&created.id).unwrap().name, "Jogos v2");

        store.delete(&created.id);
        assert!(store.list().is_empty());
    }

    #[test]
    fn finds_profile_by_executable_case_insensitively() {
        let mut store = empty_store();
        store.create("Jogos".into(), Some(1600), None, Some("game.exe".into())).unwrap();
        assert!(store.find_by_executable("GAME.EXE").is_some());
        assert!(store.find_by_executable("other.exe").is_none());
    }

    #[test]
    fn update_of_missing_profile_fails() {
        let mut store = empty_store();
        assert!(matches!(store.update("nope", "X".into(), None, None, None), Err(ProfileError::NotFound)));
    }
}
