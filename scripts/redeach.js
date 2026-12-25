const fs=require('fs'),{spawnSync}=require('child_process');
const layers=[[{"name":"A NAME FOR THE CHOSEN","crate":"humanity-engine","test":["she_chooses_who_sees"],"edits":[["src/relay/handlers/reach.rs","self != Kind::Name || matches!(audience,","true || self != Kind::Name || matches!(audience,"]]},{"name":"A KEY IS A CODE","crate":"humanity-engine","test":["a_friend_holds_something_out"],"edits":[["src/relay/handlers/names_shown.rs","self.names.code(viewer, key) == code)","self.names.code(viewer, key) == code || *key == code)"]]},{"name":"IT IS THE SAME PERSON","crate":"humanity-engine","test":["reports::tests::somebody_in_the_world"],"edits":[["src/relay/storage/reports.rs","AND (context = 'world') = ?4","AND ?4 = ?4"]]},{"name":"BY THE CODE ALONE","crate":"humanity-engine","test":["a_block_holds_in_chat"],"edits":[["src/engine/block.rs","    block_as(gs, p.key.as_deref().unwrap_or(&p.who), p.called());\n    same_person(gs, p);\n","    block_as(gs, &p.who, p.called());\n"]]}]];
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
  if(bad.length||none.length||!ran.length){let n=0;out.forEach((l,i)=>{if(/^error/.test(l)&&n++<30)out.slice(i,i+9).forEach(say)});bad.filter(l=>/^test/.test(l)).slice(0,60).forEach(l=>say(l));out.forEach((l,i)=>{if(/panicked at/.test(l))out.slice(i,i+4).forEach(say)});say('=== THE END');say('BASE NOT GREEN, NOTHING PROVED');process.exit(1)}}
layers.forEach((L,i)=>{say('LAYER '+(i+1)+' of '+layers.length+': '+L.length+' faults');run(L)});
say('=== THE END');say('MISSED: '+JSON.stringify(missed));process.exit(1);
