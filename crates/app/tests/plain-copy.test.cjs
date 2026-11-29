// Run the pinned shared plain-copy tests (study-shell's plain-copy.js, which
// main.rs evaluates at start).
const { execFileSync } = require('node:child_process');
const { dirname, join, resolve } = require('node:path');

const { packages } = JSON.parse(execFileSync('cargo', ['metadata', '--locked', '--format-version', '1'], {
  cwd: resolve(__dirname, '../../..'), encoding: 'utf8', maxBuffer: 32 * 1024 * 1024,
}));
const shell = packages.find(dep => dep.name === 'study-shell');
if (!shell) throw new Error('study-shell is missing from the workspace lockfile');
require(join(dirname(shell.manifest_path), 'tests/plain-copy.cjs'));
