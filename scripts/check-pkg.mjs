// The pkg/ check: the module is built again from the working tree into target/pkg-check, and each
// file the build writes is compared byte for byte with the one committed under pkg/ at HEAD. A file
// that differs, a file only one side has, or a build that fails, fails the check. The module holds
// the compiler's commit and the source paths in its panic messages, written with the separators of
// the system that built it, so the comparison holds with the compiler rust-toolchain.toml names, on
// the operating system that built the committed pkg/.
//
//     node scripts/check-pkg.mjs        exit 1 names each file that differs

import { execFileSync } from 'node:child_process';
import { readdirSync, readFileSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { buildWasm, root } from './build-wasm.mjs';

const outDir = join(root, 'target', 'pkg-check');
rmSync(outDir, { recursive: true, force: true });
if (!buildWasm(outDir)) {
  console.error('check:pkg: the build failed');
  process.exit(1);
}

const git = (args) => execFileSync('git', args, { cwd: root, maxBuffer: 1 << 26 });
const committed = git(['ls-tree', '-z', '--name-only', 'HEAD', 'pkg/'])
  .toString('utf8')
  .split('\0')
  .filter((f) => f !== '')
  .map((f) => f.slice('pkg/'.length));
const built = readdirSync(outDir);

const failures = [];
for (const name of new Set([...committed, ...built])) {
  if (!committed.includes(name)) failures.push(`${name}: built, not committed`);
  else if (!built.includes(name)) failures.push(`${name}: committed, not built`);
  else if (!git(['cat-file', 'blob', `HEAD:pkg/${name}`]).equals(readFileSync(join(outDir, name)))) {
    failures.push(`${name}: the rebuilt bytes differ from the committed ones`);
  }
}
if (committed.length === 0) failures.push('pkg/: nothing committed at HEAD');

for (const failure of failures) console.error(`check:pkg: ${failure}`);
console.log(`check:pkg: ${built.length} files built, ${committed.length} committed, ${failures.length} differ`);
process.exit(failures.length === 0 ? 0 : 1);
