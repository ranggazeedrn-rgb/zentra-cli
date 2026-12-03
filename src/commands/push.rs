use crate::api::send_secrets;
use crate::config::{load_credentials, get_environment};
use crate::error_exit;
use clap::Command;
use serde::Deserialize;
use std::path::Path;

/// Push command implementation
pub fn handle(env_arg: Option<&str>, file: &str) {
    // Get authentication token
    let token = match crate::config::load_credentials() {
        Ok(t) => t,
        Err(e) => error_exit(&format!("{}", e)),
    };

    // Get environment
    let env = match get_environment(env_arg) {
        Ok(e) => e,
        Err(e) => error_exit(&e),
    };

    // Get API URL
    let api_url = std::env::var("ZENTRA_API_URL")
        .unwrap_or_else(|_| "https://zentra-vault.vercel.app".to_string());

    // Read and parse the .env file
    let file_path = Path::new(file);
    if !file_path.exists() {
        error_exit(&format!("Input file not found: {}", file));
    }

    let content = std::fs::read_to_string(file_path)
        .map_err(|e| error_exit(&format!("Failed to read file: {}", e)))?;

    // Parse KEY=VALUE pairs, ignoring comments and blank lines
    let mut secrets = Vec::new();
    for line in content.lines() {
        let trimmed = line.trim();
        // Skip comments and empty lines
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        // Parse KEY=VALUE
        if let Some(pos) = trimmed.find('=') {
            let key = trimmed[..pos].trim().to_string();
            let value = trimmed[pos + 1..].trim().to_string();
            if !key.is_empty() {
                secrets.push(crate::api::SecretEntry {
                    key,
                    value,
                    environment: env.clone(),
                });
            }
        }
    }

    if secrets.is_empty() {
        error_exit("No valid KEY=VALUE pairs found in the input file.");
    }

    // Send secrets to API
    match send_secrets(&api_url, &token, &secrets).await {
        Ok(response) => {
            println!(
                "{}",
                format!("✅ Pushed {} secrets to Vault (updated: {})", secrets.len(), response.updated).fg("magenta")
            );
            if response.success {
                println!("{}", format!("📝 {}", response.message).fg("white"));
            } else {
                error_exit(&format!("Failed to push secrets: {}", response.message));
            }
        }
        Err(e) => error_exit(&format!("Failed to push secrets: {}", e)),
    }
}

/// Get the clap Command definition for push
pub fn command() -> clap::Command {
    clap::Command::new("push")
        .about("Push secrets to Vault")
        .arg(clap::Arg::new("env")
            .short('e')
            .long("env")
            .help("Optional environment override"))
        .arg(clap::Arg::new("file")
            .short('f')
            .long("file")
            .default_value(".env")
            .help("Input file path (default: .env)"))
}