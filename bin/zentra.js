#!/usr/bin/env node
const { spawnSync } = require("child_process");
const path = require("path");
const fs = require("fs");

const ext = process.platform === "win32" ? ".exe" : "";
const binName = `zentra-${process.platform}-${process.arch}${ext}`;
const binPath = path.join(__dirname, binName);

if (!fs.existsSync(binPath)) {
  console.error(`Binary tidak ditemukan untuk platform ini: ${binName}`);
  process.exit(1);
}

const result = spawnSync(binPath, process.argv.slice(2), { stdio: "inherit" });
if (result.error) {
  console.error(result.error.message);
  process.exit(1);
}
process.exit(result.status ?? 0);
