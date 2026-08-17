//! Server state

use std::sync::{Arc, Mutex};

use zkb_storage::Vault;

/// Shared application state
pub struct AppState {
    pub vault: Arc<Mutex<Vault>>,
}

impl AppState {
    pub fn new(vault: Vault) -> Self {
        Self {
            vault: Arc::new(Mutex::new(vault)),
        }
    }
}
