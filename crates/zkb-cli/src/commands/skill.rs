//! Skill management commands — thin adapter over `zkb_skills`.

use std::path::PathBuf;

use anyhow::{Context, Result};

use crate::cli::SkillCommands;
use crate::output::{HumanOutput, Output};

pub fn run(action: SkillCommands, output: &Output) -> Result<()> {
    match action {
        SkillCommands::List => list_skill(output),
        SkillCommands::Install { force } => install_skill(force, output),
        SkillCommands::Uninstall => uninstall_skill(output),
        SkillCommands::Show { raw } => show_skill(raw, output),
        SkillCommands::Status => show_status(output),
        SkillCommands::Update => update_skill(output),
        SkillCommands::Export { output: out_dir } => export_skill(&out_dir, output),
    }
}

fn list_skill(output: &Output) -> Result<()> {
    let info = zkb_lib::zkb_skills::get_embedded_skill_info().context("loading embedded skill")?;
    let installed = zkb_lib::zkb_skills::is_skill_installed();
    let manifest = zkb_lib::zkb_skills::SkillManifest::load();
    let sync_state = manifest
        .skill
        .as_ref()
        .map(|s| s.sync_state.to_string())
        .unwrap_or_else(|| "not installed".to_string());
    let install_path = zkb_lib::zkb_skills::zkb_skill_path()
        .ok()
        .map(|p| p.display().to_string());

    if output.is_json() {
        output.data(&serde_json::json!({
            "name": info.name,
            "version": info.version,
            "description": info.description,
            "tags": info.tags,
            "checksum": info.checksum,
            "file_count": info.file_count,
            "installed": installed,
            "sync_state": sync_state,
            "install_path": install_path,
        }));
    } else {
        println!("zkb Skill\n");
        HumanOutput::stat("Name", &info.name);
        HumanOutput::stat("Version", &info.version);
        HumanOutput::stat("Description", &info.description);
        HumanOutput::stat("Tags", info.tags.join(", "));
        HumanOutput::stat("Files", format!("{} files", info.file_count));
        HumanOutput::stat("Checksum", &info.checksum[..16]);
        println!();
        HumanOutput::stat("Installed", if installed { "Yes" } else { "No" });
        HumanOutput::stat("Status", &sync_state);
        if let Some(p) = install_path {
            HumanOutput::stat("Path", p);
        }
    }

    Ok(())
}

/// Install the embedded zkb skill into `~/.claude/skills/zkb/`.
///
/// Public so the top-level `install-skill` command can dispatch here directly.
pub fn install_skill(force: bool, output: &Output) -> Result<()> {
    let target =
        zkb_lib::zkb_skills::claude_skills_dir().context("locating Claude skills directory")?;
    let report =
        zkb_lib::zkb_skills::install_skill(&target, force).context("installing embedded skill")?;

    if output.is_json() {
        output.data(&serde_json::json!({
            "status": match report.status {
                zkb_lib::zkb_skills::InstallStatus::Installed => "installed",
                zkb_lib::zkb_skills::InstallStatus::Updated => "updated",
                zkb_lib::zkb_skills::InstallStatus::Reinstalled => "reinstalled",
                zkb_lib::zkb_skills::InstallStatus::AlreadyInstalled => "already_installed",
            },
            "name": report.name,
            "version": report.version,
            "path": report.path.display().to_string(),
            "file_count": report.file_count,
        }));
    } else {
        match report.status {
            zkb_lib::zkb_skills::InstallStatus::AlreadyInstalled => {
                println!(
                    "Skill '{}' is already installed and up to date.",
                    report.name
                );
                println!("Use --force to reinstall.");
            }
            zkb_lib::zkb_skills::InstallStatus::Updated
            | zkb_lib::zkb_skills::InstallStatus::Reinstalled => {
                println!(
                    "Updated skill '{}' v{} at {}",
                    report.name,
                    report.version,
                    report.path.display()
                );
                println!("\nSkill is now available to Claude Code and other compatible AI tools.");
            }
            zkb_lib::zkb_skills::InstallStatus::Installed => {
                println!(
                    "Installed skill '{}' v{} to {}",
                    report.name,
                    report.version,
                    report.path.display()
                );
                println!("\nSkill is now available to Claude Code and other compatible AI tools.");
            }
        }
    }

    Ok(())
}

fn uninstall_skill(output: &Output) -> Result<()> {
    let path = zkb_lib::zkb_skills::uninstall_skill().context("uninstalling skill")?;
    if output.is_json() {
        output.data(&serde_json::json!({
            "status": "uninstalled",
            "path": path.display().to_string(),
        }));
    } else {
        println!("Uninstalled zkb skill from {}", path.display());
    }
    Ok(())
}

