import { readFileSync } from 'node:fs';
const path = process.argv[2];
const data = readFileSync(path);
const dv = new DataView(data.buffer, data.byteOffset, data.byteLength);
const rd32 = (o) => dv.getUint32(o, true);
const streamsN = rd32(20);
console.log('file', path.split('/').pop(), 'len', data.length, 'npool@16', rd32(16), 'streams', streamsN, 'ver', rd32(8), 'vocab', rd32(12), 'vid', rd32(24));
const idxStart = data.length - streamsN * 32;
const S = [];
let sumC = 0, sumA = 0;
for (let i = 0; i < streamsN; i++) {
  const s = idxStart + i * 32;
  const nb = data.subarray(s, s + 16);
  const nm = nb.subarray(0, nb.indexOf(0)).toString();
  const e = { nm, a: rd32(s + 16), b: rd32(s + 20), c: rd32(s + 24), d: rd32(s + 28) };
  S.push(e); sumC += e.c; sumA += e.a;
}
for (const e of S) console.log(`${e.nm.padEnd(5)} a=${e.a} b=${e.b} c=${e.c} d=${e.d}`);
console.log('sumA', sumA, 'sumC', sumC);
// payload assumed [0x20+?]..idxStart ; find where contiguous extra ids END -> pool start
let p = 0x20;
const seq = [];
while (p < idxStart && rd32(p) === 248044 + seq.length && seq.length < 100000) { seq.push(rd32(p)); p += 4; }
console.log('leading-extra run from 0x20:', seq.length, 'ends @0x' + p.toString(16));
// dump first 12 pool words after the extra run
const words = [];
for (let i = 0; i < 12 && p + i * 4 < idxStart; i++) words.push(rd32(p + i * 4));
console.log('pool head:', words.join(','));
// per-segment sanity: sorted? overlaps? coverage vs pool span?
for (const e of S.filter(x => x.c > 0)) {
  const st = p + e.b * 4, en = st + e.c * 4;
  let inc = true, prev = -1;
  for (let k = 0; k < e.c; k++) { const v = rd32(st + k * 4); if (prev >= 0 && v <= prev) inc = false; prev = v; }
  console.log(`${e.nm.padEnd(5)} seg@[${(st - p) / 4},${(en - p) / 4}) relIncSorted=${inc} start=${e.b} len=${e.c}`);
}
