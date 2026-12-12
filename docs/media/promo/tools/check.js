// node check.js <name>: page errors, elements outside the stage, and overflowing boxes at the end of each scene.
const { chromium } = require('playwright');
(async()=>{const name=process.argv[2];const b=await chromium.launch();const p=await b.newPage({viewport:{width:1920,height:1080}});
p.on('pageerror',e=>console.log('pageerror',e.message));p.on('console',m=>{if(m.type()==='error')console.log('console',m.text())});
await p.goto(`http://localhost:8800/src/${name}.html`);await p.waitForFunction('window.READY===true',null,{timeout:60000});
const T=await p.evaluate('window.TIMING');
for(const sc of T.scenes){const t=sc.start+sc.dur-0.2;await p.evaluate(async t=>{window.seek(t);await window.afterSeek(t)},t);
 const r=await p.evaluate(id=>{const out=[];const root=document.getElementById(id);for(const e of root.querySelectorAll('*')){const cs=getComputedStyle(e);if(cs.opacity==='0')continue;const q=e.getBoundingClientRect();if(!q.width)continue;
  if(q.right>1925||q.bottom>1085||q.left<-5||q.top<-5)out.push('outside '+(e.id||e.className||e.tagName)+' '+[q.left,q.top,q.right,q.bottom].map(Math.round));
  if((e.scrollWidth>e.clientWidth+2||e.scrollHeight>e.clientHeight+2)&&cs.overflow!=='visible'&&e.tagName!=='IMG')out.push('overflow '+(e.id||e.className)+' '+e.scrollWidth+'x'+e.scrollHeight+' in '+e.clientWidth+'x'+e.clientHeight);
  else if(e.classList.contains('panel')&&(e.scrollHeight>e.clientHeight+2||e.scrollWidth>e.clientWidth+2))out.push('panel spill '+(e.id||e.className)+' '+e.scrollWidth+'x'+e.scrollHeight+' in '+e.clientWidth+'x'+e.clientHeight)}
  const imgs=[...root.querySelectorAll('img')].filter(i=>i.src&&!i.naturalWidth).map(i=>'broken img '+i.src);return out.concat(imgs)},sc.id);
 console.log(sc.id,r.length?r.slice(0,8).join(' | '):'ok')}
await b.close()})();
