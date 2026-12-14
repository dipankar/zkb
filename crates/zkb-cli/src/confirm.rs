//! Interactive confirmation helpers.

use std::io::IsTerminal;

use crate::error::CliError;

/// Refuse to prompt when stdin is not a terminal. Without this, a script or
/// agent that forgets `--force` would read EOF, print "Cancelled" and exit 0,
/// silently not doing what it asked for.
pub fn require_tty(command: &str) -> Result<(), CliError> {
    if std::io::stdin().is_terminal() {
        Ok(())
    } else {
        Err(CliError::usage(format!(
            "`zkb {command}` needs confirmation but stdin is not a terminal"
        ))
        .with_hint("pass --yes (or --force) to skip the prompt"))
    }
}
