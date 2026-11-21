//! Template list / apply actions. Resolves user templates from the vault SQLite,
//! falling back to embedded built-ins.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use zkb_notes::crud::{CreateNoteRequest, NoteService};
use zkb_notes::templates::TemplateService;

use crate::actions::note::NoteCreateOutput;
use crate::{Error, Result, Zkb};

#[derive(Debug, Clone, Serialize)]
pub struct TemplateRecord {
    pub name: String,
    pub description: Option<String>,
    pub variables: Vec<String>,
    /// `"user"` or `"builtin"`.
    pub source: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TemplateListOutput {
    pub templates: Vec<TemplateRecord>,
}

/// List templates: user-stored templates first, then built-ins not shadowed by a user template.
pub fn template_list(vault: &zkb_storage::Vault) -> Result<TemplateListOutput> {
    let user = TemplateService::new(vault).list()?;
    let user_names: std::collections::HashSet<String> =
        user.iter().map(|t| t.name.clone()).collect();
    let builtins = zkb_templates::builtin_templates();

    let mut out: Vec<TemplateRecord> = user
        .into_iter()
        .map(|t| TemplateRecord {
            name: t.name,
            description: t.description,
            variables: t.variables,
            source: "user".into(),
        })
        .collect();

    for t in builtins {
        if user_names.contains(&t.meta.name) {
            continue;
        }
        let variables = if t.meta.variables.is_empty() {
            zkb_templates::extract_variables(&t.body)
        } else {
            t.meta.variables.clone()
        };
        out.push(TemplateRecord {
            name: t.meta.name,
            description: Some(t.meta.description),
            variables,
            source: "builtin".into(),
        });
    }

    Ok(TemplateListOutput { templates: out })
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct TemplateApplyArgs {
    pub template: String,
    pub title: String,
    /// Variable bindings, applied after built-in `{{title}}`/`{{date}}`/etc.
    #[serde(default)]
    pub vars: HashMap<String, String>,
    /// Override the note type when creating the resulting note. If unset, the
    /// template's `note_type` (or the default `permanent`) is used.
    pub note_type: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TemplateApplyOutput {
    pub note: NoteCreateOutput,
    /// `"user"` or `"builtin"`.
    pub template_source: String,
}

/// Render a template and create a note in one shot. The agent's go-to entry point.
pub fn template_apply(vault: &zkb_storage::Vault, args: TemplateApplyArgs) -> Result<TemplateApplyOutput> {
    let svc = TemplateService::new(vault);

    // 1. Try user template; fall back to built-in.
    let (content, source, note_type_hint) = if let Some(_t) = svc.get(&args.template)? {
        let content = svc.apply(&args.template, &args.title, &args.vars)?;
        (content, "user".to_string(), None::<String>)
    } else {
        let tpl = zkb_templates::load_builtin(&args.template).map_err(|_| {
            Error::TemplateNotFound {
                name: args.template.clone(),
            }
        })?;
        let mut vars = zkb_templates::TemplateVars::new(args.title.clone());
        for (k, v) in &args.vars {
            vars = vars.with(k, v);
        }
        let rendered = zkb_templates::render(&tpl, &vars);
        (
            rendered.body,
            "builtin".to_string(),
            tpl.meta.note_type.clone(),
        )
    };

    let note_type = args
        .note_type
        .or(note_type_hint)
        .as_deref()
        .map(parse_note_type)
        .transpose()?
        .unwrap_or(zkb_core::NoteType::Permanent);

    let result = NoteService::new(vault).create(CreateNoteRequest {
        title: args.title.clone(),
        content,
        note_type,
        ..Default::default()
    })?;

    Ok(TemplateApplyOutput {
        note: NoteCreateOutput {
            id: result.note.meta.id.to_string(),
            slug: result.note.meta.slug.to_string(),
            title: result.note.meta.title,
            note_type: result.note.meta.note_type.to_string(),
            warnings: result.warnings.iter().map(|w| w.message()).collect(),
        },
        template_source: source,
    })
}

fn parse_note_type(s: &str) -> Result<zkb_core::NoteType> {
    match s.to_ascii_lowercase().as_str() {
        "permanent" => Ok(zkb_core::NoteType::Permanent),
        "fleeting" => Ok(zkb_core::NoteType::Fleeting),
        "literature" => Ok(zkb_core::NoteType::Literature),
        "structure" => Ok(zkb_core::NoteType::Structure),
        other => Err(Error::Notes(zkb_notes::NotesError::InvalidInput(format!(
            "unknown note_type: {}",
            other
        )))),
    }
}
