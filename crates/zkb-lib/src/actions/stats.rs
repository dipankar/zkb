//! Vault statistics action — quick numeric snapshot of the KB.

use serde::Serialize;

use zkb_storage::vault::VaultStats;

use crate::{Result, Zkb};

#[derive(Debug, Clone, Serialize)]
pub struct StatsOutput {
    pub stats: VaultStats,
}

pub fn stats(vault: &zkb_storage::Vault) -> Result<StatsOutput> {
    let stats = vault.stats()?;
    Ok(StatsOutput { stats })
}
