//! Template commands

use std::collections::HashMap;
use std::io::{self, Read};

use anyhow::Result;

use zkb_ops::crud::{CreateNoteRequest, NoteService};
use zkb_ops::templates::TemplateService;
use zkb_storage::Vault;

use crate::cli::TemplateCommands;
use crate::output::Output;

pub fn run(vault: &Vault, action: TemplateCommands, output: &Output) -> Result<()> {
    let service = TemplateService::new(vault);

    match action {
        TemplateCommands::List => {
            let templates = service.list()?;

            if output.is_json() {
                let data: Vec<_> = templates
                    .iter()
                    .map(|t| {
                        serde_json::json!({
                            "name": t.name,
                            "description": t.description,
                            "variables": t.variables
                        })
                    })
                    .collect();

                output.data(&data);
            } else {
                println!("Templates:\n");

                if templates.is_empty() {
                    println!("  No templates found.");
                } else {
                    for template in &templates {
                        print!("  {}", template.name);
                        if let Some(desc) = &template.description {
                            print!(" - {}", desc);
                        }
                        println!();

                        if !template.variables.is_empty() {
                            println!(
                                "    Variables: {}",
                                template.variables.join(", ")
                            );
                        }
                    }
                }
            }
        }

        TemplateCommands::Show { name } => {
            match service.get(&name)? {
                Some(template) => {
                    if output.is_json() {
                        output.data(&serde_json::json!({
                            "name": template.name,
                            "content": template.content,
                            "variables": template.variables,
                            "description": template.description
                        }));
                    } else {
                        println!("Template: {}\n", template.name);
                        if let Some(desc) = &template.description {
                            println!("Description: {}\n", desc);
                        }
                        if !template.variables.is_empty() {
                            println!("Variables: {}\n", template.variables.join(", "));
                        }
                        println!("{}", template.content);
                    }
                }
                None => {
                    output.error(&format!("Template not found: {}", name));
                }
            }
        }

        TemplateCommands::Create {
            name,
            content,
            stdin,
            description,
        } => {
            let content = if stdin {
                let mut buf = String::new();
                io::stdin().read_to_string(&mut buf)?;
                buf
            } else {
                content.unwrap_or_default()
            };

            let template = service.create(&name, &content, description.as_deref())?;

            if output.is_json() {
                output.data(&serde_json::json!({
                    "name": template.name,
                    "variables": template.variables
                }));
            } else {
                output.success(&format!("Created template: {}", template.name));
            }
        }

        TemplateCommands::Apply {
            template,
            title,
            var,
        } => {
            // Parse variable assignments
            let mut variables = HashMap::new();
            for v in var {
                if let Some((key, value)) = v.split_once('=') {
                    variables.insert(key.to_string(), value.to_string());
                }
            }

            let content = service.apply(&template, &title, &variables)?;

            // Create the note
            let note_service = NoteService::new(vault);
            let result = note_service.create(CreateNoteRequest {
                title: title.clone(),
                content,
                ..Default::default()
            })?;
            let note = result.note;

            if output.is_json() {
                output.data(&serde_json::json!({
                    "id": note.meta.id.to_string(),
                    "title": note.meta.title,
                    "slug": note.meta.slug.to_string()
                }));
            } else {
                output.success(&format!(
                    "Created note from template: {} ({})",
                    note.meta.title, note.meta.slug
                ));
            }
        }

        TemplateCommands::Delete { name } => {
            if service.delete(&name)? {
                output.success(&format!("Deleted template: {}", name));
            } else {
                output.error(&format!("Template not found: {}", name));
            }
        }
    }

    Ok(())
}
