//! Tenant lifecycle actions (no Vault required — operate on the registry).

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::Result;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct TenantCreateArgs {
    pub name: String,
    pub description: Option<String>,
    pub root: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TenantCreateOutput {
    pub name: String,
    pub vault_path: PathBuf,
}

pub fn tenant_create(args: TenantCreateArgs) -> Result<TenantCreateOutput> {
    let root = zkb_storage::resolve_root(args.root.as_deref())?;
    let registry = zkb_storage::TenantRegistry::open(&root)?;
    let tenant = registry.create_tenant(&args.name, args.description.as_deref())?;
    let vault_path = registry.vault_path(&tenant.name);
    Ok(TenantCreateOutput {
        name: tenant.name,
        vault_path,
    })
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct TenantListArgs {
    pub root: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TenantRecord {
    pub name: String,
    pub description: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TenantListOutput {
    pub tenants: Vec<TenantRecord>,
}

pub fn tenant_list(args: TenantListArgs) -> Result<TenantListOutput> {
    let root = zkb_storage::resolve_root(args.root.as_deref())?;
    let registry = zkb_storage::TenantRegistry::open(&root)?;
    let tenants = registry
        .list_tenants()?
        .into_iter()
        .map(|t| TenantRecord {
            name: t.name,
            description: t.description,
            created_at: t.created_at,
        })
        .collect();
    Ok(TenantListOutput { tenants })
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct TenantDeleteArgs {
    pub name: String,
    #[serde(default)]
    pub force: bool,
    pub root: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TenantDeleteOutput {
    pub deleted: bool,
}

pub fn tenant_delete(args: TenantDeleteArgs) -> Result<TenantDeleteOutput> {
    let root = zkb_storage::resolve_root(args.root.as_deref())?;
    let registry = zkb_storage::TenantRegistry::open(&root)?;
    let deleted = registry.delete_tenant(&args.name, args.force)?;
    Ok(TenantDeleteOutput { deleted })
}
