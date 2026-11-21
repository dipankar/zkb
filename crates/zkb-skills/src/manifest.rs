//! Skill manifest — installed-skill tracking with checksums and history.

use std::fs;
use std::path::{Path, PathBuf};

use chrono::Utc;
use serde::{Deserialize, Serialize};

use super::{Error, Result, Skill};

/// Manifest stored at `~/.claude/zkb-skills-manifest.toml`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SkillManifest {
    #[serde(default = "default_manifest_version")]
    pub version: String,
    #[serde(default)]
    pub updated_at: String,
    #[serde(default)]
    pub binary_version: String,
    #[serde(default)]
    pub skill: Option<InstalledSkill>,
}

fn default_manifest_version() -> String {
    "1.0".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledSkill {
    pub name: String,
    pub version: String,
    pub checksum: String,
    pub installed_at: String,
    pub updated_at: String,
    pub install_path: String,
    pub sync_state: SyncState,
    pub file_count: usize,
    #[serde(default)]
    pub history: Vec<HistoryEntry>,
}

/// Sync state between an installed skill and the embedded version.
///
/// Models a sub-state of the [`SkillInstall`] lifecycle (`NotInstalled →
/// Installing → Installed{ sync } → …`). The variants here describe the
/// `sync` slot when state is `Installed`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SyncState {
    /// Installed bytes match the embedded asset bytes.
    Synced,
    /// Embedded asset is newer than what's installed.
    OutOfDate,
    /// Installed file has been hand-edited (checksum diverged from manifest).
    Modified,
    /// Skill no longer present in the embedded asset bundle.
    Orphaned,
}

impl std::fmt::Display for SyncState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SyncState::Synced => write!(f, "synced"),
            SyncState::OutOfDate => write!(f, "outdated"),
            SyncState::Modified => write!(f, "modified"),
            SyncState::Orphaned => write!(f, "orphaned"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub action: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_version: Option<String>,
    pub to_version: String,
    pub checksum: String,
    pub timestamp: String,
}

impl SkillManifest {
    pub fn manifest_path() -> Result<PathBuf> {
        dirs::home_dir()
            .map(|h| h.join(".claude").join("zkb-skills-manifest.toml"))
            .ok_or(Error::NoHomeDir)
    }

    /// Load the manifest, returning `Default` when absent or unparseable.
    pub fn load() -> Self {
        let path = match Self::manifest_path() {
            Ok(p) => p,
            Err(_) => return Self::default(),
        };
        let content = match fs::read_to_string(&path) {
            Ok(c) => c,
            Err(_) => return Self::default(),
        };
        let mut manifest: Self = toml::from_str(&content).unwrap_or_default();
        if manifest.version.is_empty() {
            manifest.version = default_manifest_version();
        }
        manifest
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::manifest_path()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let content = toml::to_string_pretty(self)?;
        fs::write(&path, content)?;
        Ok(())
    }

    pub fn record_install(&mut self, skill: &Skill, install_path: &Path) {
        let now = Utc::now().to_rfc3339();
        let history = HistoryEntry {
            action: "installed".into(),
            from_version: None,
            to_version: skill.meta.version.clone(),
            checksum: skill.checksum.clone(),
            timestamp: now.clone(),
        };
        self.skill = Some(InstalledSkill {
            name: skill.meta.name.clone(),
            version: skill.meta.version.clone(),
            checksum: skill.checksum.clone(),
            installed_at: now.clone(),
            updated_at: now.clone(),
            install_path: install_path.display().to_string(),
            sync_state: SyncState::Synced,
            file_count: skill.files.len() + 1,
            history: vec![history],
        });
        self.updated_at = now;
        self.binary_version = env!("CARGO_PKG_VERSION").into();
    }

