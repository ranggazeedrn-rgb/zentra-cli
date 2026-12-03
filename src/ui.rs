use owo-colors::OwoColorize;

/// Render the Zentra Double-Rail Z logo in Zentra Cobalt color
pub fn render_banner() {
    // Double-Rail Z logo in monokrm style
    let logo_lines: &[&str] = &[
        "   ▄▄▄▄▄▄▄▄▄▄▄   ",
        "   █░░░░░░░░░░█   ",
        "   █░░░████░░█   ",
        "   █░░░█░█░░█   ",
        "   █░░░█░█░░█   ",
        "   █░░░█░█░░█   ",
        "   █░░░█░█░░█   ",
        "   █░░░█░█░░█   ",
        "   █░░░█░█░░█   ",
        "   █░░░████░░█   ",
        "   █░░░░░░░░░░█   ",
        "   ▀▀▀▀▀▀▀▀▀▀▀   ",
    ];

    // Print logo in Zentra Cobalt (#4374E0 = RGB 67, 116, 224)
    for line in logo_lines {
        // Render each line in cobalt blue using owo-colors
        let colored = line.owo_colorize("#4374E0");
        println!("{}", colored);
    }
}

/// Render the header after the logo
pub fn render_header() {
    println!(
        "{} {}",
        "ZENTRA VAULT CLI".bold().fg("#4374E0"),
        "v0.1.0".dim()
    );
    println!("{}", "Zero-Knowledge API Key & Secrets Manager".dim());
}

/// Render dashboard info panel
pub fn render_dashboard_info(
    cli_version: &str,
    os: &str,
    arch: &str,
    api_url: &str,
    authenticated: bool,
    credential_path: &str,
    project_id: Option<&str>,
    env: Option<&str>,
) {
    println!();
    // Info panel border
    println!("{}", "╭─────────────────────────────────────────╮".fg("#4374E0"));
    println!(
        "{}",
        "│".fg("#4374E0") + " ".fg("#4374E0") + format!(
            "{} {} {}",
            "CLI Version".bold(),
            cli_version,
            "Platform".bold()
        )
        .fg("white")
    );
    println!(
        "{} {} {} {}",
        "│".fg("white"),
        "OS".bold().fg("white"),
        ":".fg("white"),
        os.fg("white")
    );
    println!(
        "{} {} {} {}",
        "│".fg("white"),
        "Arch".bold().fg("white"),
        ":".fg("white"),
        arch.fg("white")
    );
    println!(
        "{}",
        "│".fg("#4374E0") + " ".fg("#4374E0") + format!(
            "{} {}",
            "Vault Endpoint".bold(),
            api_url
        )
        .fg("white")
    );
    println!(
        "{}",
        "│".fg("#4374E0") + " ".fg("#4374E0") + format!(
            "{} {}",
            "Auth Session".bold(),
            if authenticated {
                format!("Authenticated (token: znt_****)").fg("green")
            } else {
                "Not authenticated".fg("red")
            }
        )
        .fg("white")
    );
    println!(
        "{} {}",
        "│".fg("#4374E0"),
        format!("Credential: {}", credential_path).fg("white")
    );
    if let Some(pid) = project_id {
        println!(
            "{} {} {}",
            "│".fg("#4374E0"),
            "Linked Project".bold(),
            format!("{} ({})", pid, env.unwrap_or("default")).fg("white")
        );
    }
    println!(
        "{}",
        "│".fg("#4374E0") + " ".fg("#4374E0") + "Quick Commands".bold().fg("white")
    );
    println!("{}", "╰─────────────────────────────────────────╯".fg("#4374E0"));
    println!();

    // Quick commands table
    println!(
        "{} {}",
        "┌─────────────────┬─────────────────────────────┐".fg("#4374E0")
    );
    println!(
        "{} {} {} {}",
        "│".fg("#4374E0"),
        "Command".bold().fg("white"),
        "".fg("#4374E0"),
        "Description".bold().fg("white")
    );
    println!(
        "{} {} {} {}",
        "├─────────────────┼─────────────────────────────┤".fg("#4374E0")
    );
    println!(
        "{} {} {} {}",
        "│".fg("white"),
        "status".fg("yellow"),
        "".fg("white"),
        "Show status and connectivity".fg("white")
    );
    println!(
        "{} {} {} {}",
        "│".fg("white"),
        "login".fg("green"),
        "".fg("white"),
        "Login with API token".fg("white")
    );
    println!(
        "{} {} {} {}",
        "│".fg("white"),
        "logout".fg("red"),
        "".fg("white"),
        "Logout and clear session".fg("white")
    );
    println!(
        "{} {} {} {}",
        "│".fg("white"),
        "init".fg("blue"),
        "".fg("white"),
        "Initialize project connection".fg("white")
    );
    println!(
        "{} {} {} {}",
        "│".fg("white"),
        "pull".fg("cyan"),
        "".fg("white"),
        "Pull secrets from Vault".fg("white")
    );
    println!(
        "{} {} {} {}",
        "│".fg("white"),
        "push".fg("magenta"),
        "".fg("white"),
        "Push secrets to Vault".fg("white")
    );
    println!(
        "{} {} {} {}",
        "│".fg("white"),
        "run".fg("bright-green"),
        "".fg("white),
        "Run command with injected secrets".fg("white")
    );
    println!(
        "{} {} {} {}",
        "│".fg("#4374E0"),
        "└─────────────────┴─────────────────────────────┘".fg("#4374E0")
    );
}