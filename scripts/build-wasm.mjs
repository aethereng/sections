// The WebAssembly build the package ships: wasm-pack builds crates/aether-sections-wasm in release,
// for the web target, into pkg/ (committed) or the folder named. rustc writes the source paths of
// the dependencies into the module's panic messages; they are written relative to the cargo home,
// so the module does not carry the home folder of whoever built it. wasm-pack's own .gitignore in
// the output folder is removed, because pkg/ is committed.
//
//     node scripts/build-wasm.mjs [out-dir]      npm run build:wasm writes pkg/

import { spawnSync } from 'node:child_process';
import { rmSync } from 'node:fs';
import { homedir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

export const root = join(dirname(fileURLToPath(import.meta.url)), '..');

/** Builds the module into `outDir`; true when wasm-pack exits 0. */
export function buildWasm(outDir) {
  const cargoHome = process.env.CARGO_HOME ?? join(homedir(), '.cargo');
  const env = { ...process.env, CARGO_ENCODED_RUSTFLAGS: `--remap-path-prefix=${cargoHome}=cargo` };
  delete env.RUSTFLAGS;
  const args = ['build', '--release', '--target', 'web', '--out-dir', outDir];
  args.push('--out-name', 'aether_sections', '--no-pack', 'crates/aether-sections-wasm');
  const run = spawnSync('wasm-pack', args, { cwd: root, env, stdio: 'inherit' });
  if (run.error) console.error(`wasm-pack did not run: ${run.error.message}`);
  if (run.status !== 0) return false;
  rmSync(join(outDir, '.gitignore'), { force: true });
  return true;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const outDir = resolve(root, process.argv[2] ?? 'pkg');
  process.exit(buildWasm(outDir) ? 0 : 1);
}