    pub fn record_update(&mut self, skill: &Skill) {
        if let Some(installed) = &mut self.skill {
            let now = Utc::now().to_rfc3339();
            installed.history.push(HistoryEntry {
                action: "updated".into(),
                from_version: Some(installed.version.clone()),
                to_version: skill.meta.version.clone(),
                checksum: skill.checksum.clone(),
                timestamp: now.clone(),
            });
            installed.version = skill.meta.version.clone();
            installed.checksum = skill.checksum.clone();
            installed.updated_at = now.clone();
            installed.sync_state = SyncState::Synced;
            installed.file_count = skill.files.len() + 1;
            self.updated_at = now;
            self.binary_version = env!("CARGO_PKG_VERSION").into();
        }
    }

    pub fn record_reinstall(&mut self, skill: &Skill) {
        if let Some(installed) = &mut self.skill {
            let now = Utc::now().to_rfc3339();
            installed.history.push(HistoryEntry {
                action: "reinstalled".into(),
                from_version: Some(installed.version.clone()),
                to_version: skill.meta.version.clone(),
                checksum: skill.checksum.clone(),
                timestamp: now.clone(),
            });
            installed.checksum = skill.checksum.clone();
            installed.updated_at = now.clone();
            installed.sync_state = SyncState::Synced;
            installed.file_count = skill.files.len() + 1;
            self.updated_at = now;
        }
    }

    /// Compare manifest + on-disk content to embedded asset and update `sync_state`.
    pub fn check_sync_state(&mut self, embedded: &Skill) {
        let installed_checksum = self.compute_installed_checksum();
        let manifest_checksum = self.skill.as_ref().map(|s| s.checksum.clone());

        let Some(installed) = &mut self.skill else { return };

        if installed.checksum == embedded.checksum {
            installed.sync_state = SyncState::Synced;
            return;
        }
        if let Some(actual) = installed_checksum {
            if actual == embedded.checksum {
                installed.checksum = actual;
                installed.sync_state = SyncState::Synced;
            } else if Some(&actual) == manifest_checksum.as_ref() {
                installed.sync_state = SyncState::OutOfDate;
            } else {
                installed.sync_state = SyncState::Modified;
            }
        } else {
            installed.sync_state = SyncState::OutOfDate;
        }
    }

    fn compute_installed_checksum(&self) -> Option<String> {
        let s = self.skill.as_ref()?;
        let install = PathBuf::from(&s.install_path);
        let skill_md_path = install.join("SKILL.md");
        if !skill_md_path.exists() {
            return None;
        }
        let skill_md = fs::read_to_string(&skill_md_path).ok()?;

        let mut files = std::collections::HashMap::new();
        let refs = install.join("references");
        if refs.exists() {
            if let Ok(entries) = fs::read_dir(&refs) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_file() {
                        if let (Some(name), Ok(content)) = (
                            path.file_name().and_then(|n| n.to_str()),
                            fs::read(&path),
                        ) {
                            files.insert(format!("references/{}", name), content);
                        }
                    }
                }
            }
        }
        Some(super::Skill::compute_checksum(&skill_md, &files))
    }

    pub fn remove_skill(&mut self) {
        self.skill = None;
        self.updated_at = Utc::now().to_rfc3339();
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn test_sync_state_display() {
        assert_eq!(SyncState::Synced.to_string(), "synced");
        assert_eq!(SyncState::OutOfDate.to_string(), "outdated");
        assert_eq!(SyncState::Modified.to_string(), "modified");
        assert_eq!(SyncState::Orphaned.to_string(), "orphaned");
    }

    #[test]
    fn test_manifest_serialization() {
        let mut m = SkillManifest::default();
        m.version = "1.0".into();
        m.updated_at = "2026-02-21T10:00:00Z".into();
        let toml_str = toml::to_string_pretty(&m).unwrap();
        assert!(toml_str.contains("version = \"1.0\""));
        let parsed: SkillManifest = toml::from_str(&toml_str).unwrap();
        assert_eq!(parsed.version, "1.0");
    }
}
