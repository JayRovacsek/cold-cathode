// Mechanical matrix-honesty audit: every @repo/ and @fixture/ token in a
// LIVE (non-deferred) case must resolve, or the harness would silently skip
// it green. Deferred cases are exempt (resolve_token never runs for them).
// usage: node audit-tokens.mjs <matrix.toml>
import { readFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';

const matrix = process.argv[2];
const root = join(import.meta.dirname, '..', '..');
const text = readFileSync(matrix, 'utf8');
let bad = 0;
let live = 0;
let deferred = 0;
let block = null;
const flush = () => {
  if (!block) return;
  if (block.deferred) { deferred++; return; }
  live++;
  for (const t of block.tokens) {
    let p = null;
    if (t.startsWith('@repo/')) p = join(root, t.slice(6));
    else if (t.startsWith('@fixture/')) p = join(root, 'crates/cc-contract-tests/fixtures', t.slice(9));
    if (p && !existsSync(p)) { console.log(`MISS ${t} (case ${block.name})`); bad++; }
  }
};
for (const line of text.split('\n')) {
  const trimmed = line.trim();
  if (trimmed === '[[case]]') { flush(); block = { name: '?', tokens: [], deferred: false }; continue; }
  if (!block) continue;
  if (trimmed.startsWith('deferred = true')) block.deferred = true;
  else if (trimmed.startsWith('name = ')) block.name = trimmed.slice(8, -1);
  else if (trimmed.startsWith('args = [')) {
    for (const m of trimmed.matchAll(/"([^"]*)"/g)) block.tokens.push(m[1]);
  }
}
flush();
console.log(`TOKEN AUDIT: ${live} live cases checked, ${deferred} deferred exempt, ${bad} misses`);
process.exit(bad ? 1 : 0);
