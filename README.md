# Zentra Vault CLI

**Zentra Vault CLI** - A modern, monokrom-themed command-line interface for managing API keys and secrets with zero-knowledge privacy.

![Zentra Cobalt](https://img.shields.io/badge/color-%234374E0.svg)
![Rust](https://img.shields.io/badge/powered%20by-Rust-orange)
![Version](https://img.shields.io/badge/version-0.1.0-blue)

## 📋 Table of Contents

- [Installation](#-installation)
- [Quick Start](#-quick-start)
- [Commands](#-commands)
- [Configuration](#-configuration)
- [Examples](#-examples)
- [License](#-license)

## 🚀 Installation

### Using npm (recommended)

```bash
npm install @ranggazeedrn/zentra-cli
```

After installation, the `zentra` command will be available. On first run, npm will automatically compile the Rust binary.

### Manual Rust Compilation

If you prefer to compile manually:

```bash
# Clone the repository
git clone https://github.com/ranggazeedrn/zentra-cli.git
cd zentra-cli

# Build with release profile
CARGO_TARGET_DIR=/tmp/zentra-cli-target cargo build --release

# Copy binary to bin directory
cp target/release/zentra-bin bin/zentra-bin
chmod +x bin/zentra-bin
```

### From Source

```bash
cargo install --path .
```

## ⚡ Quick Start

```bash
# Login with your API token
zentra login --token znt_your_token_here

# Check status
zentra status

# Initialize a project
zentra init --project proj_123 --env production

# Pull secrets
zentra pull --env production

# Push secrets
zentra push --env production --file .env

# Run a command with injected secrets
zentra run --env production -- echo $MY_SECRET
```

## 📜 Commands

### `zentra login`

Authenticate with your API token and store credentials locally.

```bash
zentra login --token znt_abc123def456
# Or with custom endpoint:
zentra login --token znt_abc123def456 --url https://my-vault.example.com
```

### `zentra logout`

Clear local authentication session.

```bash
zentra logout
```

### `zentra init`

Link your project folder with a Zentra Vault project.

```bash
zentra init --project proj_123 --env staging
```

### `zentra status`

Display dashboard with status, connectivity, and quick commands.

```bash
zentra status
```

### `zentra pull`

Fetch secrets from Vault and save to `.env` file.

```bash
zentra pull --env production --output .env.prod
```

### `zentra push`

Push local secrets to Vault.

```bash
zentra push --env production --file .env
```

### `zentra run`

Execute a command with secrets injected as environment variables (in-memory only).

```bash
zentra run --env production -- echo "MY_KEY=my_value"
```

## 🛠️ Configuration

### Credentials

Stored at `~/.config/zentra/credentials.json` with file permissions `0600` (Unix).

### Project Configuration

When you run `zentra init`, a `.zentra.json` file is created in your working directory:

```json
{
  "project_id": "proj_123",
  "environment": "production"
}
```

### Environment Variables

- `ZENTRA_API_URL` - Override default API endpoint (`https://zentra-vault.vercel.app`)

## 💡 Examples

### Full Workflow

```bash
# 1. Login
zentra login --token znt_your_secret_token_here

# 2. Initialize project
zentra init --project my-awesome-app --env production

# 3. Pull secrets
zentra pull --env production

# 4. Run command with secrets
zentra run --env production -- npm run dev

# 5. When done, logout
zentra logout
```

### Using with Existing .env File

```bash
# Add some vars to .env
echo "DATABASE_URL=postgres://localhost:mydb" >> .env
echo "API_KEY=sk_live_abc123" >> .env

# Push to Vault
zentra push --env production

# Pull to another environment
zentra pull --env staging
```

## 📦 Package Contents

When published to npm, the package includes:

- `bin/zentra.js` - Node.js wrapper script
- `scripts/build.js` - Automatic Rust binary builder
- `Cargo.toml` - Rust project configuration
- `src/` - Source code
- `README.md` - Documentation

## 🐛 Error Handling

All API and network errors are handled gracefully without panics. If an operation fails, you'll see a user-friendly message indicating what went wrong and how to fix it.

Common error scenarios:

- **Invalid token**: Token must start with `znt_` and be at least 16 characters
- **Not authenticated**: Run `zentra login` first
- **Connection failed**: Check `ZENTRA_API_URL` and network connectivity
- **File not found**: Ensure the specified file exists

## 🤝 License

This project is licensed under the MIT License.

## 📧 Contact

- GitHub: [@ranggazeedrn](https://github.com/ranggazeedrn)
- npm: `@ranggazeedrn/zentra-cli`