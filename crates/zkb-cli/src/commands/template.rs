//! Template commands.
//!
//! Resolves templates from two sources, with user templates shadowing built-ins
//! of the same name:
//!   1. User templates stored in the vault SQLite (`zkb_lib::zkb_notes::templates::TemplateService`).
//!   2. Built-in templates embedded in the binary (`zkb_templates`).

use std::collections::HashMap;
use std::io::{self, Read};

use anyhow::Result;

use zkb_lib::zkb_notes::crud::{CreateNoteRequest, NoteService};
use zkb_lib::zkb_notes::templates::TemplateService;
use zkb_lib::zkb_storage::Vault;

use crate::cli::TemplateCommands;
use crate::output::Output;

#[derive(Debug)]
struct ResolvedTemplate {
    name: String,
    description: Option<String>,
    variables: Vec<String>,
    body: String,
    source: zkb_lib::zkb_templates::TemplateSource,
}

fn resolve(service: &TemplateService<'_>, name: &str) -> Result<Option<ResolvedTemplate>> {
    if let Some(t) = service.get(name)? {
        return Ok(Some(ResolvedTemplate {
            name: t.name,
            description: t.description,
            variables: t.variables,
            body: t.content,
            source: zkb_lib::zkb_templates::TemplateSource::User,
        }));
    }
    if let Ok(t) = zkb_lib::zkb_templates::load_builtin(name) {
        return Ok(Some(ResolvedTemplate {
            name: t.meta.name.clone(),
            description: Some(t.meta.description.clone()),
            variables: if t.meta.variables.is_empty() {
                zkb_lib::zkb_templates::extract_variables(&t.body)
            } else {
                t.meta.variables.clone()
            },
            body: t.body,
            source: zkb_lib::zkb_templates::TemplateSource::Builtin,
        }));
    }
    Ok(None)
}

pub fn run(vault: &Vault, action: TemplateCommands, output: &Output) -> Result<()> {
    let service = TemplateService::new(vault);

    match action {
        TemplateCommands::List => {
            let user = service.list()?;
            let builtins = zkb_lib::zkb_templates::builtin_templates();
            let user_names: std::collections::HashSet<_> =
                user.iter().map(|t| t.name.clone()).collect();

            if output.is_json() {
                let mut data = Vec::new();
                for t in &user {
                    data.push(serde_json::json!({
                        "name": t.name,
                        "description": t.description,
                        "variables": t.variables,
                        "source": "user",
                    }));
                }
                for t in &builtins {
                    if user_names.contains(&t.meta.name) {
                        continue; // user shadows builtin
                    }
                    data.push(serde_json::json!({
                        "name": t.meta.name,
                        "description": t.meta.description,
                        "variables": t.meta.variables,
                        "source": "builtin",
                    }));
                }
                output.data(&data);
            } else {
                println!("Templates:\n");
                if user.is_empty() && builtins.is_empty() {
                    println!("  No templates found.");
                } else {
                    for t in &user {
                        print!("  {} (user)", t.name);
                        if let Some(d) = &t.description {
                            print!(" - {}", d);
                        }
                        println!();
                        if !t.variables.is_empty() {
                            println!("    Variables: {}", t.variables.join(", "));
                        }
                    }
                    for t in &builtins {
                        if user_names.contains(&t.meta.name) {
                            continue;
                        }
                        println!("  {} (builtin) - {}", t.meta.name, t.meta.description);
                        if !t.meta.variables.is_empty() {
                            println!("    Variables: {}", t.meta.variables.join(", "));
                        }
                    }
                }
            }
        }

        TemplateCommands::Show { name } => match resolve(&service, &name)? {
            Some(t) => {
                if output.is_json() {
                    output.data(&serde_json::json!({
                        "name": t.name,
                        "content": t.body,
                        "variables": t.variables,
                        "description": t.description,
                        "source": t.source.to_string(),
                    }));
                } else {
                    println!("Template: {} ({})\n", t.name, t.source);
                    if let Some(d) = &t.description {
                        println!("Description: {}\n", d);
                    }
                    if !t.variables.is_empty() {
                        println!("Variables: {}\n", t.variables.join(", "));
                    }
                    println!("{}", t.body);
                }
            }
            None => return Err(crate::error::CliError::not_found("template", &name).into()),
        },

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
                    "variables": template.variables,
                    "source": "user",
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
            let resolved = resolve(&service, &template)?
                .ok_or_else(|| crate::error::CliError::not_found("template", &template))?;

            let mut variables = HashMap::new();
            for v in var {
                if let Some((key, value)) = v.split_once('=') {
                    variables.insert(key.to_string(), value.to_string());
                }
            }

            let content = match resolved.source {
                zkb_lib::zkb_templates::TemplateSource::User => {
                    service.apply(&resolved.name, &title, &variables)?
                }
                zkb_lib::zkb_templates::TemplateSource::Builtin => {
                    let mut vars = zkb_lib::zkb_templates::TemplateVars::new(&title);
                    for (k, v) in &variables {
                        vars = vars.with(k, v);
                    }
                    let tpl = zkb_lib::zkb_templates::Template {
                        meta: zkb_lib::zkb_templates::TemplateMeta {
                            name: resolved.name.clone(),
                            description: resolved.description.clone().unwrap_or_default(),
                            note_type: None,
                            variables: resolved.variables.clone(),
                            tags: Vec::new(),
                        },
                        body: resolved.body.clone(),
                        source: zkb_lib::zkb_templates::TemplateSource::Builtin,
                    };
                    zkb_lib::zkb_templates::render(&tpl, &vars).body
                }
            };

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
                    "slug": note.meta.slug.to_string(),
                    "template_source": resolved.source.to_string(),
                }));
            } else {
                output.success(&format!(
                    "Created note from {} template: {} ({})",
                    resolved.source, note.meta.title, note.meta.slug
                ));
            }
        }

        TemplateCommands::Delete { name } => {
            if service.delete(&name)? {
                output.success(&format!("Deleted template: {}", name));
            } else {
                return Err(crate::error::CliError::not_found("template", &name).into());
            }
        }
    }

    Ok(())
}
