// The checks: check:fmt, check:clippy, check:size, check:notices and check:pkg, each run from package.json's own
// command and each run to its end whatever the one before it gave. The exit is 1 if any failed.
//
//     npm run check

import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const CHECKS = ['check:fmt', 'check:clippy', 'check:size', 'check:notices', 'check:pkg'];

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const scripts = JSON.parse(readFileSync(join(root, 'package.json'), 'utf8')).scripts;

const results = CHECKS.map((name) => {
  const command = scripts[name];
  if (!command) return [name, 'not in package.json'];
  console.log(`> ${name}: ${command}`);
  const run = spawnSync(command, { cwd: root, shell: true, stdio: 'inherit' });
  if (run.error) return [name, `did not run: ${run.error.message}`];
  return [name, run.status === 0 ? 'passed' : `failed (exit ${run.status ?? run.signal})`];
});

for (const [name, result] of results) console.log(`${name}: ${result}`);
process.exit(results.every(([, result]) => result === 'passed') ? 0 : 1);
