try{const os=require('os');os.setPriority(0,os.constants.priority.PRIORITY_LOW)}catch(e){}
// Tab held over the corners: node tab.js <page> <WxH,WxH..> [lang]; a picture of each and what lies over what
const path=require('path'),fs=require('fs');const REPO=process.cwd();const [,,PAGE='/calendar',SIZES='2560x1440',LANG='']=process.argv;
const PW=require(path.join(REPO,'scripts','phone-web.js')),sleep=ms=>new Promise(r=>setTimeout(r,ms));
(async()=>{const server=await PW.serve(),b=await PW.openBrowser();try{
 await Promise.all(SIZES.split(',').map(async size=>{const [W,H]=size.split('x').map(Number);
 const {targetId}=await b.cdp('Target.createTarget',{url:'about:blank'});const {sessionId:s}=await b.cdp('Target.attachToTarget',{targetId,flatten:true});
 await b.cdp('Page.enable',{},s);await b.cdp('Emulation.setFocusEmulationEnabled',{enabled:true},s);await b.cdp('Emulation.setDeviceMetricsOverride',{width:W,height:H,deviceScaleFactor:1,mobile:false},s);
 if(LANG)await b.cdp('Page.addScriptToEvaluateOnNewDocument',{source:`try{localStorage.setItem('hos_lang','${LANG}')}catch(e){}`},s);
 await b.cdp('Page.navigate',{url:`http://127.0.0.1:${server.address().port}${PAGE}`},s);await sleep(3000);
 for(const [n,q] of [['life','.hos-col[data-corner=top_left] .hos-corner-page'],['system','.hos-col[data-corner=top_right] .hos-corner-page'],['play','.hos-col[data-corner=bottom_left] .hos-corner-page'],['society','.hos-col[data-corner=bottom_right] .hos-corner-page'],['clock','.hos-band-clock'],['wip','.hos-band-wip'],['bell','.hos-band-bell'],['chat','.hos-corner[data-corner=bottom_right]']]){
  const r=await PW.run(b.cdp,s,q=>{const e=document.querySelector(q);if(!e)return null;const r=e.getBoundingClientRect();return{x:(r.left+r.right)/2,y:(r.top+r.bottom)/2}},q);if(!r)continue;
  await b.cdp('Input.dispatchMouseEvent',{type:'mouseMoved',x:W/2,y:H/2,pointerType:'mouse'},s);await b.cdp('Input.dispatchMouseEvent',{type:'mouseMoved',x:r.x,y:r.y,pointerType:'mouse'},s);await sleep(80);
  const x=Math.max(0,Math.min(W-700,r.x-350)),y=Math.max(0,Math.min(H-170,r.y-85));const {data}=await b.cdp('Page.captureScreenshot',{format:'png',clip:{x,y,width:700,height:170,scale:1}},s);fs.writeFileSync(path.join('target/pictures/tab',`hover-${n}-${size}.png`),Buffer.from(data,'base64'));}
 await b.cdp('Input.dispatchMouseEvent',{type:'mouseMoved',x:W/2,y:H/2,pointerType:'mouse'},s);
 const key=(type,auto)=>b.cdp('Input.dispatchKeyEvent',{type,key:'Tab',code:'Tab',windowsVirtualKeyCode:9,autoRepeat:!!auto},s);
 await key('rawKeyDown');await sleep(100);const early=await PW.run(b.cdp,s,()=>!!document.getElementById('hos-names'));const f0=await PW.run(b.cdp,s,()=>document.activeElement.outerHTML.slice(0,80));
 await sleep(400);await key('rawKeyDown',true);await key('rawKeyDown',true);await sleep(100);
 const said=await PW.run(b.cdp,s,()=>{const n=document.getElementById('hos-names');if(!n)return 'NOTHING SHOWS';const R=e=>{const r=e.getBoundingClientRect();return{l:r.left,t:r.top,r:r.right,b:r.bottom,n:(e.getAttribute('data-tip')||e.textContent).slice(0,24)}};
  const cards=[...n.children].map(R),own=[...document.querySelectorAll('.hos-col [data-tip-desc],.hos-bar [data-tip-desc],.hos-corners-bottom [data-tip-desc]')].filter(e=>e.offsetWidth).map(R);
  const hit=(a,b)=>a.l<b.r-1&&b.l<a.r-1&&a.t<b.b-1&&b.t<a.b-1,bad=[];
  cards.forEach((a,i)=>{if(a.l<0||a.t<0||a.r>innerWidth+1||a.b>innerHeight+1)bad.push(a.n+' OFF THE WINDOW '+JSON.stringify(a));cards.slice(i+1).forEach(c=>{if(hit(a,c))bad.push(a.n+' OVER '+c.n)});own.forEach(c=>{if(hit(a,c))bad.push(a.n+' COVERS '+c.n)})});
  const cut=[...n.querySelectorAll('span:not(.hos-i)')].filter(e=>e.scrollHeight>e.clientHeight+2).map(e=>e.textContent.slice(0,30));
  return {controls:own.length,cards:cards.length,rows:n.querySelectorAll('.hos-names-list b').length,noName:[...n.querySelectorAll('.hos-names-list b')].filter(e=>!e.textContent).length,bad,cut,lists:[...n.querySelectorAll('.hos-names-list')].map(e=>R(e)),focus:document.activeElement.outerHTML.slice(0,80)}});
 const {data}=await b.cdp('Page.captureScreenshot',{format:'png'},s);fs.writeFileSync(path.join('target/pictures/tab',`web${LANG}${PAGE.replace(/\W/g,'_')}-${size}.png`),Buffer.from(data,'base64'));
 await key('keyUp');await sleep(50);const gone=await PW.run(b.cdp,s,()=>!document.getElementById('hos-names'));
 console.log(size,'early:',early,'gone:',gone,'same focus:',said.focus===f0,JSON.stringify(said));}));
}catch(e){console.log("ERR",e.message||e)}finally{b.close&&b.close();server.close();process.exit(0)}})();
