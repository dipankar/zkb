//! Skill management commands

use std::fs;
use std::path::PathBuf;

use anyhow::Result;

use crate::cli::SkillCommands;
use crate::output::{HumanOutput, Output};
use crate::skills::{
    self, claude_skills_dir, get_embedded_skill_info, is_skill_installed,
    load_embedded_skill, zkb_skill_path, SkillManifest, SyncState,
};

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
    let info = get_embedded_skill_info()
        .ok_or_else(|| anyhow::anyhow!("No embedded skill found"))?;

    let installed = is_skill_installed();
    let manifest = SkillManifest::load();
    let sync_state = manifest
        .skill
        .as_ref()
        .map(|s| s.sync_state.to_string())
        .unwrap_or_else(|| "not installed".to_string());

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
            "install_path": zkb_skill_path().map(|p| p.display().to_string()),
        }));
    } else {
        println!("zkb Skill\n");
        HumanOutput::stat("Name", &info.name);
        HumanOutput::stat("Version", &info.version);
        HumanOutput::stat("Description", &info.description);
        HumanOutput::stat("Tags", &info.tags.join(", "));
        HumanOutput::stat("Files", format!("{} files", info.file_count));
        HumanOutput::stat("Checksum", &info.checksum[..16]);
        println!();
        HumanOutput::stat(
            "Installed",
            if installed { "Yes" } else { "No" },
        );
        HumanOutput::stat("Status", &sync_state);
        if let Some(path) = zkb_skill_path() {
            HumanOutput::stat("Path", path.display());
        }
    }

    Ok(())
}

fn install_skill(force: bool, output: &Output) -> Result<()> {
    let skill = load_embedded_skill()
        .ok_or_else(|| anyhow::anyhow!("No embedded skill found"))?;

    let install_dir = claude_skills_dir()
        .ok_or_else(|| anyhow::anyhow!("Cannot determine Claude skills directory"))?;

    let skill_dir = install_dir.join(&skill.meta.name);

    // Load existing manifest
    let mut manifest = SkillManifest::load();

    // Check if already installed and up to date
    if !force {
        if let Some(ref installed) = manifest.skill {
            if installed.checksum == skill.checksum {
                if output.is_json() {
                    output.data(&serde_json::json!({
                        "status": "already_installed",
                        "message": "Skill is already up to date",
                        "version": skill.meta.version,
                    }));
                } else {
                    println!("Skill '{}' is already installed and up to date.", skill.meta.name);
                    println!("Use --force to reinstall.");
                }
                return Ok(());
            }
        }
    }

    // Create skill directory
    fs::create_dir_all(&skill_dir)?;

    // Write SKILL.md
    fs::write(skill_dir.join("SKILL.md"), &skill.skill_md)?;

    // Write additional files (references/, etc.)
    for (path, content) in &skill.files {
        let file_path = skill_dir.join(path);
        if let Some(parent) = file_path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(file_path, content)?;
    }

    // Update manifest
    let was_installed = manifest.skill.is_some();
    if was_installed {
        if force {
            manifest.record_reinstall(&skill);
        } else {
            manifest.record_update(&skill);
        }
    } else {
        manifest.record_install(&skill, &skill_dir);
    }
    manifest.save()?;

    if output.is_json() {
        output.data(&serde_json::json!({
            "status": if was_installed { "updated" } else { "installed" },
            "name": skill.meta.name,
            "version": skill.meta.version,
            "path": skill_dir.display().to_string(),
            "file_count": skill.files.len() + 1,
        }));
    } else {
        if was_installed {
            println!(
                "Updated skill '{}' v{} at {}",
                skill.meta.name,
                skill.meta.version,
                skill_dir.display()
            );
        } else {
            println!(
                "Installed skill '{}' v{} to {}",
                skill.meta.name,
                skill.meta.version,
                skill_dir.display()
            );
        }
        println!("\nSkill is now available to Claude Code and other compatible AI tools.");
    }

    Ok(())
}

