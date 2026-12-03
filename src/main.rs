use clap::{Parser, Subcommand};
use std::process;

use zentra_cli::{
    commands::{status, login, logout, init, pull, push, run},
    config::{load_credentials, save_credentials, load_project_config, save_project_config, remove_credentials, remove_project_config, is_authenticated},
    ui::{render_banner, render_header, render_dashboard_info},
    api::{check_connectivity, fetch_secrets, send_secrets},
};

#[derive(Parser)]
#[command(name = "zentra")]
#[command(about = "Zentra Vault CLI - Zero-Knowledge API Key & Secrets Manager", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Login with API token
    Login {
        /// API token to authenticate with
        #[arg(short, long)]
        token: String,

        /// Optional endpoint URL (overrides ZENTRA_API_URL env)
        #[arg(short, long)]
        url: Option<String>,
    },

    /// Logout and clear local session
    Logout,

    /// Initialize project connection
    Init {
        /// Project ID to link
        #[arg(short, long)]
        project_id: String,

        /// Optional environment (production/staging/development)
        #[arg(short, long, default_value = "development")]
        env: String,
    },

    /// Show status and connectivity
    Status,

    /// Pull secrets from Vault
    Pull {
        /// Optional environment override
        #[arg(short, long)]
        env: Option<String>,

        /// Output file (default: .env)
        #[arg(short, long, default_value = ".env")]
        output: String,
    },

    /// Push secrets to Vault
    Push {
        /// Optional environment override
        #[arg(short, long)]
        env: Option<String>,

        /// Input file (default: .env)
        #[arg(short, long, default_value = ".env")]
        file: String,
    },

    /// Run command with injected secrets
    Run {
        /// Optional environment override
        #[arg(short, long)]
        env: Option<String>,

        /// Command and arguments to run
        #[arg(required = true)]
        command: Vec<String>,
    },
}

fn main() {
    let cli = Cli::parse();

    // Render banner and header for top-level commands
    if cli.command.is_some() && !matches!(cli.command.as_ref().unwrap(), Commands::Login { .. } && !matches!(cli.command.as_ref().unwrap(), Commands::Logout) && !matches!(cli.command.as_ref().unwrap(), Commands::Status) {
        render_banner();
        render_header();
    }

    match cli.command {
        Some(Commands::Login { token, url }) => {
            login::handle(token, url.as_deref());
        }
        Some(Commands::Logout) => {
            logout::handle();
        }
        Some(Commands::Init { project_id, env }) => {
            init::handle(&project_id, &env);
        }
        Some(Commands::Status) => {
            status::handle();
        }
        Some(Commands::Pull { env, output }) => {
            pull::handle(env.as_deref(), &output);
        }
        Some(Commands::Push { env, file }) => {
            push::handle(env.as_deref(), &file);
        }
        Some(Commands::Run { env, command }) => {
            run::handle(env.as_deref(), &command);
        }
        None => {
            // No command shown, render dashboard
            render_banner();
            render_header();
            
            // Show dashboard info
            let api_url = std::env::var("ZENTRA_API_URL").unwrap_or_else(|_| "https://zentra-vault.vercel.app".to_string());
            let cred_path = crate::config::credentials_path().to_string_lossy().to_string();
            let authenticated = crate::config::is_authenticated();
            
            let project_info = crate::config::load_project_config();
            let project_id = project_info.ok().map(|p| p.project_id.as_str());
            let env_name = project_info.ok().map(|p| p.environment.as_str());
            
            render_dashboard_info(
                env!("CARGO_PKG_VERSION"),
                std::env::consts::OS,
                std::env::consts::ARCH,
                &api_url,
                authenticated,
                &cred_path,
                project_id,
                env_name,
            );
            
            // Check connectivity
            if let Err(e) = check_connectivity(&api_url) {
                eprintln!("{}", format!("Warning: Connectivity check failed: {}", e).fg("yellow"));
            }
        }
    }
}