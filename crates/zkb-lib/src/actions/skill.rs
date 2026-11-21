//! Claude Code skill install/uninstall actions.
//!
//! No vault required — skill state lives at the user level (`~/.claude/`).

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::Result;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct InstallSkillArgs {
    /// Reinstall even if the embedded checksum matches the installed manifest.
    #[serde(default)]
    pub force: bool,
    /// Override the install root. Default: `~/.claude/skills`.
    pub target_dir: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize)]
pub struct InstallSkillOutput {
    pub status: String,
    pub name: String,
    pub version: String,
    pub path: PathBuf,
    pub file_count: usize,
}

pub fn install_skill(args: InstallSkillArgs) -> Result<InstallSkillOutput> {
    let target = match args.target_dir {
        Some(p) => p,
        None => zkb_skills::claude_skills_dir()?,
    };
    let report = zkb_skills::install_skill(&target, args.force)?;
    Ok(InstallSkillOutput {
        status: match report.status {
            zkb_skills::InstallStatus::Installed => "installed",
            zkb_skills::InstallStatus::Updated => "updated",
            zkb_skills::InstallStatus::Reinstalled => "reinstalled",
            zkb_skills::InstallStatus::AlreadyInstalled => "already_installed",
        }
        .to_string(),
        name: report.name,
        version: report.version,
        path: report.path,
        file_count: report.file_count,
    })
}

pub fn uninstall_skill() -> Result<PathBuf> {
    Ok(zkb_skills::uninstall_skill()?)
}
