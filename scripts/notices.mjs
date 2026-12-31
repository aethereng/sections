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

/** What a licence's own text says and no other's here. */
const SAYS = {
  MIT: 'Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files',
  'Unicode-3.0': 'UNICODE LICENSE V3',
};

/** The text of `licence` as the crate `p` ships it. */
function textOf(p, licence) {
  const folder = dirname(p.manifest_path);
  const files = readdirSync(folder).filter((f) => /^licen[cs]e/i.test(f)).sort();
  const texts = files.map((f) => readFileSync(join(folder, f), 'utf8').replace(/\r\n/g, '\n').trim());
  const own = SAYS[licence] && texts.find((t) => t.replace(/\s+/g, ' ').includes(SAYS[licence]));
  if (!own) throw new Error(`${p.name} ${p.version} ships no text of ${licence} (${p.license})`);
  return own;
}

/**
 * The licences that the crate `p` is taken under, one for each part that its own ask for together. Where a part is offered under
 * Apache-2.0, the licence of this repository, it is taken under that.
 */
const takenUnder = (p) =>
  p.license.split(' AND ').map((part) => {
    const offered = part.replace(/[()]/g, '').split(/ OR |\//).map((l) => l.trim());
    return ['Apache-2.0', 'MIT'].find((l) => offered.includes(l)) ?? offered[0];
  });
const line = (p) => `${p.name} ${p.version}, ${p.license}\n  ${p.repository}`;
const underApache = (p) => takenUnder(p).includes('Apache-2.0');
const otherTexts = (p) => takenUnder(p).filter((l) => l !== 'Apache-2.0');
const [apache, others] = [crates.filter(underApache), crates.filter((p) => otherTexts(p).length > 0)];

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
  'These are used, whole or in part, under another licence, each with its own notice:',
  ...others.flatMap((p) => ['', RULE, line(p), ...otherTexts(p).flatMap((l) => ['', textOf(p, l)])]),
  '',
].join('\n');

if (process.argv.includes('--check')) {
  const same = readFileSync(out, 'utf8').replace(/\r\n/g, '\n') === text;
  console.log(`check:notices: ${crates.length} crates, ${same ? 'as committed' : 'the file is another: npm run notices'}`);
  process.exit(same ? 0 : 1);
}
writeFileSync(out, text);
console.log(`${out}: ${apache.length} crates under Apache-2.0, ${others.length} with another notice`);
