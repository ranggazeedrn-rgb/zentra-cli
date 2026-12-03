//! CLI command implementations for Zentra Vault CLI

pub mod login;
pub mod logout;
pub mod init;
pub mod status;
pub mod pull;
pub mod push;
pub mod run;

use crate::api::{fetch_secrets, send_secrets, validate_token};
use crate::config::{load_credentials, save_credentials, load_project_config, save_project_config, is_authenticated, remove_credentials, remove_project_config};
use crate::ui::{render_dashboard_info, render_banner, render_header};
use clap::Command;
use serde::Deserialize;
use std::process::Command as ProcessCommand;
use std::path::Path;

/// Get the current project configuration
pub fn get_project_config() -> Result<crate::config::ProjectConfig, String> {
    crate::config::load_project_config()
}

/// Check if user is authenticated and return the token
pub fn get_auth_token() -> Result<String, String> {
    let token = crate::config::load_credentials()?;
    if !crate::api::validate_token(&token) {
        return Err("Invalid token format in credentials".to_string());
    }
    Ok(token)
}

/// Extract environment from args or project config
pub fn get_environment(env_arg: Option<&str>) -> Result<String, String> {
    if let Some(env) = env_arg {
        if matches!(env, "production" | "staging" | "development") {
            Ok(env.to_string())
        } else {
            Err(format!("Invalid environment: {}. Must be one of: production, staging, development", env))
        }
    } else {
        // Try to get from project config
        match crate::config::load_project_config() {
            Ok(config) => Ok(config.environment.clone()),
            Err(_) => Ok("development".to_string()),
        }
    }
}

/// Create directory if it doesn't exist
pub fn ensure_dir(path: &std::path::Path) -> Result<(), String> {
    if !path.exists() {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create directory: {}", e))?;
        }
    }
    Ok(())
}

/// Print error message and exit with code 1
pub fn error_exit(msg: &str) -> ! {
    eprintln!("{}", msg.fg("red"));
    process::exit(1);
}