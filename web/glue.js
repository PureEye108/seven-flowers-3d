(function(){
const KEY='@KEY@';
const dec=(p,n)=>new TextDecoder().decode(new Uint8Array(wasm_memory.buffer,p,n).slice());
let store='';try{store=localStorage.getItem(KEY)||''}catch(e){}
function lang(){const m=/(^|\n)lang=(\w+)/.exec(store);if(m)return m[2]==='vi';let q='';try{q=localStorage.getItem('site-lang')||''}catch(e){}if(q&&location.hostname.endsWith('pureeye.art'))return q==='vn';return (navigator.language||'').toLowerCase().startsWith('vi')}
window.SF_VI=lang();
miniquad_add_plugin({name:'cart',version:1,register_plugin:function(o){const e=o.env;
 e.cart_load=(p,max)=>{const b=new TextEncoder().encode(store).slice(0,max);new Uint8Array(wasm_memory.buffer,p,max).set(b);return b.length};
 e.cart_save=(p,n)=>{store=dec(p,n);try{localStorage.setItem(KEY,store)}catch(x){}};
 // the name: "\u0001" asks for the answer, everything else opens the box with that text in it
 e.cart_ask=(p,n,o,max)=>{const s=dec(p,n);
  if(s==='\u0001'){if(answer===null)return -1;const b=new TextEncoder().encode(answer).slice(0,max);new Uint8Array(wasm_memory.buffer,o,max).set(b);answer=null;return b.length}
  answer=null;const q=$('ask'),i=$('askt');$('askl').textContent=window.SF_VI?'Chọn một cái tên':'Choose a name';i.value=s;q.classList.add('on');setTimeout(()=>{i.focus();i.select()},30);return -1};
 e.cart_vi=()=>window.SF_VI?1:0;
 e.cart_lang=(v)=>{window.SF_VI=!!v;words()};
 e.cart_ready=()=>{document.getElementById('wait').classList.add('gone');setTimeout(()=>document.getElementById('glcanvas').focus(),50)};
 e.cart_quit=()=>{if(document.referrer&&history.length>1)history.back();else location.href='./'};
 e.sf_depth_mask=(v)=>gl.depthMask(!!v);
},on_init:function(){}});
const W={en:['One moment. The colours are still wet…','This browser cannot paint in three dimensions (WebGL 2 is missing). Please try a newer Chrome, Edge, Firefox or Safari.'],
 vi:['Chờ một chút. Màu vẫn còn ướt…','Trình duyệt này chưa vẽ được hình ba chiều (thiếu WebGL 2). Hãy thử bản mới của Chrome, Edge, Firefox hoặc Safari.']};
const $=(i)=>document.getElementById(i);
let answer=null;
$('ask').addEventListener('submit',e=>{e.preventDefault();answer=$('askt').value;$('askt').blur();$('ask').classList.remove('on');$('glcanvas').focus()});
function words(){const w=W[window.SF_VI?'vi':'en'];$('t4').textContent=w[0];document.documentElement.lang=window.SF_VI?'vi':'en'}
words();
// the game has a layout for upright and one for wide screens; only the notch and the home bar are left free
function fit(){const c=$('glcanvas'),q=getComputedStyle($('safe')),n=(k)=>parseFloat(q[k])||0;
 const t=n('paddingTop'),b=n('paddingBottom')*.5,l=n('paddingLeft'),r=n('paddingRight');
 c.style.left=l+'px';c.style.top=t+'px';c.style.width=(innerWidth-l-r)+'px';c.style.height=(innerHeight-t-b)+'px'}
addEventListener('resize',fit);addEventListener('orientationchange',()=>setTimeout(()=>{fit();window.dispatchEvent(new Event('resize'))},250));fit();
document.addEventListener('contextmenu',e=>e.preventDefault());
document.addEventListener('gesturestart',e=>e.preventDefault());
$('glcanvas').addEventListener('touchmove',e=>e.preventDefault(),{passive:false});
// on the website: keep the game on the device, so that it opens without internet the next time (sw.js looks here, too)
async function got(src){
 const K=window.SF_KEEP;if(!K||!window.caches)return fetch(src);
 try{if('serviceWorker' in navigator)navigator.serviceWorker.register('sw.js').catch(()=>{});
  const c=await caches.open(K);const h=await c.match(src);
  for(const k of await caches.keys())if(k.startsWith('sf3d-')&&k!==K)caches.delete(k);
  c.add(location.pathname.replace(/\.html$/,'')).catch(()=>{});
  if(h)return h;
  const r=await fetch(src);if(r.ok)c.put(src,r.clone()).catch(()=>{});return r}catch(e){return fetch(src)}
}
async function start(){
 const t=document.createElement('canvas').getContext('webgl2');
 if(!t){$('t4').textContent=W[window.SF_VI?'vi':'en'][1];$('bar').style.display='none';return}
 const x=t.getExtension('WEBGL_lose_context');if(x)x.loseContext();
 let gz;const src=$('wait').dataset.src;
 if(src==='data'){const b=atob($('prog').textContent);gz=new Uint8Array(b.length);for(let i=0;i<b.length;i++)gz[i]=b.charCodeAt(i);$('fill').style.width='100%'}
 else{const r=await got(src);const n=+r.headers.get('content-length')||8.6e6;const rd=r.body.getReader();const l=[];let g=0;for(;;){const {done,value}=await rd.read();if(done)break;l.push(value);g+=value.length;$('fill').style.width=Math.min(100,g/n*100)+'%'}
  gz=new Uint8Array(g);let o=0;for(const v of l){gz.set(v,o);o+=v.length}}
 // some servers unpack the file on the way
 let bytes=gz;
 if(gz[0]===0x1f&&gz[1]===0x8b)bytes=new Uint8Array(await new Response(new Blob([gz]).stream().pipeThrough(new DecompressionStream('gzip'))).arrayBuffer());
 const url=URL.createObjectURL(new Blob([bytes],{type:'application/wasm'}));
 load(url);
}
start().catch(e=>{console.error(e);$('t4').textContent=String(e)});
})();
