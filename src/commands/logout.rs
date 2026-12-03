use crate::config::remove_credentials;
use crate::error_exit;

/// Logout command implementation
pub fn handle() {
    match remove_credentials() {
        Ok(()) => {
            println!("{}", "👋 Logout successful!".fg("green") + " Session cleared.");
        }
        Err(e) => {
            error_exit(&format!("Failed to remove credentials: {}", e));
        }
    }
}

/// Get the clap Command definition for logout
pub fn command() -> clap::Command {
    clap::Command::new("logout")
        .about("Logout and clear local session")
}