fn show_skill(raw: bool, output: &Output) -> Result<()> {
    let skill = zkb_lib::zkb_skills::load_embedded_skill().context("loading embedded skill")?;

    if raw {
        println!("{}", skill.skill_md);
        return Ok(());
    }

    if output.is_json() {
        output.data(&serde_json::json!({
            "name": skill.meta.name,
            "version": skill.meta.version,
            "description": skill.meta.description,
            "tags": skill.meta.tags,
            "checksum": skill.checksum,
            "files": skill.files.keys().collect::<Vec<_>>(),
            "skill_md_preview": skill.skill_md.chars().take(500).collect::<String>(),
        }));
    } else {
        println!("Skill: {}", skill.meta.name);
        println!("Version: {}", skill.meta.version);
        println!("Description: {}", skill.meta.description);
        println!("Checksum: {}", skill.checksum);
        if !skill.meta.tags.is_empty() {
            println!("Tags: {}", skill.meta.tags.join(", "));
        }
        if !skill.files.is_empty() {
            println!("\nIncluded files:");
            for path in skill.files.keys() {
                println!("  {}", path);
            }
        }
        println!("\nUse --raw to see full SKILL.md content.");
    }
    Ok(())
}

fn show_status(output: &Output) -> Result<()> {
    let skill = zkb_lib::zkb_skills::load_embedded_skill().context("loading embedded skill")?;
    let mut manifest = zkb_lib::zkb_skills::SkillManifest::load();
    manifest.check_sync_state(&skill);

    if output.is_json() {
        output.data(&serde_json::json!({
            "embedded": {
                "version": skill.meta.version,
                "checksum": skill.checksum,
            },
            "installed": manifest.skill.as_ref().map(|s| serde_json::json!({
                "version": s.version,
                "checksum": s.checksum,
                "sync_state": s.sync_state.to_string(),
                "installed_at": s.installed_at,
                "updated_at": s.updated_at,
                "history_count": s.history.len(),
            })),
        }));
    } else {
        println!("Skill Status\n");
        println!("Embedded:");
        HumanOutput::stat("  Version", &skill.meta.version);
        HumanOutput::stat("  Checksum", &skill.checksum[..16]);
        println!();

        if let Some(installed) = &manifest.skill {
            println!("Installed:");
            HumanOutput::stat("  Version", &installed.version);
            HumanOutput::stat("  Checksum", &installed.checksum[..16]);
            HumanOutput::stat("  Status", installed.sync_state.to_string());
            HumanOutput::stat("  Installed", &installed.installed_at);
            HumanOutput::stat("  Updated", &installed.updated_at);
            HumanOutput::stat("  History", format!("{} entries", installed.history.len()));

            println!();
            match installed.sync_state {
                zkb_lib::zkb_skills::SyncState::Synced => {
                    println!("Skill is in sync with embedded version.")
                }
                zkb_lib::zkb_skills::SyncState::OutOfDate => {
                    println!("Skill is outdated. Run 'zkb skill update' to update.");
                }
                zkb_lib::zkb_skills::SyncState::Modified => {
                    println!("Skill has been locally modified.");
                    println!("Run 'zkb skill install --force' to restore original.");
                }
                zkb_lib::zkb_skills::SyncState::Orphaned => {
                    println!("Skill is orphaned (removed from binary).");
                }
            }
        } else {
            println!("Installed: No");
            println!("\nRun 'zkb skill install' to install.");
        }
    }

    manifest.save().context("saving manifest")?;
    Ok(())
}

fn update_skill(output: &Output) -> Result<()> {
    let skill = zkb_lib::zkb_skills::load_embedded_skill().context("loading embedded skill")?;
    let mut manifest = zkb_lib::zkb_skills::SkillManifest::load();

    if manifest.skill.is_none() {
        return Err(anyhow::anyhow!(
            "Skill not installed. Run 'zkb skill install' first."
        ));
    }

    manifest.check_sync_state(&skill);
    let sync_state = manifest
        .skill
        .as_ref()
        .map(|s| s.sync_state.clone())
        .unwrap_or(zkb_lib::zkb_skills::SyncState::OutOfDate);

    match sync_state {
        zkb_lib::zkb_skills::SyncState::Synced => {
            if output.is_json() {
                output.data(&serde_json::json!({
                    "status": "up_to_date",
                    "message": "Skill is already up to date",
                }));
            } else {
                println!("Skill is already up to date.");
            }
            Ok(())
        }
        zkb_lib::zkb_skills::SyncState::OutOfDate | zkb_lib::zkb_skills::SyncState::Modified => {
            install_skill(true, output)
        }
        zkb_lib::zkb_skills::SyncState::Orphaned => {
            Err(anyhow::anyhow!("Skill is orphaned and cannot be updated."))
        }
    }
}

fn export_skill(out_dir: &PathBuf, output: &Output) -> Result<()> {
    let skill = zkb_lib::zkb_skills::load_embedded_skill().context("loading embedded skill")?;
    let path = zkb_lib::zkb_skills::export_skill(out_dir).context("exporting skill")?;

    if output.is_json() {
        output.data(&serde_json::json!({
            "status": "exported",
            "name": skill.meta.name,
            "path": path.display().to_string(),
            "file_count": skill.files.len() + 1,
        }));
    } else {
        println!("Exported skill '{}' to {}", skill.meta.name, path.display());
        println!("\nExported files:");
        println!("  SKILL.md");
        for path in skill.files.keys() {
            println!("  {}", path);
        }
    }
    Ok(())
}
