// THROWAWAY: breaks one thing at a time and wants its test to fail, in its own words.
const fs=require('fs'),{spawnSync}=require('child_process');
const all=[
 ['web/chat/chat-notify.js','if (noticesShown()) markSeen();','markSeen();','top-bar-web','the bell opens the chat box at the Notices','the bell says so'],
 ['web/shared/shell.js',"s.lower - b.offsetHeight) + 'px'","s.lower - 6 - b.offsetHeight) + 'px'",'tab-names-web','held, every control in the corners','on the tip of'],
 ['web/shared/shell.js',"if (kind === 'corner') el.classList.toggle('hos-lit', !!shows);",'','top-bar-web','the bell opens the chat box at the Notices','the chat button, is lit while'],
 ['web/shared/shell.js',"r.chat && navInColumn(r) ? chatButtonEl('corner', r) : navCornerEl(r, lit === r.id)",'navCornerEl(r, lit === r.id)','chat-box-web','4. with the four corners the button','one button in the bottom right corner'],
 ['web/shared/shell.js',"ground(el, '::before') || ground(el) || ground(el.closest(","ground(el, '::before') || ground(el.closest(",'tab-names-web','a tooltip is in its button','under the pointer: '],
 ['web/shared/shell.js','tipColours(row, t.el);','tipColours(row, told[0].el);','tab-names-web','a tooltip is in its button','with Tab held: '],
 ['web/shared/shell.js','a.hos-band-clock:hover, a.hos-band-door:hover { color: var(--realm-on); }','','tab-names-web','a tooltip is in its button','under the pointer: what is on '],
 ['web/shared/shell.js',".hos-corner-word, time'",".hos-corner-word'",'tab-names-web','a tooltip is in its button','tooltip says again what its button shows'],
];
let bad=0;
for(const [f,a,b,file,name,words] of all){const was=fs.readFileSync(f,'utf8');if(was.split(a).length!==2){console.log('NOT ONCE',a);bad++;continue;}
 fs.writeFileSync(f,was.replace(a,()=>b));const r=spawnSync(process.execPath,['--test','--test-name-pattern='+name,'scripts/tests/'+file+'.test.js'],{encoding:'utf8'});fs.writeFileSync(f,was);
 const out=r.stdout+r.stderr,ok=r.status!==0&&out.includes(words);if(!ok){bad++;console.log(out.slice(-3000));}console.log((ok?'CAUGHT ':'NOT CAUGHT ')+file+': '+words);}
process.exit(bad?1:0);
