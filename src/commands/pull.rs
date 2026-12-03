use crate::api::fetch_secrets;
use crate::config::{load_credentials, get_environment};
use crate::error_exit;
use clap::Command;
use std::path::Path;

/// Pull command implementation
pub fn handle(env_arg: Option<&str>, output_file: &str) {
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

    // Fetch secrets
    match fetch_secrets(&api_url, &token).await {
        Ok(secrets) => {
            // Write to output file
            let output_path = Path::new(&output_file);
            ensure_dir(output_path.parent().unwrap_or(Path::new(".")));

            let mut content = String::new();
            for secret in &secrets {
                content.push_str(&format!("{}=\n", secret.key));
            }

            if output_path.exists() {
                // Append or overwrite
                if let Some(parent) = output_path.parent() {
                    std::fs::create_dir_all(parent).ok();
                }
                std::fs::write(output_file, &content)
                    .map_err(|e| error_exit(&format!("Failed to write output: {}", e)))?;
            } else {
                std::fs::write(output_file, &content)
                    .map_err(|e| error_exit(&format!("Failed to write output: {}", e)))?;
            }

            println!(
                "{}",
                format!("🔓 Pulled {} secrets to {} (env: {})", secrets.len(), output_file, env).fg("cyan")
            );
        }
        Err(e) => error_exit(&format!("Failed to fetch secrets: {}", e)),
    }
}

/// Get the clap Command definition for pull
pub fn command() -> clap::Command {
    clap::Command::new("pull")
        .about("Pull secrets from Vault")
        .arg(clap::Arg::new("env")
            .short('e')
            .long("env")
            .help("Optional environment override"))
        .arg(clap::Arg::new("output")
            .short('o')
            .long("output")
            .default_value(".env")
            .help("Output file path (default: .env)"))
}