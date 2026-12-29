#!/usr/bin/env bash
# Ad-hoc discriminator runner: prints the pool region of each ref output.
set -u
cd "$(dirname "${BASH_SOURCE[0]}")"
BIN=/nix/store/gncmmh5332zygm0my4dbwhblaza48g41-halogen-flash-server-0.22.3/bin/halogen-tools
NODE=/nix/store/033czn1118y9p607y3fhvpmzyp0w0rm4-nodejs-26.14.0/bin/node
for c in d1-separated d2-reversed-file d3-w3-repeat d4-overlap; do
  rm -f dv5-out/disc.lists
  env -i PATH="$PATH" "$BIN" draft-vocab dv5-out/disc.lists "dv5-probes/$c.jsonl" >/dev/null 2>"dv5-out/$c.err"
  rc=$?
  echo "== $c rc=$rc"
  [ -f dv5-out/$c.err ] && head -2 "dv5-out/$c.err"
  if [ -f dv5-out/disc.lists ]; then
    "$NODE" -e "
const fs=require('fs');const a=fs.readFileSync('dv5-out/disc.lists');
const dv=new DataView(a.buffer,a.byteOffset,a.byteLength);
const np=dv.getUint32(16,true);const w=[];
for(let k=33;k<Math.min(np,48);k++)w.push(dv.getUint32(32+k*4,true));
console.log(' npool',np,'pool@33..:',w.join(','));"
    rm -f dv5-out/disc.lists
  fi
done
