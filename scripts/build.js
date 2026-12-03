/**
 * Build script for Zentra CLI
 * Automatically compiles Rust binary to bin/zentra-bin using release profile
 * Run via npm postinstall hook
 */

const { execSync } = require('child_process');
const fs = require('fs');
const path = require('path');

const targetDir = process.env.CARGO_TARGET_DIR || '/tmp/zentra-cli-target';
const binaryName = process.platform === 'win32' ? 'zentra-bin.exe' : 'zentra-bin';
const binarySrc = path.join(targetDir, 'release', binaryName);
const binaryDst = path.join(__dirname, '..', 'bin', binaryName);

// Ensure bin directory exists
const binDir = path.join(__dirname, '..', 'bin');
if (!fs.existsSync(binDir)) {
  fs.mkdirSync(binDir, { recursive: true });
}

// Check if binary already exists
if (fs.existsSync(binaryDst)) {
  console.log('✅ Rust binary already exists at', binaryDst);
  process.exit(0);
}

// Check if cargo is available
try {
  execSync('cargo --version', { stdio: 'ignore' });
} catch (e) {
  console.error('❌ Cargo not found. Please install Rust and Cargo.');
  console.error('   Visit: https://rustup.rs/');
  process.exit(1);
}

// Build Rust binary in release mode
console.log('🔨 Building Zentra CLI Rust binary...');
try {
  execSync(
    `CARGO_TARGET_DIR=${targetDir} cargo build --release`,
    {
      cwd: path.join(__dirname, '..'),
      stdio: 'inherit',
    }
  );
} catch (e) {
  console.error('❌ Failed to build Rust binary:', e.message);
  process.exit(1);
}

// Verify binary was created
if (!fs.existsSync(binarySrc)) {
  console.error('❌ Built binary not found at expected location:', binarySrc);
  process.exit(1);
}

// Copy/move binary to distribution location
try {
  // Use fs.copyFileSync or rename depending on platform
  if (fs.existsSync(binaryDst)) {
    fs.unlinkSync(binaryDst); // Remove existing if any
  }
  fs.copyFileSync(binarySrc, binaryDst);
  // Set executable permissions on Unix
  if (process.platform !== 'win32') {
    const fsSync = require('fs');
    const stat = fsSync.statSync(binaryDst);
    fsSync.chmodSync(binaryDst, '755');
  }
  console.log('✅ Binary installed to', binaryDst);
  console.log('🚀 Zentra CLI is ready to use!');
} catch (e) {
  console.error('❌ Failed to install binary:', e.message);
  process.exit(1);
}