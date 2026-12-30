// THIRD-PARTY-NOTICES.txt: the crates of other authors that pkg/aether_sections_bg.wasm holds, with their licences. The list is
// what cargo links for the module's target, and each text is the one the crate ships.
//
//     node scripts/notices.mjs            writes the file
//     node scripts/notices.mjs --check    exit 1 where the committed file is another

import { execFileSync } from 'node:child_process';
import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const out = join(root, 'THIRD-PARTY-NOTICES.txt');
const cargo = (...args) => execFileSync('cargo', args, { cwd: root, encoding: 'utf8', maxBuffer: 1 << 28 });
const RULE = '-'.repeat(80);

const linked = cargo(
  ...['tree', '--locked', '-p', 'aether-sections-wasm', '--target', 'wasm32-unknown-unknown'],
  ...['-e', 'normal,no-proc-macro', '--prefix', 'none', '--format', '{p}'],
);
const names = new Set(
  linked.split(/\r?\n/).flatMap((line) => line.match(/^(\S+) v(\S+)/)?.slice(1).join(' ') ?? []),
);
const { packages, workspace_members } = JSON.parse(cargo('metadata', '--locked', '--format-version', '1'));
const crates = packages
  .filter((p) => names.has(`${p.name} ${p.version}`) && !workspace_members.includes(p.id))
  .sort((a, b) => (a.name < b.name ? -1 : 1));

/** The text of the MIT licence as the crate `p` ships it. */
function mit(p) {
  const folder = dirname(p.manifest_path);
  const files = readdirSync(folder).filter((f) => /^licen[cs]e/i.test(f)).sort();
  const texts = files.map((f) => readFileSync(join(folder, f), 'utf8').replace(/\r\n/g, '\n').trim());
  const own = texts.find((t) => t.replace(/\s+/g, ' ').includes('Permission is hereby granted, free of charge'));
  if (!own) throw new Error(`${p.name} ${p.version} ships no MIT text (${p.license})`);
  return own;
}

const line = (p) => `${p.name} ${p.version}, ${p.license}\n  ${p.repository}`;
// a crate that is offered under Apache-2.0 on its own is taken under it, the licence of this repository
const underApache = (p) => p.license.split(/ OR |\//).some((l) => l.trim() === 'Apache-2.0');
const [apache, others] = [crates.filter(underApache), crates.filter((p) => !underApache(p))];

const text = [
  'The WebAssembly module of this repository, pkg/aether_sections_bg.wasm, is built from the',
  'crates below beside its own source.',
  '',
  'These are used under the Apache License, Version 2.0, whose text is in LICENSE:',
  '',
  ...apache.map(line),
  'The Rust standard library, MIT OR Apache-2.0',
  '  https://github.com/rust-lang/rust',
  '',
  'These are used under the MIT licence, each with its own notice:',
  ...others.flatMap((p) => ['', RULE, line(p), '', mit(p)]),
  '',
].join('\n');

if (process.argv.includes('--check')) {
  const same = readFileSync(out, 'utf8').replace(/\r\n/g, '\n') === text;
  console.log(`check:notices: ${crates.length} crates, ${same ? 'as committed' : 'the file is another: npm run notices'}`);
  process.exit(same ? 0 : 1);
}
writeFileSync(out, text);
console.log(`${out}: ${apache.length} crates under Apache-2.0, ${others.length} under MIT`);
