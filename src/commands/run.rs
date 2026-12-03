use crate::api::fetch_secrets;
use crate::config::{load_credentials, get_environment};
use crate::error_exit;
use clap::Command;
use std::process::Command as ProcessCommand;
use std::path::Path;

/// Run command implementation - injects secrets into process environment
pub fn handle(env_arg: Option<&str>, command: &[String]) {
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

    // Fetch secrets from Vault
    match fetch_secrets(&api_url, &token).await {
        Ok(secrets) => {
            // Build environment variable map
            let mut env_vars: std::collections::HashMap<String, String> = std::collections::HashMap::new();
            
            for secret in &secrets {
                env_vars.insert(secret.key.clone(), secret.value.clone());
            }

            // Build the command with injected environment
            let cmd_name = &command[0];
            let args = &command[1..];

            // Create the process command with environment
            let mut process_cmd = ProcessCommand::new(cmd_name);
            process_cmd.args(args);
            
            // Insert secrets as environment variables
            for (key, value) in &env_vars {
                process_cmd.env(key, value);
            }

            // Execute the command
            match process_cmd.status() {
                Ok(status) => {
                    println!(
                        "{}",
                        format!("▶️ Ran command: {} with {} injected secrets", 
                            command.join(" "), secrets.len()).fg("bright-green")
                    );
                    if !status.success() {
                        eprintln!(
                            "{}",
                            format!("⚠️ Command exited with code: {}", status.code().unwrap_or(-1)).fg("yellow")
                        );
                    }
                }
                Err(e) => error_exit(&format!("Failed to execute command: {}", e)),
            }
        }
        Err(e) => error_exit(&format!("Failed to fetch secrets: {}", e)),
    }
}

/// Get the clap Command definition for run
pub fn command() -> clap::Command {
    clap::Command::new("run")
        .about("Run command with injected secrets")
        .arg(clap::Arg::new("env")
            .short('e')
            .long("env")
            .help("Optional environment override"))
        .arg(clap::Arg::new("command")
            .required(true)
            .num_args(1..)
            .help("Command and arguments to run"))
}