use std::path::PathBuf;
use std::fs;
use owo-colors::OwoColorize;

const CREDENTIALS_DIR: &str = ".zentra";
const CREDENTIALS_FILE: &str = "credentials.json";
const CONFIG_FILE: &str = ".zentra.json";

/// Get the path to the credentials directory
pub fn credentials_dir() -> PathBuf {
    dirs::config_dir()
        .map(|dir| dir.join("zentra"))
        .unwrap_or_else(PathBuf::new)
}

/// Get the path to the credentials file
pub fn credentials_path() -> PathBuf {
    credentials_dir().join(CREDENTIALS_FILE)
}

/// Get the path to the config file
pub fn config_path() -> PathBuf {
    dirs::config_dir()
        .map(|dir| dir.join("zentra").join(CONFIG_FILE))
        .unwrap_or_else(|| PathBuf::from(CONFIG_FILE))
}

/// Load credentials from file
pub fn load_credentials() -> Result<String, String> {
    let path = credentials_path();
    if !path.exists() {
        return Err("No credentials file found. Run `zentra login` first.".to_string());
    }
    let data = fs::read_to_string(&path)
        .map_err(|e| format!("Failed to read credentials: {}", e))?;
    // Extract token from JSON
    let json: serde_json::Value = serde_json::from_str(&data)
        .map_err(|e| format!("Invalid credentials format: {}", e))?;
    let token = json.get("token")
        .ok_or_else(|| "Credentials file missing 'token' field".to_string())?
        .as_str()
        .ok_or_else(|| "Credentials token must be a string".to_string())?
        .to_string();
    Ok(token)
}

/// Save credentials to file with secure permissions
pub fn save_credentials(token: &str) -> Result<(), String> {
    let path = credentials_path();
    
    // Ensure parent directory exists
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create credentials directory: {}", e))?;
    }
    
    let json = serde_json::json!({ "token": token });
    let data = serde_json::to_string_pretty(&json)
        .map_err(|e| format!("Failed to serialize credentials: {}", e))?;
    
    // Write with secure permissions (0600 on Unix)
    #[cfg(unix)]
    {
        use std::os::unix::fs::FileExt;
        let mut file = fs::File::create_new(&path)
            .map_err(|e| format!("Failed to create credentials file: {}", e))?;
        file.write_all_data(data.as_bytes(), 0)
            .map_err(|e| format!("Failed to write credentials: {}", e))?;
        // Set permissions to 0600
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))
            .map_err(|e| format!("Failed to set permissions: {}", e))?;
    }
    
    #[cfg(not(unix))]
    {
        let _ = fs::write(&path, data);
    }
    
    Ok(())
}

/// Remove credentials file (logout)
pub fn remove_credentials() -> Result<(), String> {
    let path = credentials_path();
    if path.exists() {
        fs::remove_file(&path)
            .map_err(|e| format!("Failed to remove credentials: {}", e))?;
        Ok(())
    } else {
        Ok(()) // Already removed
    }
}

/// Check if user is authenticated
pub fn is_authenticated() -> bool {
    credentials_path().exists()
}

/// Load project config
pub fn load_project_config() -> Result<ProjectConfig, String> {
    let path = config_path();
    if !path.exists() {
        return Err("No project configuration found. Run `zentra init` first.".to_string());
    }
    let data = fs::read_to_string(&path)
        .map_err(|e| format!("Failed to read config: {}", e))?;
    let config: ProjectConfig = serde_json::from_str(&data)
        .map_err(|e| format!("Invalid config format: {}", e))?;
    Ok(config)
}

/// Project configuration structure
#[derive(Debug, serde::Deserialize, serde::Serialize)]
pub struct ProjectConfig {
    pub project_id: String,
    pub environment: String,
}

/// Save project config
pub fn save_project_config(project_id: &str, environment: &str) -> Result<(), String> {
    let path = config_path();
    
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create config directory: {}", e))?;
    }
    
    let config = ProjectConfig {
        project_id: project_id.to_string(),
        environment: environment.to_string(),
    };
    
    let data = serde_json::to_string_pretty(&config)
        .map_err(|e| format!("Failed to serialize config: {}", e))?;
    
    fs::write(&path, data)
        .map_err(|e| format!("Failed to write config: {}", e))?;
    
    Ok(())
}

/// Remove project config
pub fn remove_project_config() -> Result<(), String> {
    let path = config_path();
    if path.exists() {
        fs::remove_file(&path)
            .map_err(|e| format!("Failed to remove config: {}", e))?;
        Ok(())
    } else {
        Ok(())
    }
}