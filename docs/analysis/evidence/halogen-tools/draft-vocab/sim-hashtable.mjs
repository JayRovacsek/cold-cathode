// Simulator of libstdc++ _Hashtable<u32> iteration order (identity hash,
// prime bucket ladder 13→29→59→127→…, insert-front chaining, rehash walks
// old buckets front-to-back pushing each node onto the new bucket head).
// Searches trio-group insertion permutations until one reproduces the captured
// pool regions byte-exactly.
const PRIME_LADDER = [13, 29, 59, 127, 257, 521, 1039, 2039, 4093, 8191, 16381, 32749, 65521, 131071, 262139, 524287, 1048573, 2097143];

class HSet {
  constructor() { this.bc = 0; this.buckets = []; this.size = 0; this.rehash(13); }
  rehash(nbc) {
    const old = this.buckets;
    this.bc = nbc;
    this.buckets = Array.from({ length: nbc }, () => []);
    for (const chain of old) {
      for (const v of chain) this.pushFront(v);
    }
  }
  pushFront(v) { this.buckets[v % this.bc].unshift(v); }
  insert(v) {
    if (this.buckets[v % this.bc].includes(v)) return;
    this.pushFront(v);
    this.size++;
    if (this.size > this.bc) {
      const target = PRIME_LADDER.find((p) => p >= this.bc * 2) ?? this.bc * 2 + 1;
      this.rehash(target);
    }
  }
  toArray() { return this.buckets.flat(); }
}

// The row rosters (cat → flat element sequence, registration order).
const LANG_DELTA = [20000, 20001, 20002, 20003, 20004, 20005, 20006, 20007, 20008, 20009, 20010, 20011, 20012, 20013, 20014, 30000];

function setOf(groups) {
  const s = new HSet();
  for (let id = 248044; id < 248077; id++) s.insert(id);
  for (const g of groups) for (const v of g) s.insert(v);
  // Stream turns follow: same roster deltas (order-independent for set state,
  // but they drive the bucket-count growth before the snapshot).
  for (const v of LANG_DELTA) s.insert(v);
  return s;
}

const CASES = {
  'w1-base': { expect: [10, 8, 9, 1000, 1001], groups: { agent: [10], code: [8, 9], chatEn: [1000, 1001] } },
  'w3-multirow': { expect: [10, 1000, 9, 11, 1001, 8, 12], groups: { agent: [10, 11, 10], code: [8, 9, 12, 9], chatEn: [1000, 1001, 1000] } },
  'w39b': { expect: [10, 260000, 8, 9], groups: { agent: [10], code: [8, 9], chatEn: [260000] } },
  'd1-separated': { expect: [100, 500, 900], groups: { agent: [900], code: [100], chatEn: [500] } },
  'd4-overlap': { expect: [300, 200, 400, 700, 800], groups: { agent: [700, 300], code: [300, 400], chatEn: [200, 800] } },
};

const PERMS = [
  ['agent', 'code', 'chatEn'], ['agent', 'chatEn', 'code'],
  ['code', 'agent', 'chatEn'], ['code', 'chatEn', 'agent'],
  ['chatEn', 'agent', 'code'], ['chatEn', 'code', 'agent'],
];

const EXCLUDED = new Set(LANG_DELTA);
for (let id = 248044; id < 248077; id++) EXCLUDED.add(id);

for (const [name, tc] of Object.entries(CASES)) {
  let hit = null;
  for (const perm of PERMS) {
    const s = setOf(perm.map((p) => tc.groups[p]));
    const region = s.toArray().filter((v) => !EXCLUDED.has(v));
    const eq = region.length === tc.expect.length && region.every((v, i) => v === tc.expect[i]);
    if (eq) { hit = perm.join('>'); break; }
  }
  console.log(name.padEnd(14), hit ? `MATCH via ${hit}` : 'no permutation fits');
  if (!hit) {
    const s = setOf(Object.values(tc.groups));
    console.log('   agent>code>en gives:', s.toArray().filter((v) => !EXCLUDED.has(v)).join(','));
    console.log('   expected:            ', tc.expect.join(','));
  }
}
