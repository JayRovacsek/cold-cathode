// Wave-5 draft-vocab discrimination ladder: every case targets one open
// branch in the port (group order, version stamping, added-range maths,
// missing-category fatals, parse classes, bounds, option handling).
// Emits .jsonl(.gz) probes + a manifest TSV consumed by probe-dv5.sh.
import { writeFileSync, mkdirSync } from 'node:fs';
import { gzipSync } from 'node:zlib';

const P = '.tmp/tools-parity/dv5-probes';
mkdirSync(P, { recursive: true });
const row = (cat, ids) => JSON.stringify({ cat, ids });
const LANGS = ['ar', 'de', 'es', 'fr', 'hi', 'id', 'it', 'ja', 'ko', 'pt', 'ru', 'th', 'tr', 'vi', 'zh'];

// Canonical tiny satisfying base: trio + every stream present.
function tinyBase(enIds = [1000, 1001]) {
  const lines = [row('chat-en', enIds)];
  LANGS.forEach((l, i) => lines.push(row(`chat-${l}`, [20000 + i])));
  lines.push(row('chat-code', [30000]));
  lines.push(row('code', [8, 9]));
  lines.push(row('agent', [10]));
  return lines;
}
const w = (name, body) => writeFileSync(`${P}/${name}`, body);

// --- writer-law cores -----------------------------------------------------
w('w1-base.jsonl', tinyBase().join('\n') + '\n');

// Group order vs file order: same content, rows REVERSED end-to-end (trio
// rows last in the file). Pool head must stay identical if group order is fixed.
const shuffled = tinyBase().reverse();
w('w2-order-independent.jsonl', shuffled.join('\n') + '\n');

// Multiple rows per category (append + dedup across rows of the same cat).
w('w3-multirow.jsonl', [
  row('agent', [10]),
  row('agent', [11, 10]),
  row('code', [8, 9]),
  row('code', [12, 9]),
  row('chat-en', [1000]),
  row('chat-en', [1001, 1000]),
  ...LANGS.map((l, i) => row(`chat-${l}`, [20000 + i])),
  row('chat-code', [30000]),
].join('\n') + '\n');

// Version stamping rides on w1's inputs (args in manifest).

// Added-range variants ride on w1's inputs too (manifest carries the flag).

// --- presence semantics ----------------------------------------------------
// One language category missing ENTIRELY (everything else present & short).
w('w4-missing-fr.jsonl', tinyBase().filter(l => !l.startsWith('{"cat":"chat-fr"')).join('\n') + '\n');
// Plain code/agent rows missing (only chat-* rows present).
w('w5-no-trio-plain.jsonl', tinyBase().filter(l => {
  const c = JSON.parse(l).cat;
  return c !== 'code' && c !== 'agent';
}).join('\n') + '\n');
// Entirely empty roster.
w('w6-empty-file.jsonl', '');
// Only a comment-ish junk line.
w('w6b-junk-line.jsonl', 'not json at all\n');

// --- parse classes ---------------------------------------------------------
const swapRow = (cat, replacement) =>
  tinyBase().map(l => (JSON.parse(l).cat === cat ? replacement : l)).join('\n') + '\n';
w('w7-nullet.jsonl', swapRow('agent', '{"cat":"agent","ids":null}'));
w('w8-missing-ids-key.jsonl', swapRow('agent', '{"cat":"agent"}'));
w('w9-sci-id.jsonl', swapRow('chat-en', '{"cat":"chat-en","ids":[1e3]}'));
w('w10-two-good-one-bad.jsonl', [
  row('chat-en', [1000]),
  '{"cat":"agent","ids":{"a":1}}',
  ...tinyBase().slice(1),
].join('\n') + '\n');
w('w11-trailing-comma.jsonl', '{"cat":"agent","ids":[10],}\n' + tinyBase().slice(1).join('\n') + '\n');

// Duplicate cat key: first-wins vs last-wins discriminator. Plain 'code' row
// deliberately OMITTED. The lone agent-bearing row repeats the cat key:
// {"cat":"agent","cat":"code"}. Last-wins ⇒ agent lost ⇒ fatal cites chat-en;
// first-wins ⇒ agent survives, code missing ⇒ fatal cites code.
w('w12-dupkey.jsonl', [
  '{"cat":"agent","cat":"code","ids":[10]}',
  ...tinyBase().filter(l => {
    const c = JSON.parse(l).cat;
    return c !== 'code' && c !== 'agent';
  }),
].join('\n') + '\n');

