import { readFileSync } from 'node:fs';
const path = process.argv[2];
const data = readFileSync(path);
const dv = new DataView(data.buffer, data.byteOffset, data.byteLength);
const rd32 = (o) => dv.getUint32(o, true);
console.log('magic:', JSON.stringify(data.subarray(0, 8).toString()), 'bytes:', data.length);
console.log('ver=', rd32(8), 'vocab=', rd32(12), 'npool=', rd32(16), 'streams=', rd32(20), 'vocabId=', rd32(24), 'rsv=', rd32(28));
// added run
let o = 0x20; const added = [];
while (true) { const v = rd32(o); if (!Number.isFinite(v)) break; added.push(v); o += 4; if (added.length > 10000) break; }
console.log('added run len=', added.length, 'range=', added[0], '..', added[added.length - 1]);
// stream name set
const NAMES = ['en','ar','de','es','fr','hi','id','it','ja','ko','pt','ru','th','tr','vi','zh','code'];
const streams = [];
for (let i = 0; i < NAMES.length; i++) {
  const start = o + i * 32;
  if (start + 32 > data.length) { console.log('INDEX TRUNCATED'); break; }
  const nb = data.subarray(start, start + 16);
  const z = nb.indexOf(0);
  const nm = nb.subarray(0, z).toString();
  streams.push({ nm, off: start, a: rd32(start + 16), b: rd32(start + 20), c: rd32(start + 24), d: rd32(start + 28) });
}
const idxEnd = o + streams.length * 32;
console.log('payload region:', '0x' + o.toString(16), '..0x' + idxEnd.toString(16));
for (const s of streams) {
  console.log(`${s.nm.padEnd(5)} a=${String(s.a).padStart(6)} b=${String(s.b).padStart(6)} c=${String(s.c).padStart(6)} d=${s.d}`);
}
// dump each segment's first few ids
for (const s of streams.filter(x => x.c > 0)) {
  const seg = o + s.b * 4;
  const head = [];
  for (let k = 0; k < Math.min(s.c, 6); k++) head.push(rd32(seg + k * 4));
  const tail = [];
  for (let k = Math.max(0, s.c - 3); k < s.c; k++) tail.push(rd32(seg + k * 4));
  console.log(`${s.nm}: first=[${head}] last=[${tail}] absRange=${o + s.b * 4}..${o + (s.b + s.c) * 4 - 1} sizeSeg=${s.c * 4}`);
}
// total payload accounting
console.log('idx_end == filesize?', idxEnd === data.length, 'leftover:', data.length - idxEnd);
