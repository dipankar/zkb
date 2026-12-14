//! Quality scoring and discovery — the analytical layer over a zkb vault.
//!
//! - [`HealthService`] — quality score + per-rule violations (orphans, dead ends,
//!   stale fleeting, sourceless literature, atomicity, connectivity).
//! - [`SynthesisService`] — gaps, transitive connections, random walk, tag
//!   co-occurrence, dangling references.

#![cfg_attr(
    not(test),
    warn(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

pub mod error;
pub mod health;
pub mod synthesis;

pub use error::{SynthesisError, SynthesisResult};
pub use health::HealthService;
pub use synthesis::SynthesisService;
