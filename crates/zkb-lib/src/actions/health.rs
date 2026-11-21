//! Health check action.

use serde::{Deserialize, Serialize};

use zkb_core::metrics::HealthReport;
use zkb_synthesis::health::HealthService;

use crate::{Result, Zkb};

#[derive(Debug, Clone, Default, Deserialize)]
pub struct HealthArgs {
    /// If true, return only the score (cheaper).
    #[serde(default)]
    pub score_only: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct HealthOutput {
    pub score: u32,
    /// `None` when `score_only` was set.
    pub report: Option<HealthReport>,
}

pub fn health(vault: &zkb_storage::Vault, args: HealthArgs) -> Result<HealthOutput> {
    let svc = HealthService::new(vault);
    if args.score_only {
        return Ok(HealthOutput {
            score: svc.health_score()?,
            report: None,
        });
    }
    let report = svc.check_all()?;
    let score = report.score;
    Ok(HealthOutput {
        score,
        report: Some(report),
    })
}
