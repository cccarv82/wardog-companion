const fs=require('node:fs');
const assert=require('node:assert/strict');
const model=require('../assets/tier-model.js');
const snapshot=JSON.parse(fs.readFileSync(process.argv[2],'utf8').replace(/^\uFEFF/,''));
for(const check of snapshot.checks){
  const result=model.rank(snapshot.rows,check.settings,snapshot.revision);
  assert.deepEqual(result.entries.map(e=>[e.candidate.id,model.tier(e)]),check.expected,
    JSON.stringify({range:check.settings.reach,class:check.settings.class,builds:check.settings.accessories,weights:check.settings.weights}));
}
console.log('PASS:',snapshot.checks.length,'browser/Rust classification parity checks');
