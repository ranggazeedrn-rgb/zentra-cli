use reqwest::Client;
use serde::{Serialize, Deserialize};
use std::time::Duration;

use crate::config::{load_credentials, save_credentials, remove_credentials, load_project_config, save_project_config, remove_project_config, is_authenticated};

/// API response structure for secrets
#[derive(Debug, Serialize, Deserialize)]
pub struct SecretsResponse {
    pub secrets: Vec<SecretEntry>,
    pub status: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SecretEntry {
    pub key: String,
    pub value: String,
    pub environment: String,
}

/// API response for push operation
#[derive(Debug, Serialize, Deserialize)]
pub struct PushResponse {
    pub success: bool,
    pub message: String,
    pub updated: usize,
}

/// Check connectivity to the Zentra Vault endpoint
pub async fn check_connectivity(api_url: &str) -> Result<(), String> {
    let client = Client::builder()
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(|e| format!("Failed to create HTTP client: {}", e))?;

    let url = format!("{}/health", api_url.trim_end_matches('/'));

    match client.get(&url).send().await {
        Ok(response) => {
            if response.status().is_success() {
                Ok("Connection successful".to_string())
            } else {
                Err(format!("Server returned status: {}", response.status()))
            }
        }
        Err(e) => {
            Err(format!("Connection failed: {}", e))
        }
    }
}

/// Fetch secrets from the Zentra Vault API
pub async fn fetch_secrets(api_url: &str, token: &str) -> Result<Vec<SecretEntry>, String> {
    let client = Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| format!("Failed to create HTTP client: {}", e))?;

    let url = format!("{}/secrets", api_url.trim_end_matches('/'));

    match client
        .get(&url)
        .header("Authorization", format!("Bearer {}", token))
        .header("Content-Type", "application/json")
        .send()
        .await
    {
        Ok(response) => {
            if response.status().is_success() {
                let body = response
                    .text()
                    .await
                    .map_err(|e| format!("Failed to read response: {}", e))?;
                let parsed: SecretsResponse = serde_json::from_str(&body)
                    .map_err(|e| format!("Failed to parse response: {}", e))?;
                Ok(parsed.secrets)
            } else {
                let status = response.status();
                let error_body = response
                    .text()
                    .await
                    .unwrap_or_default();
                Err(format!(
                    "API request failed ({}): {}",
                    status,
                    error_body
                ))
            }
        }
        Err(e) => {
            Err(format!("Request failed: {}", e))
        }
    }
}

/// Send secrets to the Zentra Vault API
pub async fn send_secrets(api_url: &str, token: &str, secrets: &[SecretEntry]) -> Result<PushResponse, String> {
    let client = Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| format!("Failed to create HTTP client: {}", e))?;

    let url = format!("{}/secrets", api_url.trim_end_matches('/'));

    let payload = serde_json::json!({ "secrets": secrets });

    match client
        .post(&url)
        .header("Authorization", format!("Bearer {}", token))
        .header("Content-Type", "application/json")
        .json(&payload)
        .send()
        .await
    {
        Ok(response) => {
            if response.status().is_success() {
                let body = response
                    .text()
                    .await
                    .map_err(|e| format!("Failed to read response: {}", e))?;
                let parsed: PushResponse = serde_json::from_str(&body)
                    .map_err(|e| format!("Failed to parse response: {}", e))?;
                Ok(parsed)
            } else {
                let status = response.status();
                let error_body = response
                    .text()
                    .await
                    .unwrap_or_default();
                Err(format!(
                    "API request failed ({}): {}",
                    status,
                    error_body
                ))
            }
        }
        Err(e) => {
            Err(format!("Request failed: {}", e))
        }
    }
}

/// Validate token format
pub fn validate_token(token: &str) -> bool {
    // Token should start with "znt_" and be at least 16 characters
    token.starts_with("znt_") && token.len() >= 16
}