// --- bounds ----------------------------------------------------------------
w('w13-bound-top.jsonl', row('chat-en', [248319]) + '\n' + tinyBase().slice(1).join('\n') + '\n');
w('w14-bound-over.jsonl', row('chat-en', [248320]) + '\n' + tinyBase().slice(1).join('\n') + '\n');
w('w15-wrap.jsonl', row('chat-en', [4294967295]) + '\n' + tinyBase().slice(1).join('\n') + '\n');
w('w16-i64max.jsonl', row('chat-en', [9223372036854775807]) + '\n' + tinyBase().slice(1).join('\n') + '\n');

// --- multi-file ------------------------------------------------------------
// Two good files: merge order probe (B's trio rows come after A's).
w('w17a-part-a.jsonl', [row('agent', [10]), row('code', [8, 9]), row('chat-en', [1000, 1001])].join('\n') + '\n');
w('w17b-part-b.jsonl', LANGS.map((l, i) => row(`chat-${l}`, [20000 + i])).concat([row('chat-code', [30000])]).join('\n') + '\n');
// Second file gzipped.
writeFileSync(`${P}/w18-b-gz.jsonl.gz`, gzipSync(Buffer.from(tinyBase().join('\n') + '\n')));

// --- full-scale static anchor --------------------------------------------
{
  const ids = Array.from({ length: 48046 }, (_, i) => 1000 + i);
  const lines = [row('chat-en', ids)];
  LANGS.forEach((l, i) => lines.push(row(`chat-${l}`, [20000 + i])));
  lines.push(row('chat-code', [30000]), row('code', [8, 9]), row('agent', [10]));
  w('w19-full.jsonl', lines.join('\n') + '\n');
}
// Full scale PLUS one chat-de member outside the shared pool (delta inside a
// satisfied regime): pins the summary rows/base_rows/extra_rows split.
{
  const ids = Array.from({ length: 48046 }, (_, i) => 1000 + i);
  const lines = [row('chat-en', ids)];
  LANGS.forEach((l, i) => {
    const deExtra = l === 'de' ? [60000] : [];
    lines.push(row(`chat-${l}`, [20000 + i, ...deExtra]));
  });
  lines.push(row('chat-code', [30000]), row('code', [8, 9]), row('agent', [10]));
  w('w21-full-de-delta.jsonl', lines.join('\n') + '\n');
}
// Effective-bound discriminator: id 260000 (>248320, <300000).
w('w25-eff-bound.jsonl', swapRow('chat-en', '{"cat":"chat-en","ids":[260000]}'));
// Precedence discriminator: one line carrying BOTH an out-of-range int and a
// string element — whichever check runs first names the class.
w('w26-mixed.jsonl', swapRow('agent', '{"cat":"agent","ids":[300000,"str"]}'));
// null element inside an otherwise-valid array.
w('w27-nul-lelem.jsonl', swapRow('agent', '{"cat":"agent","ids":[null]}'));
// Blank line wedged mid-file.
w('w22-blank-middle.jsonl',
  tinyBase().slice(0, 3).join('\n') + '\n\n' + tinyBase().slice(3).join('\n') + '\n');
// Boolean element inside ids.
w('w23-bool-id.jsonl', swapRow('agent', '{"cat":"agent","ids":[true]}'));
// Top-level empty array.
w('w24-top-array.jsonl', '[]\n' + tinyBase().slice(1).join('\n') + '\n');
// Near-edge minus one: pool drops to 48048.
{
  const ids = Array.from({ length: 48045 }, (_, i) => 1000 + i);
  const lines = [row('chat-en', ids)];
  LANGS.forEach((l, i) => lines.push(row(`chat-${l}`, [20000 + i])));
  lines.push(row('chat-code', [30000]), row('code', [8, 9]), row('agent', [10]));
  w('w20-full-minus1.jsonl', lines.join('\n') + '\n');
}

