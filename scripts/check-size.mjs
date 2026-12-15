// The size check: every tracked source file (.rs, .py, .mjs, .ts, .sh) is read and its lines
// counted. A file over 1,000 lines fails the check; one over 500 is named. catalogue/ and vectors/
// hold data and are not read.
//
//     node scripts/check-size.mjs        exit 1 names each file over the limit

import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const LIMIT = 1000;
const NAMED = 500;
const SOURCE = /\.(rs|py|mjs|ts|sh)$/;
const DATA = ['catalogue/', 'vectors/'];

const root = join(dirname(fileURLToPath(import.meta.url)), '..');

/** The lines of `text`, the last one counted whether or not a newline ends it. */
function lines(text) {
  if (text.length === 0) return 0;
  const breaks = text.split('\n').length - 1;
  return text.endsWith('\n') ? breaks : breaks + 1;
}

const tracked = execFileSync('git', ['ls-files', '-z'], { cwd: root, encoding: 'utf8' })
  .split('\0')
  .filter((f) => f !== '');
const sources = tracked.filter((f) => SOURCE.test(f) && !DATA.some((d) => f.startsWith(d)));
if (sources.length === 0) {
  console.error('check:size: no tracked source file found, so nothing was checked');
  process.exit(1);
}

const sized = sources.map((f) => [f, lines(readFileSync(join(root, f), 'utf8'))]);
const over = sized.filter(([, n]) => n > LIMIT);
const named = sized.filter(([, n]) => n > NAMED && n <= LIMIT);
for (const [f, n] of named) console.log(`check:size: ${f} has ${n} lines, over ${NAMED}`);
for (const [f, n] of over) console.error(`check:size: ${f} has ${n} lines, over the limit of ${LIMIT}`);
const longest = sized.reduce((a, b) => (b[1] > a[1] ? b : a));
console.log(
  `check:size: ${sources.length} of ${tracked.length} tracked files read; ` +
    `the longest is ${longest[0]} at ${longest[1]} lines; ${over.length} over ${LIMIT}`,
);
process.exit(over.length > 0 ? 1 : 0);
