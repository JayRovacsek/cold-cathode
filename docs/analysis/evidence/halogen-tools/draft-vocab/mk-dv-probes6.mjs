import { writeFileSync, mkdirSync } from 'node:fs';
const P = '.tmp/tools-parity/dv5-probes';
mkdirSync(P, { recursive: true });
const row = (cat, ids) => JSON.stringify({ cat, ids });
const LANGS = ['ar', 'de', 'es', 'fr', 'hi', 'id', 'it', 'ja', 'ko', 'pt', 'ru', 'th', 'tr', 'vi', 'zh'];
const filler = () => {
  const l = LANGS.map((x, i) => row(`chat-${x}`, [20000 + i]));
  return [...l, row('chat-code', [30000])];
};
// d1: separated group ranges — ag HIGH, code LOW, en MID. Group-concat would
// give [900,100,500]; any value-ordered theory differs.
writeFileSync(`${P}/d1-separated.jsonl`, [
  row('agent', [900]),
  row('code', [100]),
  row('chat-en', [500]),
  ...filler(),
].join('\n') + '\n');
// d2: same trio ids as d1 but rows registered in reverse file order.
writeFileSync(`${P}/d2-reversed-file.jsonl`, [
  ...filler(),
  row('chat-en', [500]),
  row('code', [100]),
  row('agent', [900]),
].join('\n') + '\n');
// d3: exact repeat of the w3 multirow content (determinism check vs capture).
writeFileSync(`${P}/d3-w3-repeat.jsonl`, [
  row('agent', [10]),
  row('agent', [11, 10]),
  row('code', [8, 9]),
  row('code', [12, 9]),
  row('chat-en', [1000]),
  row('chat-en', [1001, 1000]),
  ...LANGS.map((l, i) => row(`chat-${l}`, [20000 + i])),
  row('chat-code', [30000]),
].join('\n') + '\n');
// d4: two groups overlapping each other (ag∩code) + en disjoint: does dedup
// keep the FIRST group's copy position?
writeFileSync(`${P}/d4-overlap.jsonl`, [
  row('agent', [700, 300]),
  row('code', [300, 400]),
  row('chat-en', [200, 800]),
  ...filler(),
].join('\n') + '\n');
console.log('discriminators d1-d4 written');