fn uninstall_skill(output: &Output) -> Result<()> {
    let mut manifest = SkillManifest::load();

    let skill_path = manifest
        .skill
        .as_ref()
        .map(|s| PathBuf::from(&s.install_path))
        .or_else(zkb_skill_path)
        .ok_or_else(|| anyhow::anyhow!("Skill not installed"))?;

    if !skill_path.exists() {
        return Err(anyhow::anyhow!("Skill directory not found: {}", skill_path.display()));
    }

    // Remove skill directory
    fs::remove_dir_all(&skill_path)?;

    // Update manifest
    manifest.remove_skill();
    manifest.save()?;

    if output.is_json() {
        output.data(&serde_json::json!({
            "status": "uninstalled",
            "path": skill_path.display().to_string(),
        }));
    } else {
        println!("Uninstalled zkb skill from {}", skill_path.display());
    }

    Ok(())
}

fn show_skill(raw: bool, output: &Output) -> Result<()> {
    let skill = load_embedded_skill()
        .ok_or_else(|| anyhow::anyhow!("No embedded skill found"))?;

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
    let skill = load_embedded_skill()
        .ok_or_else(|| anyhow::anyhow!("No embedded skill found"))?;

    let mut manifest = SkillManifest::load();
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

        if let Some(ref installed) = manifest.skill {
            println!("Installed:");
            HumanOutput::stat("  Version", &installed.version);
            HumanOutput::stat("  Checksum", &installed.checksum[..16]);
            HumanOutput::stat("  Status", &installed.sync_state.to_string());
            HumanOutput::stat("  Installed", &installed.installed_at);
            HumanOutput::stat("  Updated", &installed.updated_at);
            HumanOutput::stat("  History", format!("{} entries", installed.history.len()));

            println!();
            match installed.sync_state {
                SyncState::Synced => {
                    println!("Skill is in sync with embedded version.");
                }
                SyncState::OutOfDate => {
                    println!("Skill is outdated. Run 'zkb skill update' to update.");
                }
                SyncState::Modified => {
                    println!("Skill has been locally modified.");
                    println!("Run 'zkb skill install --force' to restore original.");
                }
                SyncState::Orphaned => {
                    println!("Skill is orphaned (removed from binary).");
                }
            }
        } else {
            println!("Installed: No");
            println!("\nRun 'zkb skill install' to install.");
        }
    }

    // Save updated manifest with sync state
    manifest.save()?;

    Ok(())
}

fn update_skill(output: &Output) -> Result<()> {
    let skill = load_embedded_skill()
        .ok_or_else(|| anyhow::anyhow!("No embedded skill found"))?;

    let mut manifest = SkillManifest::load();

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
        .unwrap_or(SyncState::OutOfDate);

    match sync_state {
        SyncState::Synced => {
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
        SyncState::OutOfDate | SyncState::Modified => {
            // Perform the update
            install_skill(true, output)
        }
        SyncState::Orphaned => {
            Err(anyhow::anyhow!(
                "Skill is orphaned and cannot be updated."
            ))
        }
    }
}

fn export_skill(out_dir: &PathBuf, output: &Output) -> Result<()> {
    let skill = load_embedded_skill()
        .ok_or_else(|| anyhow::anyhow!("No embedded skill found"))?;

    let skill_dir = out_dir.join(&skill.meta.name);
    fs::create_dir_all(&skill_dir)?;

    // Write SKILL.md
    fs::write(skill_dir.join("SKILL.md"), &skill.skill_md)?;

    // Write additional files
    for (path, content) in &skill.files {
        let file_path = skill_dir.join(path);
        if let Some(parent) = file_path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(file_path, content)?;
    }

    if output.is_json() {
        output.data(&serde_json::json!({
            "status": "exported",
            "name": skill.meta.name,
            "path": skill_dir.display().to_string(),
            "file_count": skill.files.len() + 1,
        }));
    } else {
        println!("Exported skill '{}' to {}", skill.meta.name, skill_dir.display());
        println!("\nExported files:");
        println!("  SKILL.md");
        for path in skill.files.keys() {
            println!("  {}", path);
        }
    }

    Ok(())
}