// --- manifest --------------------------------------------------------------
// case<TAB>rows-args…; '@P@' expands to the probe dir; '@O@' to the out dir.
const cases = [
  ['w1-base', '@P@/w1-base.jsonl'],
  ['w2-order-independent', '@P@/w2-order-independent.jsonl'],
  ['w3-multirow', '@P@/w3-multirow.jsonl'],
  ['w4-vocabid0', '@P@/w1-base.jsonl', '--vocab-id', '0'],
  ['w5-vocabid1', '@P@/w1-base.jsonl', '--vocab-id', '1'],
  ['w6-vocabid7', '@P@/w1-base.jsonl', '--vocab-id', '7'],
  ['w7-added-small', '@P@/w1-base.jsonl', '--added', '248000:248010'],
  ['w8-added-zero', '@P@/w1-base.jsonl', '--added', '248050:248050'],
  ['w9-added-collide', '@P@/w1-base.jsonl', '--added', '1000:1002'],
  ['w10-added-junk', '@P@/w1-base.jsonl', '--added', 'abc:def'],
  ['w11-vocab-junk', '@P@/w1-base.jsonl', '--vocab', 'xyz'],
  ['w12-vocab-small-bound', '@P@/w13-bound-top.jsonl', '--vocab', '5000'],
  ['w13-missing-fr', '@P@/w4-missing-fr.jsonl'],
  ['w14-no-trio-plain', '@P@/w5-no-trio-plain.jsonl'],
  ['w15-empty-file', '@P@/w6-empty-file.jsonl'],
  ['w16-junk-line', '@P@/w6b-junk-line.jsonl'],
  ['w17-null-ids', '@P@/w7-nullet.jsonl'],
  ['w18-missing-ids-key', '@P@/w8-missing-ids-key.jsonl'],
  ['w19-sci-id', '@P@/w9-sci-id.jsonl'],
  ['w20-object-id', '@P@/w10-two-good-one-bad.jsonl'],
  ['w21-trailing-comma', '@P@/w11-trailing-comma.jsonl'],
  ['w22-dupkey', '@P@/w12-dupkey.jsonl'],
  ['w23-bound-over', '@P@/w14-bound-over.jsonl'],
  ['w24-wrap-4g', '@P@/w15-wrap.jsonl'],
  ['w25-i64max', '@P@/w16-i64max.jsonl'],
  ['w26-two-files', '@P@/w17a-part-a.jsonl', '@P@/w17b-part-b.jsonl'],
  ['w27-second-gz', '@P@/w17a-part-a.jsonl', '@P@/w18-b-gz.jsonl.gz'],
  ['w28-cannot-write', '@P@/w1-base.jsonl', '@O@/nodir/x.lists'],
  ['w29-unknown-opt', '@P@/w1-base.jsonl', '--bogus'],
  ['w30-added-noval', '@P@/w1-base.jsonl', '--added'],
  ['w31-full', '@P@/w19-full.jsonl'],
  ['w32-full-minus1', '@P@/w20-full-minus1.jsonl'],
  ['w33-full-de-delta', '@P@/w21-full-de-delta.jsonl'],
  ['w34-added-reversed', '@P@/w1-base.jsonl', '--added', '248077:248044'],
  ['w35-blank-middle', '@P@/w22-blank-middle.jsonl'],
  ['w36-bool-id', '@P@/w23-bool-id.jsonl'],
  ['w37-top-array', '@P@/w24-top-array.jsonl'],
  ['w38-badout', '@P@/w1-base.jsonl'],
  // Micro-wave: numeric-parser pathologies.
  ['w39a-eff-bound-default', '@P@/w25-eff-bound.jsonl'],
  ['w39b-eff-bound-vocab', '@P@/w25-eff-bound.jsonl', '--vocab', '300000'],
  ['w40-vocab-prefix', '@P@/w1-base.jsonl', '--vocab', '12x34', '--added', '10:20'],
  ['w41-vocabid-junk', '@P@/w1-base.jsonl', '--vocab-id', 'x'],
  ['w42-added-neg-lo', '@P@/w1-base.jsonl', '--added', '-1:5'],
  ['w43-added-neg-hi', '@P@/w1-base.jsonl', '--added', '5:-1'],
  ['w44-mixed-oob-string', '@P@/w26-mixed.jsonl'],
  ['w45-null-element', '@P@/w27-nul-lelem.jsonl'],
];
const man = cases.map(([name, ...args]) => [name, ...args].join('\t')).join('\n') + '\n';
writeFileSync('.tmp/tools-parity/dv5-manifest.tsv', man);
console.log('wave-5 ladder:', cases.length, 'cases written to', P);
