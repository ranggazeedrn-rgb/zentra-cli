use crate::config::{save_project_config, remove_project_config};
use crate::error_exit;
use clap::Command;

/// Init command implementation
pub fn handle(project_id: &str, env: &str) {
    // Validate environment
    if !["production", "staging", "development"].contains(&env) {
        error_exit(&format!("Invalid environment: {}. Must be one of: production, staging, development", env));
    }

    // Save project configuration
    match save_project_config(project_id, env) {
        Ok(()) => {
            println!(
                "{}",
                format!("✅ Project initialized: {} ({})", project_id, env).fg("green")
            );
            println!(
                "{}",
                format!("📁 Config stored at: {}", crate::config::config_path().display()).fg("white")
            );
        }
        Err(e) => {
            error_exit(&format!("Failed to save project config: {}", e));
        }
    }
}

/// Get the clap Command definition for init
pub fn command() -> clap::Command {
    clap::Command::new("init")
        .about("Initialize project connection")
        .arg(clap::Arg::new("project_id")
            .required(true)
            .help("Project ID to link"))
        .arg(clap::Arg::new("env")
            .short('e')
            .long("env")
            .default_value("development")
            .help("Environment (production/staging/development)"))
}