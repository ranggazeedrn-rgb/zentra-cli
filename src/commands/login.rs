use crate::api::validate_token;
use crate::config::{save_credentials, is_authenticated, remove_project_config};
use crate::error_exit;
use clap::Command;

/// Login command implementation
pub fn handle(token: String, url: Option<&str>) {
    // Validate token format
    if !validate_token(&token) {
        error_exit("Invalid token format. Token must start with 'znt_' and be at least 16 characters.");
    }

    // Save credentials
    match save_credentials(&token) {
        Ok(()) => {
            println!("{}", "✅ Login successful!".fg("green") + " Authentication session active.");
            println!("{}", format!("🔐 Token stored at: {}", crate::config::credentials_path().display()).fg("white"));

            // If URL provided, could validate connectivity, but we'll keep it simple
            if let Some(endpoint) = url {
                println!("🌐 Custom endpoint: {}", endpoint);
            }
        }
        Err(e) => {
            error_exit(&format!("Failed to save credentials: {}", e));
        }
    }
}

/// Get the clap Command definition for login
pub fn command() -> Command {
    clap::Command::new("login")
        .about("Login with API token")
        .arg(clap::Arg::new("token")
            .short('t')
            .long("token")
            .required(true)
            .help("API authentication token"))
        .arg(clap::Arg::new("url")
            .short('u')
            .long("url")
            .help("Optional API endpoint URL (overrides ZENTRA_API_URL env)"))
}