const fs=require('fs'),{spawnSync}=require('child_process');
const layers=[[{"name":"A SIZE IS NEWS","crate":"humanity-systems","test":["told_shows_the_same_growth"],"edits":[["crates/humanity-systems/src/attack_growth.rs","Patch { size: told_size(p.size), next_s: 0.0, ..*p }","Patch { next_s: 0.0, ..*p }"]]},{"name":"OFFERED AT EVERY ATTACK","crate":"humanity-engine","test":["a_person_works_each_of_them"],"edits":[["crates/humanity-systems/src/attack_scares.rs","(self.damp >= 0.0 || now.growth.is_some())","(self.damp >= 0.0 || now.growth.is_none())"]]},{"name":"A TOLD ONE STANDS STILL","crate":"humanity-systems","test":["between_two_words_it_grows_on"],"edits":[["crates/humanity-systems/src/attack_growth.rs","if told_size(size) == told_size(p.size) {","if told_size(size) != told_size(p.size) {"]]},{"name":"ONLY THE FIRST IS CLEARED","crate":"humanity-engine","test":["no_name_stands_on"],"edits":[["src/gui/pages/hud_markers.rs","for _ in 0..=taken.len() {","for _ in 0..1 {"]]},{"name":"OFF THE EDGE","crate":"humanity-systems","test":["nobody_walks_off_an_edge"],"edits":[["crates/humanity-systems/src/ai/hunt.rs","if on(from) && !on(to) {","if on(from) && !on(to) && from.y < -90.0 {"]]},{"name":"ONE KIND WILL DO","crate":"humanity-systems","test":["two_kinds_of_answer"],"edits":[["crates/humanity-systems/src/species.rs","(sheet.kinds() >= 2).then_some(sheet)","(sheet.kinds() >= 1).then_some(sheet)"]]},{"name":"LEGS LONGER THAN IT HAS","crate":"humanity-systems","test":["its_legs_carry_it"],"edits":[["data/species/parts/crystal_body.ron","reach: 0.72","reach: 1.2"]]}]];
const say=l=>fs.writeSync(1,'REDEACH '+String(l).slice(0,360)+'\n');
let missed=[];
function run(L){
  const was=new Map();
  for(const r of L)for(const [f,a,b] of r.edits){let s=fs.readFileSync(f,'utf8');if(!was.has(f))was.set(f,s);const crlf=s.includes('\r\n');s=s.replace(/\r\n/g,'\n');if(s.split(a).length!==2){say('cannot place '+r.name);continue}s=s.replace(a,()=>b);fs.writeFileSync(f,crlf?s.replace(/\n/g,'\r\n'):s)}
  const crates=[...new Set(L.map(r=>r.crate))],tests=[...new Set(L.flatMap(r=>r.test))];
  const o=spawnSync('node',['scripts/lib-tests.js','--force','--verbose',...crates.flatMap(c=>['--crate',c]),...tests],{encoding:'utf8',maxBuffer:1<<29});
  for(const [f,s] of was)fs.writeFileSync(f,s);
  const out=(o.stdout+'\n'+o.stderr).split(/\r?\n/);
  if(!out.some(l=>/^test result/.test(l))){
    say('DID NOT BUILD: '+L.map(r=>r.name).join(' | '));for(const l of out.filter(l=>/^error|^ *--> /.test(l)).slice(0,12))say(l);
    if(L.length>1){const h=L.length>>1;run(L.slice(0,h));run(L.slice(h))}else missed.push(L[0].name+' (does not build)');
    return}
  const failed=[...new Set(out.map(l=>l.match(/^test (\S+) \.\.\. FAILED/)).filter(Boolean).map(m=>m[1]))];
  const claimed=new Set();
  for(const r of L){say('=== '+r.name);
    for(const u of r.test){const mine=failed.filter(t=>t.includes(u));mine.forEach(t=>claimed.add(t));
      if(!mine.length){missed.push(r.name+' by '+u);say('NOT CAUGHT by '+u)}
      for(const t of mine){say('test '+t+' ... FAILED');const i=out.findIndex(l=>l.includes("'"+t+"'")&&l.includes('panicked at'));if(i>=0)out.slice(i,i+4).forEach(say)}}}
  const also=failed.filter(t=>!claimed.has(t));if(also.length)say('ALSO FAILED: '+also.join(' '));
}
{const all=layers.flat(),crates=[...new Set(all.map(r=>r.crate))],tests=[...new Set(all.flatMap(r=>r.test))];
  const o=spawnSync('node',['scripts/lib-tests.js','--force','--verbose',...crates.flatMap(c=>['--crate',c]),...tests],{encoding:'utf8',maxBuffer:1<<29});
  const out=(o.stdout+'\n'+o.stderr).split(/\r?\n/),bad=out.filter(l=>/^test \S+ \.\.\. FAILED|^error/.test(l)),ran=out.filter(l=>/^test \S+ \.\.\. ok/.test(l));
  const none=tests.filter(t=>!ran.some(l=>l.includes(t)));
  say('UNBROKEN: '+ran.length+' tests ok, '+bad.length+' bad lines, named but never run: '+JSON.stringify(none));
  if(bad.length||none.length||!ran.length){bad.slice(0,60).forEach(l=>say(l));out.forEach((l,i)=>{if(/panicked at/.test(l))out.slice(i,i+4).forEach(say)});say('=== THE END');say('BASE NOT GREEN, NOTHING PROVED');process.exit(1)}}
layers.forEach((L,i)=>{say('LAYER '+(i+1)+' of '+layers.length+': '+L.length+' faults');run(L)});
say('=== THE END');say('MISSED: '+JSON.stringify(missed));process.exit(1);
