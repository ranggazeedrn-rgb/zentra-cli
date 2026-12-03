const { spawnSync } = require('child_process');
const path = require('path');

const platform = process.platform;
const arch = process.arch;
const ext = platform === 'win32' ? '.exe' : '';
const binaryPath = path.join(__dirname, `zentra-${platform}-${arch}${ext}`);

const args = process.argv.slice(2);
const child = spawnSync(binaryPath, args, { stdio: 'inherit' });

process.exit(child.status);