//! Shared atomic-write helper for the three local JSON stores
//! (`settings.rs`, `battery_history.rs`, `profiles.rs`). Writing straight to
//! the target path risks a half-written file if the process dies or the
//! machine loses power mid-write; writing to a sibling temp file first and
//! renaming over the target instead makes the readable file always either
//! the old complete version or the new complete version, never a partial
//! one — `rename` replacing an existing file is atomic on NTFS.

use std::path::Path;

pub fn atomic_write(path: &Path, contents: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp_path = path.with_extension("json.tmp");
    std::fs::write(&tmp_path, contents)?;
    std::fs::rename(&tmp_path, path)
}

/// Loads and deserializes a JSON file, returning `T::default()` for both
/// "file doesn't exist yet" (first run) and "file is corrupted/unreadable"
/// (crash, manual edit, disk error) — the two cases a caller otherwise has
/// to handle identically, since there is no safe partial-recovery from a
/// corrupted JSON blob. See `battery_history::tests` / `settings::tests`
/// for proof this falls back instead of propagating the parse error.
pub fn load_or_default<T: serde::de::DeserializeOwned + Default>(path: &Path) -> T {
    std::fs::read_to_string(path).ok().and_then(|raw| serde_json::from_str(&raw).ok()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
    struct Sample {
        value: u32,
    }

    fn temp_path(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("vetra-persist-test-{name}-{}.json", std::process::id()))
    }

    #[test]
    fn atomic_write_then_load_round_trips() {
        let path = temp_path("roundtrip");
        atomic_write(&path, r#"{"value":42}"#).unwrap();
        let loaded: Sample = load_or_default(&path);
        assert_eq!(loaded, Sample { value: 42 });
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn load_or_default_falls_back_on_missing_file() {
        let path = temp_path("missing");
        let _ = std::fs::remove_file(&path);
        let loaded: Sample = load_or_default(&path);
        assert_eq!(loaded, Sample::default());
    }

    #[test]
    fn load_or_default_falls_back_on_corrupted_json() {
        let path = temp_path("corrupted");
        std::fs::write(&path, "{ this is not valid json").unwrap();
        let loaded: Sample = load_or_default(&path);
        assert_eq!(loaded, Sample::default());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn atomic_write_never_leaves_the_target_path_partially_written() {
        let path = temp_path("atomicity");
        atomic_write(&path, r#"{"value":1}"#).unwrap();
        atomic_write(&path, r#"{"value":2}"#).unwrap();
        // The .tmp sibling must not linger after a successful rename.
        assert!(!path.with_extension("json.tmp").exists());
        let loaded: Sample = load_or_default(&path);
        assert_eq!(loaded, Sample { value: 2 });
        let _ = std::fs::remove_file(&path);
    }
}
